//! Timeline verbs that act on the simulated relays.

use super::*;

impl World {
    /// Runs `apply` once per relay the step addresses, with that relay selected.
    fn on_targeted_servers(&mut self, st: &Step, mut apply: impl FnMut(&mut World)) {
        for srv in self.targeted_servers(st) {
            self.select_server(srv);
            apply(self);
        }
    }

    pub(super) fn verb_signaling_down(&mut self, st: &Step) {
        self.on_targeted_servers(st, World::signaling_down);
    }

    pub(super) fn verb_signaling_up(&mut self, st: &Step) {
        self.on_targeted_servers(st, World::signaling_up);
    }

    /// The selected relay accepts connections again and restarts its liveness sweep.
    fn signaling_up(&mut self) {
        self.server.up = true;
        self.server.sweep_gen += 1;
        let (r#gen, srv) = (self.server.sweep_gen, self.cur_server);
        self.push(self.now + SWEEP_MS, 3, RelayEv::Sweep { r#gen, srv });
    }

    /// A router restart moves a LAN listener to a new address: every socket to it drops and the
    /// old address leads nowhere. The platform's reports of the new address are separate steps.
    pub(super) fn verb_lan_readdress(&mut self, st: &Step) {
        let (Some(relay), Some(address)) = (st.relay, st.address.as_deref()) else {
            self.violations
                .push("lan_readdress needs `relay` and `address`".into());
            return;
        };
        if !self.lan_relays.contains_key(&relay) {
            self.violations
                .push(format!("lan_readdress: relay {relay} is no LAN relay"));
            return;
        }
        self.lan_relays.insert(relay, format!("ws://{address}"));
        self.select_server(relay);
        self.signaling_down();
        self.signaling_up();
    }

    /// A relay that stays up, answers pings and takes frames, but delivers no `signal`.
    pub(super) fn verb_relay_drop_signals(&mut self, st: &Step) {
        let on = st.mode.as_deref() != Some("off");
        self.on_targeted_servers(st, |w| w.server.drop_signals = on);
    }

    pub(super) fn verb_reject_hello(&mut self, st: &Step) {
        let for_ms = st.for_ms.unwrap_or(u64::MAX - self.now);
        let until = self.now.saturating_add(for_ms);
        self.on_targeted_servers(st, |w| w.server.reject_hello_until = until);
    }
}
