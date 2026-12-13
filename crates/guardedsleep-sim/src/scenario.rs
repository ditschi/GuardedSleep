//! `gs-scenario/1` (docs/technical/test-schemas.md section 2): peers, relay settings, a timeline of
//! fault verbs and assertions. Unknown fields are errors so typos cannot silently disable a check.

use crate::rng::Seed;
use guardedsleep_core::invite::InviteMailbox;
use guardedsleep_core::protocol::Role;
use serde::Deserialize;
use serde_json::Value;

pub const SCHEMA: &str = "gs-scenario/1";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub schema: String,
    pub id: String,
    #[serde(default)]
    pub description: String,
    /// Spec scenario this file proves, `<capability>/<scenario-slug>`. Read by
    /// `scripts/lib/spec-check.mjs`; the simulation ignores it.
    #[serde(default)]
    pub spec: Option<String>,
    #[serde(default = "first_seed")]
    pub seed: Seed,
    /// Upper bound on the seeds the suite runs for this scenario (default: all). For scenarios of
    /// many simulated hours, whose run time grows with the simulated time and not with the seed.
    #[serde(default)]
    pub max_seeds: Option<u64>,
    pub peers: Vec<PeerSpec>,
    #[serde(default)]
    pub relay: RelaySpec,
    /// How many simulated relays the peers' default mailbox set names (default 1). Mailbox `i`
    /// of a peer talks to relay `i`; a peer's own `mailboxes` replace the default.
    #[serde(default = "one_usize")]
    pub relay_count: usize,
    /// Relays that are a phone's or PC's LAN listener (`offline-lan`): they require admission
    /// (`challenge`, `admit`, a `welcome` without room id) and are reached by address, not by
    /// mailbox id. Their indexes share the numbering of `relay_count`.
    #[serde(default)]
    pub lan_relays: Vec<LanRelaySpec>,
    /// True wall-clock time (Unix seconds) at virtual time 0; default a synthetic value.
    #[serde(default)]
    pub wall_start_s: Option<u64>,
    pub timeline: Vec<Step>,
    #[serde(default)]
    pub assert: Vec<Assertion>,
    /// A known failure of the core under test: the scenario must still fail, and the reason is
    /// reported. A scenario that starts passing fails the suite until this field is removed.
    #[serde(default)]
    pub expected_fail: Option<String>,
    /// Traces committed under `crates/guardedsleep-core/vectors/traces/` by `gs-sim bless-traces`.
    #[serde(default)]
    pub export_traces: Vec<TraceExport>,
}

fn first_seed() -> Seed {
    Seed(1)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PeerSpec {
    pub id: String,
    pub role: Role,
    /// Synthetic PSK name: `A` (default) or `B` (a different key).
    #[serde(default = "psk_a")]
    pub psk: String,
    #[serde(default)]
    pub paired_before: bool,
    pub heartbeat_interval_ms: Option<u64>,
    pub alarm_after_ms: Option<u64>,
    /// Baby: this pairing's own noise threshold and hold (`LinkConfig::noise_threshold`,
    /// `noise_hold_ms`), so a hub can be built from links with different gates
    /// (`parent-adjusts-sensitivity`).
    pub noise_threshold: Option<f64>,
    pub noise_hold_ms: Option<u64>,
    /// Baby: this pairing's audio tail (`LinkConfig::audio_tail_ms`).
    pub audio_tail_ms: Option<u64>,
    /// Direction of the monitoring line (first audio m-line) of this peer's local descriptions
    /// (default: baby `sendonly`, parent `recvonly`).
    pub sdp_direction: Option<String>,
    /// Direction of the talk line (second audio m-line; default: baby `recvonly`, parent
    /// `sendonly`).
    pub sdp_talk_direction: Option<String>,
    /// Baby: the mailbox set it sends the parent after each verification (`LinkConfig::mailboxes`).
    #[serde(default)]
    pub mailboxes: Vec<InviteMailbox>,
    /// The first-pairing window (`LinkConfig::pin_window_until_s`) as seconds of simulated wall
    /// clock after the start of the run: the invite expiry of the pairing.
    pub pin_window_s: Option<u64>,
    /// The device name this peer sends the other one at the first verification
    /// (`LinkConfig::device_name`).
    #[serde(default)]
    pub device_name: Option<String>,
    /// This device's wall clock is this many seconds off true time.
    #[serde(default)]
    pub wall_offset_s: i64,
    /// `LinkConfig::only_local`: "Only same Wi-Fi or my own server".
    #[serde(default)]
    pub only_local: bool,
    /// Baby: the name of the `BabyHub` this peer's link belongs to; the babies of one name share
    /// one hub, one noise gate and one microphone (`multi-parent-pairings`).
    #[serde(default)]
    pub hub: Option<String>,
    /// Baby: this parent pairing may manage the baby device (`LinkConfig::manager`,
    /// `parent-manager-role`).
    #[serde(default)]
    pub manager: bool,
    /// `parent-invites-parent`. Baby with `hub`: not a saved pairing; its config is what the
    /// platform builds when the hub asks for an invite (the pending link). Parent: joins by that
    /// invite, so the global `start` skips it and a `start` step for it begins the scan.
    #[serde(default)]
    pub invite: bool,
    /// Baby in a hub: the resume bits the platform persisted for this pairing; the hub starts as
    /// a resume after process death when any member has them (`BabyHub::set_resume`).
    #[serde(default)]
    pub resume: Option<PeerResume>,
}

/// `LinkResume` of a scenario peer.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PeerResume {
    #[serde(default)]
    pub in_grace: bool,
    #[serde(default)]
    pub trusted_in_session: bool,
}

fn psk_a() -> String {
    "A".into()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelaySpec {
    /// Test-only: every room id maps to one room, so peers with different PSKs (and therefore
    /// different derived rooms) end up next to each other.
    #[serde(default)]
    pub alias_rooms: bool,
    /// `SIGNALING_MAX_PARENTS` of the simulated server (ADR-017 section 10: default 1).
    #[serde(default = "one_usize")]
    pub parent_cap: usize,
    /// A compromised relay that rewrites every relayed SDP: `fingerprint_confusion` moves the real
    /// `a=fingerprint` value into an `s=` line and puts the relay's own certificate fingerprint on
    /// the real line (it terminates DTLS and forwards the DataChannel in both directions).
    #[serde(default)]
    pub sdp_rewrite: Option<String>,
    /// A relay that hands out the same client id to every connection of a role (`c-baby`,
    /// `c-parent`) instead of a fresh one, so MACs bound to a client id alone would replay.
    #[serde(default)]
    pub reuse_client_ids: bool,
    /// A relay that issues TURN credentials like `guardedsleep-server` (design section 7 of
    /// `alpha-connection-model`): an `ice_servers` frame to every member of a room that holds a
    /// baby and a parent, before the `members` update, and a fresh one at half the TTL while both
    /// stay joined. Without it the relay sends no ICE servers at all. Hosts are the relay's
    /// label (`relay-<i>.invalid`); the credentials are made up.
    #[serde(default)]
    pub ice: Option<IceSpec>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanRelaySpec {
    pub relay: usize,
    /// `host:port` the listener starts on (a private address literal); `lan_readdress` moves it.
    pub address: String,
    /// A rogue advertiser: it answers every `admit` with `welcome` without verifying the MAC and
    /// never relays a signal. Admission proves the client to the relay, never the reverse.
    #[serde(default)]
    pub rogue: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IceSpec {
    /// Credential lifetime in seconds (the core accepts 1 to 600).
    pub ttl_s: u64,
}

impl Default for RelaySpec {
    fn default() -> Self {
        Self {
            alias_rooms: false,
            parent_cap: 1,
            sdp_rewrite: None,
            reuse_client_ids: false,
            ice: None,
        }
    }
}

fn one_usize() -> usize {
    1
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TraceExport {
    pub peer: String,
    #[serde(default)]
    pub instance: u32,
    pub id: String,
}

/// One timeline entry. Which fields apply depends on `do`; see the README for the verb table.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub at: u64,
    #[serde(rename = "do")]
    pub verb: String,
    pub peer: Option<String>,
    /// Sender whose outgoing messages a fault affects (`baby`, `parent`, a peer id; default all).
    pub from: Option<String>,
    pub ms: Option<u64>,
    pub jitter_ms: Option<u64>,
    pub p: Option<f64>,
    pub for_ms: Option<u64>,
    /// `data` (DataChannel, default) or `signaling`.
    pub via: Option<String>,
    /// A fault only affects messages whose text contains this (e.g. `"parent_pin"`).
    pub message: Option<String>,
    pub gap_ms: Option<u64>,
    pub after_ms: Option<u64>,
    pub mode: Option<String>,
    pub role: Option<Role>,
    pub id: Option<String>,
    pub spoof_from: Option<bool>,
    pub act_after_ms: Option<u64>,
    /// `time_jump`: `kept` delivers one heartbeat per link at wake-up, `none` (default) delivers
    /// nothing, as if the peer had been lost during the gap.
    pub peer_traffic: Option<String>,
    pub emit_available: Option<bool>,
    /// `restart_process`: the mailbox set the restarted process is configured with (an app update
    /// that ships a new list).
    pub mailboxes: Option<Vec<InviteMailbox>>,
    /// The relay (mailbox index) a verb addresses; `signaling_down`, `signaling_up`,
    /// `reject_hello` and `relay_drop_signals` default to every relay, `replay_stop` and
    /// `ghost_join` to relay 0.
    pub relay: Option<usize>,
    /// `lan_readdress`: the `host:port` the LAN listener `relay` has from now on.
    pub address: Option<String>,
    /// `remove_parent_device`: the baby peer of the hub whose saved parent device `peer` (a
    /// manager parent) removes. The hub's per-run place id is looked up by the simulation.
    pub target: Option<String>,
    /// `input`: any `LinkInput` in its serde form.
    pub input: Option<Value>,
    /// `levels`, `talk_levels`: the RMS (0..1) fed every 100 ms for `for_ms`.
    pub rms: Option<f64>,
}

/// One check. The discriminating field is `event`, `never`, `state`, `max_level`,
/// `reaches_level`, `sent_signal` or `joined`.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Assertion {
    pub peer: String,
    #[serde(default)]
    pub note: Option<String>,
    pub event: Option<String>,
    pub never: Option<String>,
    #[serde(rename = "where")]
    pub where_: Option<Value>,
    /// Window `[lo, hi]` in simulated milliseconds (default: the whole run).
    pub within_ms: Option<[u64; 2]>,
    pub count: Option<usize>,
    pub count_min: Option<usize>,
    pub count_max: Option<usize>,
    /// `event` only: the matching event must happen `[lo, hi]` ms after the last DataChannel
    /// message the peer received (the core's `last_alive`).
    pub since_last_contact_ms: Option<[u64; 2]>,
    pub state: Option<String>,
    pub at_ms: Option<u64>,
    pub key: Option<String>,
    pub level: Option<u8>,
    pub max_level: Option<u8>,
    pub reaches_level: Option<u8>,
    pub sent_signal: Option<String>,
    pub joined: Option<bool>,
    /// The exact text of every frame this peer sent on a socket that never said `hello` (the
    /// reachability probes of a verified link): at least one, and no other text.
    pub preauth: Option<String>,
    /// The peer's core asked for exactly this many attempts (`create_attempt`) within `within_ms`:
    /// a clean setup converges on one attempt per side.
    pub attempts: Option<usize>,
    /// The peer asked for at least one attempt within `within_ms`, and every one of them carried
    /// a TURN entry whose credential had not expired at that time (the user name starts with the
    /// expiry in Unix seconds): `true` proves that renewed credentials reached the core.
    pub attempt_turn_valid: Option<bool>,
    /// The first real (non-probe) `noise_alert` of this peer carries the same `event_id` as the
    /// first real `noise_alert` of the named peer, and both exist.
    pub same_event_as: Option<String>,
}

impl Scenario {
    pub fn parse(text: &str) -> Result<Scenario, String> {
        let s: Scenario = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if s.schema != SCHEMA {
            return Err(format!("unsupported scenario schema {}", s.schema));
        }
        if !s.timeline.iter().any(|t| t.verb == "end") {
            return Err("timeline needs an `end` step".into());
        }
        Ok(s)
    }

    pub fn end_ms(&self) -> u64 {
        self.timeline
            .iter()
            .filter(|t| t.verb == "end")
            .map(|t| t.at)
            .min()
            .unwrap_or(60_000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r#"{
        "schema": "gs-scenario/1", "id": "x",
        "peers": [{ "id": "baby", "role": "baby" }],
        "timeline": [{ "at": 0, "do": "end" }]
        SPEC
    }"#;

    #[test]
    fn spec_marker_field_is_optional_and_kept() {
        let without = Scenario::parse(&MINIMAL.replace("SPEC", "")).expect("parses");
        assert_eq!(without.spec, None);
        // Built at run time so that the spec check does not read this fixture as a marker.
        let field = format!(r#", "{}": "{}""#, "spec", "some-capability/some-slug");
        let with = MINIMAL.replace("SPEC", &field);
        let with = Scenario::parse(&with).expect("parses");
        assert_eq!(with.spec.as_deref(), Some("some-capability/some-slug"));
    }
}
