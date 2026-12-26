//! The link quality model: thresholds, the 2-minute window and the 60 s hysteresis
//! (`quiet-link-no-rtp`, `link-supervision`).

use proptest::prelude::*;

use crate::link::{IceStats, LinkQuality, QualityCause, QualityModel};
use crate::protocol::{CandidateType, NetworkType};

const INTERVAL: u64 = 5_000;

/// One heartbeat that arrives every interval with the round-trip time `rtt`, for `beats` beats
/// from `start`. Returns the time after the last beat.
fn beats(m: &mut QualityModel, start: u64, beats: u64, rtt: u64) -> u64 {
    for i in 0..beats {
        let t = start + i * INTERVAL;
        m.on_heartbeat(t);
        m.on_rtt(t, rtt);
    }
    start + beats * INTERVAL
}

fn model() -> QualityModel {
    QualityModel::new(INTERVAL)
}

fn ice(sent: u32, received: u32) -> IceStats {
    IceStats {
        rtt_ms: None,
        consent_sent: sent,
        consent_received: received,
        local_candidate_type: None,
        network: None,
    }
}

// spec: link-supervision/quiet-night-on-a-good-network
#[test]
fn a_quiet_hour_at_100_ms_stays_good() {
    let mut m = model();
    for i in 0..720u64 {
        let t = i * INTERVAL;
        m.on_heartbeat(t);
        m.on_rtt(t, 100);
        assert_eq!(m.rating(t).quality, LinkQuality::Good, "at {t} ms");
    }
}

// spec: link-supervision/congested-mobile-cell
#[test]
fn a_round_trip_of_1_5_s_without_loss_is_slow_with_2_s_within_two_heartbeats() {
    let mut m = model();
    let end = beats(&mut m, 0, 2, 1_500);
    assert_eq!(
        m.rating(end).quality,
        LinkQuality::Slow {
            expected_delay_s: 2
        }
    );
}

// spec: link-supervision/congested-mobile-cell
#[test]
fn a_round_trip_above_2_s_is_poor() {
    let mut m = model();
    let end = beats(&mut m, 0, 2, 2_500);
    assert_eq!(m.rating(end).quality, LinkQuality::Poor);
}

// spec: link-supervision/congested-mobile-cell
#[test]
fn two_late_heartbeats_are_poor_and_one_is_slow() {
    let mut m = model();
    // Gaps above interval + 2 s are late: 5 s + 2 s = 7 s.
    for t in [0u64, 5_000, 10_000] {
        m.on_heartbeat(t);
        m.on_rtt(t, 100);
    }
    assert_eq!(m.rating(10_000).quality, LinkQuality::Good);
    m.on_heartbeat(19_000);
    m.on_rtt(19_000, 100);
    let one = m.rating(19_000).quality;
    assert!(
        matches!(one, LinkQuality::Slow { expected_delay_s } if expected_delay_s >= 4),
        "{one:?}"
    );
    m.on_heartbeat(28_000);
    m.on_rtt(28_000, 100);
    assert_eq!(m.rating(28_000).quality, LinkQuality::Poor);
}

// spec: link-supervision/congested-mobile-cell
#[test]
fn consent_replies_below_70_percent_are_poor_at_once() {
    let mut m = model();
    let end = beats(&mut m, 0, 4, 100);
    m.on_ice_stats(end, &ice(10, 5));
    assert_eq!(m.rating(end).quality, LinkQuality::Poor);
    let mut ok = model();
    let end = beats(&mut ok, 0, 4, 100);
    ok.on_ice_stats(end, &ice(10, 8));
    assert_eq!(ok.rating(end).quality, LinkQuality::Good);
}

// spec: link-supervision/congested-mobile-cell
#[test]
fn rtp_loss_of_10_percent_is_poor_and_5_percent_is_not() {
    let mut m = model();
    let end = beats(&mut m, 0, 4, 100);
    m.on_rtp_loss(end, 0.05);
    assert_ne!(m.rating(end).quality, LinkQuality::Poor);
    m.on_rtp_loss(end + 1, 0.10);
    assert_eq!(m.rating(end + 1).quality, LinkQuality::Poor);
}

// spec: link-supervision/browser-without-ice-statistics
#[test]
fn without_ice_statistics_the_heartbeats_alone_rate_the_link() {
    let mut m = model();
    let end = beats(&mut m, 0, 6, 700);
    let r = m.rating(end);
    assert_eq!(
        r.quality,
        LinkQuality::Slow {
            expected_delay_s: 1
        }
    );
    assert_eq!(r.cause, None);
}

// spec: link-supervision/browser-without-ice-statistics
#[test]
fn the_ice_round_trip_is_added_to_the_samples() {
    let mut m = model();
    let mut t = beats(&mut m, 0, 6, 100);
    for _ in 0..12 {
        m.on_ice_stats(
            t,
            &IceStats {
                rtt_ms: Some(3_000),
                ..ice(10, 10)
            },
        );
        t += 5_000;
    }
    assert_eq!(m.rating(t).quality, LinkQuality::Poor);
}

// spec: link-supervision/congested-mobile-cell
#[test]
fn a_slow_link_names_mobile_data_or_a_relay_as_the_cause() {
    for (candidate, network, cause) in [
        (None, Some(NetworkType::Cellular), QualityCause::MobileData),
        (
            Some(CandidateType::Relay),
            Some(NetworkType::Wifi),
            QualityCause::Relayed,
        ),
    ] {
        let mut m = model();
        let end = beats(&mut m, 0, 4, 1_500);
        m.on_ice_stats(
            end,
            &IceStats {
                local_candidate_type: candidate,
                network,
                ..ice(10, 10)
            },
        );
        let r = m.rating(end);
        assert!(matches!(r.quality, LinkQuality::Slow { .. }), "{r:?}");
        assert_eq!(r.cause, Some(cause));
    }
}

// spec: link-supervision/short-recovery
#[test]
fn a_slow_link_that_is_fast_again_stays_slow_for_60_s_then_turns_good() {
    let mut m = model();
    // Three minutes at 1.5 s fill the whole window.
    let slow_end = beats(&mut m, 0, 36, 1_500);
    assert!(matches!(
        m.rating(slow_end).quality,
        LinkQuality::Slow { .. }
    ));
    let mut t = slow_end;
    let rating_at = |m: &mut QualityModel, until: u64, t: &mut u64| {
        while *t < until {
            m.on_heartbeat(*t);
            m.on_rtt(*t, 100);
            *t += INTERVAL;
        }
        m.rating(until).quality
    };
    for after in [30_000u64, 55_000] {
        let q = rating_at(&mut m, slow_end + after, &mut t);
        assert!(
            matches!(q, LinkQuality::Slow { .. }),
            "still slow {after} ms after: {q:?}"
        );
    }
    // The 2-minute window has dropped every slow sample after 120 s; 60 s of calm come on top.
    let q = rating_at(&mut m, slow_end + 185_000, &mut t);
    assert_eq!(q, LinkQuality::Good);
}

// spec: link-supervision/short-recovery
#[test]
fn a_worse_rating_applies_at_once() {
    let mut m = model();
    let end = beats(&mut m, 0, 30, 100);
    assert_eq!(m.rating(end).quality, LinkQuality::Good);
    m.on_ice_stats(end, &ice(10, 2));
    assert_eq!(m.rating(end).quality, LinkQuality::Poor);
}

/// One ICE report every interval from `start`, taken in turn from `pattern` as (sent, received),
/// with heartbeats at 100 ms beside it. Returns the rating after each report.
fn consent_reports(
    m: &mut QualityModel,
    start: u64,
    reports: u64,
    pattern: &[(u32, u32)],
) -> Vec<LinkQuality> {
    (start / INTERVAL..start / INTERVAL + reports)
        .zip(pattern.iter().cycle())
        .map(|(beat, &(sent, received))| {
            let t = beat * INTERVAL;
            beats(m, t, 1, 100);
            m.on_ice_stats(t, &ice(sent, received));
            m.rating(t).quality
        })
        .collect()
}

// spec: link-supervision/consent-reply-still-in-flight
#[test]
fn a_reply_that_arrives_in_the_next_report_stays_good() {
    for pattern in [[(2, 1), (2, 3)], [(3, 2), (2, 3)]] {
        let mut m = model();
        let seen = consent_reports(&mut m, 0, 60, &pattern);
        assert!(
            seen.iter().all(|q| *q == LinkQuality::Good),
            "{pattern:?}: {seen:?}"
        );
    }
}

// spec: link-supervision/consent-reply-still-in-flight
#[test]
fn a_single_report_with_one_reply_outstanding_stays_good() {
    let mut m = model();
    assert_eq!(
        consent_reports(&mut m, 0, 1, &[(2, 1)]),
        vec![LinkQuality::Good]
    );
}

// spec: link-supervision/congested-mobile-cell
#[test]
fn half_of_the_replies_missing_turns_poor_within_80_s_on_a_good_link() {
    let mut m = model();
    consent_reports(&mut m, 0, 36, &[(2, 2)]);
    let seen = consent_reports(&mut m, 36 * INTERVAL, 16, &[(2, 1)]);
    assert_eq!(seen.first(), Some(&LinkQuality::Good), "{seen:?}");
    assert_eq!(seen.last(), Some(&LinkQuality::Poor), "{seen:?}");
}

// spec: link-supervision/congested-mobile-cell
#[test]
fn no_reply_at_all_turns_poor_within_40_s_on_a_good_link() {
    let mut m = model();
    consent_reports(&mut m, 0, 36, &[(2, 2)]);
    let seen = consent_reports(&mut m, 36 * INTERVAL, 8, &[(2, 0)]);
    assert_eq!(seen.last(), Some(&LinkQuality::Poor), "{seen:?}");
}

// spec: link-supervision/congested-mobile-cell
#[test]
fn no_reply_from_the_start_is_poor_after_two_reports() {
    let mut m = model();
    assert_eq!(
        consent_reports(&mut m, 0, 2, &[(2, 0)]),
        vec![LinkQuality::Good, LinkQuality::Poor]
    );
}

// spec: link-supervision/short-recovery
#[test]
fn a_link_that_lost_replies_turns_good_after_the_window_and_60_s() {
    let mut m = model();
    consent_reports(&mut m, 0, 24, &[(2, 0)]);
    // Lost replies leave the 2-minute window; the 60 s rule applies on top.
    let seen = consent_reports(&mut m, 24 * INTERVAL, 36, &[(2, 2)]);
    assert_eq!(seen.first(), Some(&LinkQuality::Poor), "{seen:?}");
    assert_eq!(seen.last(), Some(&LinkQuality::Good), "{seen:?}");
}

// spec: link-supervision/short-recovery
#[test]
fn lost_replies_say_nothing_once_the_reports_are_older_than_30_s() {
    let mut m = model();
    consent_reports(&mut m, 0, 4, &[(2, 0)]);
    let last = 3 * INTERVAL;
    let t = beats(&mut m, last + INTERVAL, 20, 100);
    assert_eq!(m.rating(t).quality, LinkQuality::Good);
}

// spec: link-supervision/consent-replies-stop
#[test]
fn replies_that_stop_after_a_full_good_window_are_poor_within_15_s() {
    let mut m = model();
    consent_reports(&mut m, 0, 36, &[(2, 2)]);
    let seen = consent_reports(&mut m, 36 * INTERVAL, 3, &[(2, 0)]);
    assert_eq!(seen.last(), Some(&LinkQuality::Poor), "{seen:?}");
}

// spec: link-supervision/consent-replies-stop
#[test]
fn a_30_s_gap_in_the_replies_is_poor() {
    let mut m = model();
    consent_reports(&mut m, 0, 36, &[(2, 2)]);
    let seen = consent_reports(&mut m, 36 * INTERVAL, 6, &[(2, 0)]);
    assert_eq!(seen.last(), Some(&LinkQuality::Poor), "{seen:?}");
}

// spec: link-supervision/congested-mobile-cell
#[test]
fn half_of_the_replies_missing_turns_poor_within_30_s_on_a_good_link() {
    let mut m = model();
    consent_reports(&mut m, 0, 36, &[(2, 2)]);
    let seen = consent_reports(&mut m, 36 * INTERVAL, 6, &[(2, 1)]);
    assert_eq!(seen.first(), Some(&LinkQuality::Good), "{seen:?}");
    assert_eq!(seen.last(), Some(&LinkQuality::Poor), "{seen:?}");
}

proptest! {
    // spec: link-supervision/consent-reply-still-in-flight
    /// Whichever checks are answered only in the next report, one at a time, at every phase and
    /// window edge the link stays good.
    #[test]
    fn one_reply_in_flight_at_any_report_stays_good(
        late in proptest::collection::vec(any::<bool>(), 1..80),
        checks in 2u32..4,
    ) {
        let mut carried = 0;
        let pattern: Vec<(u32, u32)> = late
            .iter()
            .map(|&late| {
                let out = u32::from(late);
                let received = checks - out + carried;
                carried = out;
                (checks, received)
            })
            .collect();
        let mut m = model();
        let seen = consent_reports(&mut m, 0, pattern.len() as u64, &pattern);
        prop_assert!(seen.iter().all(|q| *q == LinkQuality::Good), "{pattern:?}: {seen:?}");
    }
}
