//! Quiet link without an RTP stream (`quiet-link-no-rtp`, group 1): the 5 s heartbeat, the quality
//! rating, the Opus profile in the remote description, the send-leak notice and the resume check.

use crate::common::*;
use crate::support::{close_times, last_message_from};
use guardedsleep_core::link::{IceStats, LinkEvent, LinkInput, LinkQuality, LinkState};
use guardedsleep_core::protocol::{CandidateType, DeviceStatus, NetworkType};

fn stats(rtt_ms: Option<u64>, sent: u32, received: u32) -> IceStats {
    IceStats {
        rtt_ms,
        consent_sent: sent,
        consent_received: received,
        local_candidate_type: None,
        network: None,
    }
}

fn live(w: &World, n: usize) -> u32 {
    w.nodes[n].link.live_attempt().expect("a live attempt")
}

fn qualities(w: &World, n: usize, mark: usize) -> Vec<LinkQuality> {
    w.events_since(n, mark)
        .iter()
        .filter_map(|e| match e {
            LinkEvent::QualityChanged { quality, .. } => Some(*quality),
            _ => None,
        })
        .collect()
}

fn peer_statuses(w: &World, n: usize) -> Vec<DeviceStatus> {
    w.nodes[n]
        .events
        .iter()
        .filter_map(|e| match e {
            LinkEvent::PeerStatus { status } => Some(status.clone()),
            _ => None,
        })
        .collect()
}

fn first_loss_times(w: &mut World, end: u64) -> [Option<u64>; 2] {
    let mut lost = [None, None];
    while w.now < end {
        w.advance_by(1, 1);
        for n in [BABY, PARENT] {
            if lost[n].is_none() && w.state(n) != LinkState::Connected {
                lost[n] = Some(w.now);
            }
        }
    }
    lost
}

#[test]
fn a_silent_peer_is_alive_at_15_000_ms_and_lost_at_15_001_ms() {
    // spec: link-supervision/peer-goes-silent
    for who in [BABY, PARENT] {
        let mut w = World::connected();
        w.advance(3_000);
        w.set_net(who, false);
        let last = [last_message_from(&w, PARENT), last_message_from(&w, BABY)];
        let end = last[0].max(last[1]) + 15_010;
        let lost = first_loss_times(&mut w, end);
        for n in [BABY, PARENT] {
            assert_eq!(lost[n], Some(last[n] + 15_001), "node {n} (offline: {who})");
            assert!(
                close_times(&w, n).contains(&(last[n] + 15_001)),
                "node {n}: close_attempt at 15 001 ms, got {:?}",
                close_times(&w, n)
            );
        }
    }
}

#[test]
fn consent_replies_below_70_percent_rate_the_link_poor_at_once() {
    // spec: link-supervision/congested-mobile-cell
    let mut w = World::connected();
    w.advance(30_000);
    let (mark, attempt) = (w.mark(PARENT), live(&w, PARENT));
    w.input(
        PARENT,
        LinkInput::IceStats {
            attempt,
            stats: stats(Some(80), 10, 5),
        },
    );
    assert_eq!(qualities(&w, PARENT, mark), vec![LinkQuality::Poor]);
}

#[test]
fn rtp_loss_of_10_percent_rates_the_link_poor_at_once() {
    // spec: link-supervision/congested-mobile-cell
    let mut w = World::connected();
    w.advance(30_000);
    let mark = w.mark(PARENT);
    w.input(PARENT, LinkInput::RtpLoss { fraction: 0.10 });
    assert_eq!(qualities(&w, PARENT, mark), vec![LinkQuality::Poor]);
}

#[test]
fn a_quiet_minute_on_a_good_network_gives_no_quality_warning() {
    // spec: link-supervision/quiet-night-on-a-good-network
    let mut w = World::connected();
    let (mark, attempt) = (w.mark(PARENT), live(&w, PARENT));
    for _ in 0..12 {
        w.advance(5_000);
        w.input(
            PARENT,
            LinkInput::IceStats {
                attempt,
                stats: stats(Some(40), 10, 10),
            },
        );
    }
    let q = qualities(&w, PARENT, mark);
    assert!(q.iter().all(|q| *q == LinkQuality::Good), "{q:?}");
    // A positive control in the same run: the same input with lost consent does warn, once the
    // loss outweighs the good minute in the window.
    for _ in 0..8 {
        w.advance(5_000);
        w.input(
            PARENT,
            LinkInput::IceStats {
                attempt,
                stats: stats(Some(40), 10, 1),
            },
        );
    }
    assert_eq!(qualities(&w, PARENT, mark).last(), Some(&LinkQuality::Poor));
}

#[test]
fn lost_consent_replies_of_a_former_connection_do_not_count() {
    // spec: link-supervision/consent-reply-still-in-flight
    let mut w = World::connected();
    w.advance(3_000);
    let attempt = live(&w, PARENT);
    let report = |w: &mut World, attempt, received| {
        w.input(
            PARENT,
            LinkInput::IceStats {
                attempt,
                stats: stats(Some(40), 10, received),
            },
        );
    };
    report(&mut w, attempt, 0);
    w.set_net(PARENT, false);
    w.advance(20_000);
    w.set_net(PARENT, true);
    w.advance(30_000);
    let next = live(&w, PARENT);
    assert_ne!(next, attempt, "a new attempt connected");
    let mark = w.mark(PARENT);
    report(&mut w, next, 8);
    let q = qualities(&w, PARENT, mark);
    assert!(q.iter().all(|q| *q == LinkQuality::Good), "{q:?}");
}

#[test]
fn the_baby_status_carries_the_candidate_kind_and_network_type_to_the_parent() {
    // spec: link-supervision/congested-mobile-cell
    let mut w = World::connected();
    w.advance(10_000);
    let attempt = live(&w, BABY);
    w.input(
        BABY,
        LinkInput::IceStats {
            attempt,
            stats: IceStats {
                local_candidate_type: Some(CandidateType::Relay),
                network: Some(NetworkType::Cellular),
                ..stats(Some(900), 10, 10)
            },
        },
    );
    w.advance(1_000);
    let last = peer_statuses(&w, PARENT).pop().expect("a status arrived");
    assert_eq!(last.local_candidate, Some(CandidateType::Relay));
    assert_eq!(last.network, Some(NetworkType::Cellular));
}

#[test]
fn both_remote_descriptions_carry_the_opus_profile_and_the_pairing_still_verifies() {
    // spec: audio-monitoring/default-profile
    let mut w = World::pair(&PSK_A, &PSK_A);
    w.nodes[BABY].opus_sdp = true;
    w.nodes[PARENT].opus_sdp = true;
    w.connect_pair();
    w.advance(3_000);
    // The fingerprint check ran on the received text and the pair verified.
    w.assert_both_connected();
    for n in [BABY, PARENT] {
        let sdps = &w.nodes[n].remote_sdps;
        assert!(!sdps.is_empty(), "node {n} applied a remote description");
        for sdp in sdps {
            assert!(sdp.contains("maxaveragebitrate=24000"), "node {n}: {sdp}");
            assert!(sdp.contains("useinbandfec=1;usedtx=0"), "node {n}: {sdp}");
            assert!(sdp.contains("\r\na=ptime:60\r\n"), "node {n}: {sdp}");
            assert_eq!(sdp.matches("a=fingerprint:").count(), 1, "node {n}: {sdp}");
        }
    }
}

#[test]
fn a_send_leak_shows_the_baby_one_notice_and_tells_the_parent() {
    // spec: audio-monitoring/browser-that-keeps-sending
    let mut w = World::connected();
    w.advance(3_000);
    w.input(BABY, LinkInput::QuietSendLeak { kbps: 40 });
    w.advance(500);
    w.input(BABY, LinkInput::QuietSendLeak { kbps: 40 });
    w.advance(1_000);
    let notices: Vec<_> = w.nodes[BABY]
        .events
        .iter()
        .filter(|e| matches!(e, LinkEvent::QuietSendLeak { .. }))
        .collect();
    // 40 kbit/s over 10 h is 180 MB.
    assert_eq!(
        notices,
        vec![&LinkEvent::QuietSendLeak {
            kbps: 40,
            mb_per_night: 180
        }]
    );
    let last = peer_statuses(&w, PARENT).pop().expect("a status arrived");
    assert_eq!(last.send_leak_kbps, Some(40));
}

fn mic_attaches(w: &World) -> usize {
    w.nodes[BABY].mic_calls.iter().filter(|on| **on).count()
}

#[test]
fn the_first_resume_failure_attaches_once_more_and_the_second_tells_the_parent() {
    // spec: audio-monitoring/audio-does-not-resume
    let mut w = World::connected();
    quiet(&mut w, 1_000);
    loud(&mut w, 1_000);
    let before = mic_attaches(&w);
    assert!(before >= 1, "the loud room attached the microphone");
    w.input(BABY, LinkInput::AudioResumeFailed);
    assert_eq!(
        mic_attaches(&w),
        before + 1,
        "one more attach after the first failure"
    );
    assert!(
        peer_statuses(&w, PARENT)
            .iter()
            .all(|s| s.no_sound != Some(true)),
        "one failure is not yet reported"
    );
    w.input(BABY, LinkInput::AudioResumeFailed);
    w.advance(1_000);
    assert_eq!(mic_attaches(&w), before + 1, "no third attach");
    let last = peer_statuses(&w, PARENT).pop().expect("a status arrived");
    assert_eq!(last.no_sound, Some(true));
}

#[test]
fn noise_events_still_reach_the_parent_after_the_resume_failed_twice() {
    // spec: audio-monitoring/audio-does-not-resume
    let mut w = World::connected();
    loud(&mut w, 1_000);
    w.input(BABY, LinkInput::AudioResumeFailed);
    w.input(BABY, LinkInput::AudioResumeFailed);
    w.advance(1_000);
    let status = peer_statuses(&w, PARENT).pop().expect("a status arrived");
    assert_eq!(status.no_sound, Some(true), "the failure is reported");
    quiet(&mut w, 130_000);
    let before = noise_alerts(&w);
    loud(&mut w, 1_000);
    w.advance(1_000);
    assert_eq!(
        noise_alerts(&w),
        before + 1,
        "a new noise event reached the parent"
    );
}
