//! Battery and charger events of the baby that the parent sees.

use crate::common::*;
use guardedsleep_core::link::LinkEvent;
use guardedsleep_core::protocol::DeviceStatus;

fn battery(pct: u8, charging: bool) -> DeviceStatus {
    DeviceStatus {
        battery_pct: Some(pct),
        charging: Some(charging),
        ..Default::default()
    }
}

fn low_events(w: &World) -> Vec<(u8, bool)> {
    w.nodes[PARENT]
        .events
        .iter()
        .filter_map(|e| match e {
            LinkEvent::LowBattery { pct, critical } => Some((*pct, *critical)),
            _ => None,
        })
        .collect()
}

#[test]
fn low_battery_fires_once_per_crossing() {
    let mut w = World::connected();
    w.status_input(BABY, battery(40, false));
    w.status_input(BABY, battery(20, false));
    assert!(low_events(&w).is_empty());
    w.status_input(BABY, battery(10, false));
    w.status_input(BABY, battery(10, false));
    w.status_input(BABY, battery(15, false));
    assert_eq!(low_events(&w), vec![(10, false)]);
    w.status_input(BABY, battery(0, false));
    assert_eq!(low_events(&w), vec![(10, false), (0, true)]);
    w.status_input(BABY, battery(0, false));
    w.status_input(BABY, battery(5, false));
    assert_eq!(
        low_events(&w).len(),
        2,
        "no repeat inside the same crossing"
    );
    // Re-arm above 15 %, then cross again.
    w.status_input(BABY, battery(60, false));
    w.status_input(BABY, battery(10, false));
    assert_eq!(low_events(&w).len(), 3);
    assert_eq!(low_events(&w)[2], (10, false));
}

#[test]
fn critical_battery_fires_even_while_charging_low_does_not() {
    let mut w = World::connected();
    w.status_input(BABY, battery(10, true));
    assert!(low_events(&w).is_empty(), "10 % while charging is fine");
    w.status_input(BABY, battery(0, true));
    assert_eq!(low_events(&w), vec![(0, true)]);
}

#[test]
fn charger_unplugged_fires_on_the_true_to_false_edge_only() {
    let mut w = World::connected();
    let n = |w: &World| {
        w.nodes[PARENT]
            .events
            .iter()
            .filter(|e| matches!(e, LinkEvent::ChargerUnplugged))
            .count()
    };
    w.status_input(BABY, battery(80, false));
    assert_eq!(n(&w), 0, "unknown to not charging is not an unplug");
    w.status_input(BABY, battery(80, true));
    assert_eq!(n(&w), 0);
    w.status_input(BABY, battery(80, false));
    assert_eq!(n(&w), 1);
    w.status_input(BABY, battery(75, false));
    assert_eq!(n(&w), 1);
}
