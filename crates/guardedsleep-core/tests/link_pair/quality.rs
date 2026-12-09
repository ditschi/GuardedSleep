//! The link rating from the alert path: heartbeats alone, then the platform's statistics
//! (`quiet-link-no-rtp`, group 1).

use crate::common::*;
use guardedsleep_core::link::{IceStats, LinkEvent, LinkInput, LinkQuality, QualityCause};
use guardedsleep_core::protocol::{CandidateType, NetworkType};

fn rated(w: &World, n: usize, mark: usize) -> Vec<(LinkQuality, Option<QualityCause>)> {
    w.events_since(n, mark)
        .iter()
        .filter_map(|e| match e {
            LinkEvent::QualityChanged { quality, cause, .. } => Some((*quality, *cause)),
            _ => None,
        })
        .collect()
}

fn connected() -> World {
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.start(BABY, 1);
    w.start(PARENT, 2);
    w.advance(10_000);
    w
}

// spec: link-supervision/quiet-night-on-a-good-network
#[test]
fn a_quiet_connected_link_is_never_rated_down() {
    let mut w = connected();
    let m = w.mark(PARENT);
    w.advance(600_000);
    assert_eq!(rated(&w, PARENT, m), vec![]);
}

/// The parent's platform reports RTP counters for `attempt`; returns what was rated after.
fn rtp_report(attempt_offset: u32, lost: u64, received: u64) -> (World, usize) {
    let mut w = connected();
    let attempt = w.nodes[PARENT].link.live_attempt().unwrap();
    let m = w.mark(PARENT);
    w.input(
        PARENT,
        LinkInput::AttemptRtpStats {
            attempt: attempt + attempt_offset,
            lost,
            received,
        },
    );
    (w, m)
}

// spec: link-supervision/browser-without-ice-statistics
#[test]
fn rtp_loss_while_audio_flows_rates_the_link_poor_without_any_ice_statistics() {
    let (mut w, m) = rtp_report(0, 60, 400);
    assert_eq!(
        rated(&w, PARENT, m),
        vec![(LinkQuality::Poor, Some(QualityCause::RtpLoss))]
    );
    let m = w.mark(PARENT);
    w.advance(5_000);
    assert_eq!(rated(&w, PARENT, m), vec![]);
}

#[test]
fn statistics_of_a_closed_attempt_are_dropped() {
    let (w, m) = rtp_report(7, 40, 400);
    assert_eq!(rated(&w, PARENT, m), vec![]);
}

#[test]
fn the_baby_reports_its_candidate_type_and_network_in_its_status() {
    let mut w = connected();
    let attempt = w.nodes[BABY].link.live_attempt().unwrap();
    let m = w.mark(PARENT);
    w.input(
        BABY,
        LinkInput::AttemptIceStats {
            attempt,
            stats: IceStats {
                rtt_ms: Some(40),
                consent_sent: 2,
                consent_received: 2,
                local_candidate_type: Some(CandidateType::Relay),
                network: Some(NetworkType::Cellular),
            },
        },
    );
    w.advance(1_000);
    let status = w
        .events_since(PARENT, m)
        .iter()
        .rev()
        .find_map(|e| match e {
            LinkEvent::PeerStatus { status } => Some(status.clone()),
            _ => None,
        })
        .expect("a status reached the parent");
    assert_eq!(status.local_candidate, Some(CandidateType::Relay));
    assert_eq!(status.network, Some(NetworkType::Cellular));
}
