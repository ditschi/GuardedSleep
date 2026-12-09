//! The log canary of a run (AGENTS.md section 7.6).

use super::driver::is_tick_input;
use super::*;
use crate::canary::Scope;

/// State of the log canary of one run: the known values plus the ones the run draws.
pub(super) struct CanaryRun {
    pub set: CanarySet,
    /// `(canary, encoding, kind)` already reported, so one leak is one violation.
    pub reported: BTreeSet<(String, String, String)>,
    /// The parent secret of the first simulated pairing (the core draws it at run time).
    pub parent_secret: Option<Vec<u8>>,
    pub lines: u64,
}

impl CanaryRun {
    /// Learns the run-time values an action carries: the parent secret (in `ParentPinned`, before
    /// the action that sends it, in the very same list), the pin message and TURN passwords.
    fn learn(&mut self, act: &LinkAction) {
        match act {
            LinkAction::Emit {
                event: LinkEvent::ParentPinned { secret, .. },
            } if self.parent_secret.is_none() => {
                self.parent_secret = Some(secret.bytes.clone());
                self.set.add_parent_secret(&secret.bytes);
            }
            LinkAction::SendData { text, .. } if carries_parent_pin(text) => {
                self.set.add_pin_message(text);
            }
            LinkAction::CreateAttempt { ice_servers, .. } => {
                for cred in ice_servers.iter().filter_map(|s| s.credential.as_deref()) {
                    self.set.add_turn_password(cred);
                }
            }
            _ => {}
        }
    }
}

/// A PSK a scenario names itself: neither of the two synthetic ones the canary knows already.
fn custom_psk(psk: &[u8]) -> bool {
    psk != synthetic_psk("A") && psk != synthetic_psk("B")
}

/// Whether the action or input travels on the wire, where the room id and SDP are allowed.
fn action_is_wire(act: &LinkAction) -> bool {
    matches!(
        act,
        LinkAction::MailboxSend { .. }
            | LinkAction::SendData { .. }
            | LinkAction::SetRemoteDescription { .. }
            | LinkAction::AddIceCandidate { .. }
    )
}

impl World {
    /// Turns the log canary on (AGENTS.md section 7.6): from now on everything a platform could
    /// log is scanned for the PSKs of the run (known), the seeds, the keys derived from them, the
    /// room ids, plaintext SDP and, once the first pairing has drawn it, the parent secret.
    ///
    /// "Log" here is the `{:?}` text of every input the core receives, of every action and event
    /// it returns and of every config: the worst a careless driver could print. Wire payloads (a
    /// mailbox frame, an SDP in transit) may carry the room id and SDP by design, so for those
    /// lines only the secrets are checked. Call before [`World::run`].
    pub fn enable_log_canary(&mut self) {
        let mut set = CanarySet::new();
        set.add_pairing("", &synthetic_psk("A"));
        set.add_pairing("_other", &synthetic_psk("B"));
        for ac in &self.actors {
            if let Some(psk) = decode_psk(&ac.cfg.psk_b64url).filter(|p| custom_psk(p)) {
                set.add_pairing(&format!("_{}", ac.name), &psk);
            }
            set.add_seed(&format!("seed_{}_run0", ac.name), &ac.cfg.seed);
            if ac.cfg.role == Role::Baby && !ac.cfg.device_name.is_empty() {
                set.add_baby_device_name(&ac.name, &ac.cfg.device_name);
            }
        }
        set.add_sdp_markers();
        self.canary = Some(CanaryRun {
            set,
            reported: BTreeSet::new(),
            parent_secret: None,
            lines: 0,
        });
        let configs: Vec<(usize, String)> = self
            .actors
            .iter()
            .enumerate()
            .map(|(i, ac)| (i, format!("{:?}", ac.cfg)))
            .collect();
        for (i, text) in configs {
            self.log_line(i, "config", &text, false);
        }
    }

    /// The canary list of the run (names only matter to callers and tests).
    pub fn canary_set(&self) -> Option<&CanarySet> {
        self.canary.as_ref().map(|c| &c.set)
    }

    /// The parent secret of the first pairing, once the run has drawn it.
    pub fn canary_parent_secret(&self) -> Option<&[u8]> {
        self.canary
            .as_ref()
            .and_then(|c| c.parent_secret.as_deref())
    }

    /// How many log lines the canary has scanned.
    pub fn canary_lines(&self) -> u64 {
        self.canary.as_ref().map_or(0, |c| c.lines)
    }

    /// One log line of actor `a`; a leak becomes a violation (the canary name and encoding, never
    /// the value). Public so a test can plant a leak through the very same path.
    pub fn log_line(&mut self, a: impl Into<ActorIx>, kind: &str, text: &str, wire: bool) {
        let a = a.into();
        let name = self
            .actors
            .get(a.index())
            .map_or("?", |ac| ac.name.as_str())
            .to_owned();
        let now = self.now;
        let Some(c) = self.canary.as_mut() else {
            return;
        };
        c.lines += 1;
        let place = format!("sim log of {name} at t={now} ({kind})");
        let scope = if wire { Scope::Wire } else { Scope::Log };
        let hits = c.set.scan(&place, text.as_bytes(), scope);
        for h in hits {
            let key = (h.canary.clone(), h.encoding.clone(), kind.to_owned());
            if c.reported.insert(key) {
                self.violations.push(format!(
                    "log canary: {} ({}) in {place}",
                    h.canary, h.encoding
                ));
            }
        }
    }

    /// Logs one input the core is about to receive (wall clock and ticks say nothing).
    pub(super) fn log_input(&mut self, a: ActorIx, input: &LinkInput) {
        if self.canary.is_none() || is_tick_input(input) {
            return;
        }
        if let (Some(c), LinkInput::AmbientFrames { values }) = (self.canary.as_mut(), input) {
            // Learned before the line is scanned: the input's own `Debug` must not show them.
            c.set.add_ambient_values(values);
        }
        let wire = matches!(
            input,
            LinkInput::MailboxFrame { .. }
                | LinkInput::AttemptLocalDescription { .. }
                | LinkInput::AttemptLocalIce { .. }
                | LinkInput::AttemptDataMessage { .. }
        );
        self.log_line(a, "input", &format!("{input:?}"), wire);
    }

    pub(super) fn log_actions(&mut self, a: ActorIx, actions: &[LinkAction]) {
        let Some(c) = self.canary.as_mut() else {
            return;
        };
        for act in actions {
            c.learn(act);
        }
        for act in actions {
            self.log_line(a, "action", &format!("{act:?}"), action_is_wire(act));
        }
    }
}
