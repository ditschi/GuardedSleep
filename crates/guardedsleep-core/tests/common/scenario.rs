//! Drivers that several test binaries share: a connected pair, an outage of one device and the
//! baby's microphone level.

use guardedsleep_core::link::{LinkEvent, LinkInput, LinkState};

use super::{BABY, PARENT, PSK_A, World};

impl World {
    /// A baby and a parent with the same key, verified and connected.
    pub fn connected() -> Self {
        let mut w = World::pair(&PSK_A, &PSK_A);
        w.connect_pair();
        w
    }

    /// Media never opens, both devices started: every attempt stays unanswered.
    pub fn blocked_media() -> Self {
        let mut w = World::resumed_pair(&PSK_A, &PSK_A);
        w.block_media = true;
        w.start_both();
        w
    }

    /// Both devices started (baby with entropy 1, parent with 2), no time passed.
    pub fn start_both(&mut self) {
        self.start(BABY, 1);
        self.start(PARENT, 2);
    }

    /// Both devices restarted, as after a process death of each.
    pub fn restart_both(&mut self) {
        self.restart(BABY, 11);
        self.restart(PARENT, 12);
    }

    /// Both devices report `Connected`.
    pub fn assert_both_connected(&self) {
        assert_eq!(self.state(BABY), LinkState::Connected);
        assert_eq!(self.state(PARENT), LinkState::Connected);
    }

    /// Node `n` loses its network for `down_ms`, gets it back and `up_ms` pass.
    pub fn outage(&mut self, n: usize, down_ms: u64, up_ms: u64) {
        self.set_net(n, false);
        self.advance(down_ms);
        self.set_net(n, true);
        self.advance(up_ms);
    }
}

/// The baby's microphone level `rms` for `ms`, in 100 ms steps.
pub fn baby_level(w: &mut World, ms: u64, rms: f64) {
    for _ in 0..(ms / 100) {
        w.advance_by(100, 100);
        w.input(BABY, LinkInput::AudioLevel { rms });
    }
}

pub fn loud(w: &mut World, ms: u64) {
    baby_level(w, ms, 0.5);
}

pub fn quiet(w: &mut World, ms: u64) {
    baby_level(w, ms, 0.01);
}

/// The parent pauses noise alerts for the next `ms`.
pub fn pause_for(w: &mut World, ms: u64) {
    w.input(
        PARENT,
        LinkInput::StartPause {
            duration_ms: ms,
            undo_extended: false,
        },
    );
}

/// The noise alerts (no probes) the parent has seen.
pub fn noise_alerts(w: &World) -> usize {
    w.nodes[PARENT]
        .events
        .iter()
        .filter(|e| matches!(e, LinkEvent::NoiseAlert { probe: false, .. }))
        .count()
}

/// The baby is loud for 3 s and then quiet for `quiet_ms`; only now a parent shows up and the
/// pair connects.
pub fn parent_joins_after_noise(quiet_ms: u64) -> World {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    loud(&mut w, 3_000);
    quiet(&mut w, quiet_ms);
    w.start(PARENT, 2);
    w.advance(5_000);
    assert_eq!(w.state(PARENT), LinkState::Connected);
    w
}

/// The `LowBattery` events (`pct`, `critical`) the parent got from the baby's battery reports.
pub fn low_battery_events(w: &World) -> Vec<(u8, bool)> {
    w.nodes[PARENT]
        .events
        .iter()
        .filter_map(|e| match e {
            LinkEvent::LowBattery { pct, critical } => Some((*pct, *critical)),
            _ => None,
        })
        .collect()
}
