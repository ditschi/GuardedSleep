//! Building a `Link` from its config. The CSPRNG is seeded once, here, and survives every
//! `start` of the same object.

use chacha20::ChaCha20Rng;
use chacha20::rand_core::SeedableRng;
use zeroize::Zeroize;

use super::LinkConfig;
use super::audio_tail::AudioTail;
use super::config::SEED_LEN;
use super::mailbox_update::relay_entries;
use super::rng::SplitMix64;
use super::state::{
    AttemptFlow, BabyAudio, Envelopes, IceBatcher, Link, Mode, Outage, ParentWatch, ProbeState,
    Trust, WallClock,
};
use super::talk_flow::TalkCore;
use crate::envelope::{Purpose, SessionId, SessionState, derive_key};
use crate::invite::filter_only_local;
use crate::mailbox::MailboxSet;
use crate::noise::{GateParams, NoiseGate};
use crate::pairing::derive_room_id;
use crate::session::ConfigError;
use crate::time::DurationMs;

impl Link {
    pub fn new(mut cfg: LinkConfig) -> Result<Self, ConfigError> {
        let mut seed: [u8; SEED_LEN] = cfg
            .seed
            .as_slice()
            .try_into()
            .map_err(|_| ConfigError::InvalidSeed)?;
        let csprng = ChaCha20Rng::from_seed(seed);
        seed.zeroize();
        cfg.seed.zeroize();
        Self::build(cfg, &mut Some(csprng))
    }

    /// Everything but the seed check, so `start` can rebuild the state around the live CSPRNG. The
    /// generator is taken out of `slot` only once the config validated, so a failure leaves it
    /// where it was and nobody has to invent a stand-in.
    pub(super) fn build(
        mut cfg: LinkConfig,
        slot: &mut Option<ChaCha20Rng>,
    ) -> Result<Self, ConfigError> {
        let psk = cfg.validate()?;
        let mut csprng = slot.take().ok_or(ConfigError::InvalidSeed)?;
        let room = derive_room_id(&psk);
        let key = derive_key(&psk, Purpose::Seal).ok_or(ConfigError::InvalidPsk)?;
        // A fresh session per run: the generator carries on across `start`, so a restarted `Link`
        // never repeats one.
        let mut sess = SessionState::new(cfg.role, SessionId::random(&mut csprng));
        let trust = Trust::from_config(&mut cfg);
        sess.set_parent_pin(
            trust.pin.as_ref().map(|s| s.0.as_slice()),
            trust.session_requires_tag,
        );
        if cfg.only_local {
            cfg.mailboxes = filter_only_local(&cfg.mailboxes, cfg.project_host.as_deref());
        }
        let mb = MailboxSet::new(&relay_entries(&cfg.mailboxes, cfg.allow_dev_loopback));
        let audio = BabyAudio::new(NoiseGate::new(GateParams {
            threshold: cfg.noise_threshold,
            hold: DurationMs::new(cfg.noise_hold_ms),
            window: DurationMs::new(cfg.window_ms),
        }));
        let mut audio = audio;
        audio.tail = AudioTail::new(DurationMs::new(cfg.audio_tail_ms.clamp(
            super::constants::MIN_AUDIO_TAIL_MS,
            super::constants::MAX_AUDIO_TAIL_MS,
        )));
        let outage = Outage {
            ever_verified: cfg.paired_before,
            ..Outage::default()
        };
        let cfg_interval = cfg.heartbeat_interval_ms;
        Ok(Self {
            liveness_ms: cfg.liveness_ms(),
            cfg,
            psk,
            room,
            mode: Mode::Idle,
            has_started: false,
            hub_nonce: None,
            now: 0,
            started_at: 0,
            rng: SplitMix64(0),
            csprng: Some(csprng),
            wall: WallClock::default(),
            trust,
            hints: Vec::new(),
            probe: ProbeState::default(),
            mb,
            own_lan: None,
            ice: IceBatcher::default(),
            env: Envelopes::new(key, sess),
            flow: AttemptFlow::default(),
            outage,
            chain: super::chain::Chain::default(),
            watch: ParentWatch::default(),
            audio,
            quality: super::quality_flow::QualityFlow::new(cfg_interval),
            baby_facts: super::quality_flow::BabyLinkFacts::default(),
            talk: TalkCore::default(),
            outputs: crate::output::OutputMapper::new(),
        })
    }

    /// Makes this link a member of a `BabyHub`: its noise alerts carry event ids made of the
    /// hub's `nonce` of this run and a counter. Takes effect at the next start.
    pub(crate) fn join_hub(&mut self, nonce: u32) {
        self.hub_nonce = Some(nonce);
    }

    /// The hub runs the one noise gate of this link (a hub member only): the link feeds the level
    /// samples to the hub and takes the gate's outcome from it.
    pub(crate) fn defer_gate_to_hub(&mut self) {
        self.audio.hub_gated = true;
    }

    /// The PSK-derived room id the link joins (22 characters).
    pub fn room_id(&self) -> &str {
        &self.room
    }
}
