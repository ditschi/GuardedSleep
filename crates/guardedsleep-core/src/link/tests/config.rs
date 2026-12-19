//! `LinkConfig` validation, its JSON contract and the redaction of its secrets.

use super::common::*;
use crate::link::*;
use crate::pairing::ParentSecret;
use crate::pairing::encode_psk;
use crate::protocol::Role;
use crate::session::ConfigError;
use serde_json::json;

#[test]
fn a_project_host_must_be_a_lower_case_dns_name() {
    for bad in [
        "",
        "GS.example",
        "gs.example/x",
        "gs example",
        "gs.example:443",
    ] {
        let mut c = cfg(Role::Baby);
        c.project_host = Some(bad.into());
        assert_eq!(
            Link::new(c).err(),
            Some(ConfigError::InvalidProjectHost),
            "{bad}"
        );
    }
    let mut c = cfg(Role::Baby);
    c.project_host = Some("gs.example-1.org".into());
    assert!(Link::new(c).is_ok());
}

#[test]
fn config_validation_enforces_interval_and_liveness_invariants() {
    // spec: link-supervision/link-without-a-psk
    // spec: link-supervision/heartbeat-interval-bounds
    // spec: link-supervision/alarm-at-the-level-3-threshold
    // spec: link-supervision/alarm-too-close-to-liveness
    let ok = |interval: u64, alarm: u64| {
        let mut c = cfg(Role::Baby);
        c.heartbeat_interval_ms = interval;
        c.alarm_after_ms = alarm;
        Link::new(c).is_ok()
    };
    assert!(ok(10_000, 60_000));
    assert!(ok(5_000, 35_000), "liveness 15 s + 20 s");
    assert!(!ok(5_000, 34_999));
    assert!(!ok(4_999, 60_000));
    assert!(ok(10_000, 45_000), "liveness 25 s + 20 s");
    assert!(!ok(10_000, 44_999));
    assert!(!ok(10_001, 120_000));
    assert!(!ok(15_000, 120_000));
    assert!(!ok(0, 60_000));
    assert!(!ok(10_000, 180_000), "alarm must precede level 3");
    assert!(ok(10_000, 179_999));
    let mut c = cfg(Role::Baby);
    c.psk_b64url = "%%%".into();
    assert_eq!(Link::new(c).err(), Some(ConfigError::InvalidPsk));
    let mut c = cfg(Role::Baby);
    c.psk_b64url = String::new();
    assert_eq!(Link::new(c).err(), Some(ConfigError::InvalidPsk));
    for len in [1usize, 16, 31, 33, 64] {
        let mut c = cfg(Role::Baby);
        c.psk_b64url = encode_psk(&vec![5u8; len]);
        assert_eq!(
            Link::new(c).err(),
            Some(ConfigError::InvalidPsk),
            "{len}-byte PSK"
        );
    }
}

#[test]
fn dtls_fingerprint_is_required_by_default_and_old_configs_still_parse() {
    assert!(cfg(Role::Baby).require_dtls_fingerprint);
    let c: LinkConfig = serde_json::from_value(json!({
        "role": "baby",
        "psk_b64url": encode_psk(&[3u8; 32]),
        "seed": "07".repeat(32),
        "heartbeat_interval_ms": 10000,
        "alarm_after_ms": 60000,
        "noise_threshold": 0.2,
        "noise_hold_ms": 300
    }))
    .unwrap();
    assert!(c.require_dtls_fingerprint);
}

#[test]
fn liveness_is_twice_the_interval_plus_five_seconds() {
    let mut c = cfg(Role::Parent);
    assert_eq!(c.liveness_ms(), 15_000);
    c.heartbeat_interval_ms = 10_000;
    assert_eq!(c.liveness_ms(), 25_000);
    c.heartbeat_interval_ms = 5_000;
    assert_eq!(c.liveness_ms(), 15_000);
}

#[test]
fn construction_needs_a_32_byte_seed() {
    // spec: link-supervision/missing-seed
    for bad in [0usize, 1, 31, 33, 64] {
        let c = LinkConfig::with_defaults(Role::Baby, encode_psk(&[3u8; 32]), &vec![1u8; bad]);
        assert_eq!(Link::new(c).err(), Some(ConfigError::InvalidSeed), "{bad}");
    }
    // A config without the field does not even parse.
    let missing = serde_json::from_value::<LinkConfig>(json!({
        "role": "baby",
        "psk_b64url": encode_psk(&[3u8; 32]),
        "heartbeat_interval_ms": 10000,
        "alarm_after_ms": 60000,
        "noise_threshold": 0.2,
        "noise_hold_ms": 300
    }));
    assert!(missing.is_err());
}

#[test]
fn a_config_without_an_audio_tail_gets_the_default_of_15_seconds() {
    // spec: audio-monitoring/audio-tail-choices-and-default
    let mut v = serde_json::to_value(cfg(Role::Baby)).unwrap();
    v.as_object_mut().unwrap().remove("audio_tail_ms");
    let c: LinkConfig = serde_json::from_value(v).unwrap();
    assert_eq!(c.audio_tail_ms, 15_000);
}

#[test]
fn the_seed_is_hex_in_json_and_never_in_debug() {
    let c = cfg(Role::Parent);
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["seed"], "07".repeat(32));
    let back: LinkConfig = serde_json::from_value(v).unwrap();
    assert_eq!(back, c);
    let mut bad = serde_json::to_value(&c).unwrap();
    bad["seed"] = json!("zz");
    assert!(serde_json::from_value::<LinkConfig>(bad).is_err());
    let dbg = format!("{c:?}");
    assert!(!dbg.contains("0707"), "{dbg}");
    assert!(!dbg.contains(&c.psk_b64url), "{dbg}");
}

#[test]
fn the_parent_secret_in_the_config_is_validated_redacted_and_taken() {
    let secret = ParentSecret {
        bytes: (0..32).collect(),
    };
    let mut c = cfg(Role::Baby);
    c.pinned_parent = Some(secret.clone());
    let text = format!("{c:?}");
    assert!(text.contains("pinned_parent"), "{text}");
    assert!(!text.contains("0001"), "{text}");
    // JSON form: 64 hex characters; absent and null mean no pin.
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["pinned_parent"].as_str().map(str::len), Some(64));
    assert_eq!(serde_json::from_value::<LinkConfig>(v).unwrap(), c);
    let mut none = serde_json::to_value(cfg(Role::Baby)).unwrap();
    none.as_object_mut().unwrap().remove("pinned_parent");
    assert_eq!(
        serde_json::from_value::<LinkConfig>(none)
            .unwrap()
            .pinned_parent,
        None
    );
    // A secret of the wrong length is a configuration error.
    c.pinned_parent = Some(ParentSecret { bytes: vec![1; 31] });
    assert_eq!(Link::new(c).err(), Some(ConfigError::InvalidParentSecret));
    // The core keeps the only copy: the config it holds no longer carries the secret.
    let mut c = cfg(Role::Baby);
    c.pinned_parent = Some(secret);
    let l = Link::new(c).unwrap();
    assert!(l.cfg.pinned_parent.is_none());
    assert!(l.trust.pin.is_some() && l.env.sess.has_parent_pin());
}

// spec: link-supervision/heartbeat-interval-bounds
#[test]
fn the_default_heartbeat_interval_is_5_s_with_liveness_15_s() {
    let c = cfg(Role::Baby);
    assert_eq!(c.heartbeat_interval_ms, 5_000);
    assert_eq!(c.liveness_ms(), 15_000);
}

// spec: link-supervision/heartbeat-interval-bounds
#[test]
fn only_intervals_from_5_000_to_10_000_ms_are_valid() {
    for (interval, liveness) in [
        (5_000u64, Some(15_000u64)),
        (10_000, Some(25_000)),
        (4_999, None),
        (10_001, None),
    ] {
        let mut c = cfg(Role::Baby);
        c.heartbeat_interval_ms = interval;
        match liveness {
            Some(l) => {
                assert_eq!(c.liveness_ms(), l, "{interval}");
                assert!(Link::new(c).is_ok(), "{interval}");
            }
            None => assert_eq!(
                Link::new(c).err(),
                Some(ConfigError::InvalidTiming),
                "{interval}"
            ),
        }
    }
}

// spec: pairing/baby-device-name-never-leaves-the-channel-failure-guard
#[test]
fn debug_of_the_config_does_not_print_the_device_name() {
    let mut c = cfg(Role::Baby);
    c.device_name = "Nursery-canary".to_owned();
    let text = format!("{c:?}");
    assert!(text.contains("device_name"), "{text}");
    assert!(!text.contains("Nursery-canary"), "{text}");
}

// spec: link-supervision/heartbeat-interval-bounds
#[test]
fn a_nan_or_out_of_range_noise_threshold_is_refused() {
    for bad in [f64::NAN, 0.0, 0.001, 1.5, -0.5, f64::INFINITY] {
        let mut c = cfg(Role::Baby);
        c.noise_threshold = bad;
        assert_eq!(
            Link::new(c).err(),
            Some(ConfigError::InvalidTiming),
            "{bad}"
        );
    }
    for ok in [MIN_NOISE_THRESHOLD, 0.12, MAX_NOISE_THRESHOLD] {
        let mut c = cfg(Role::Baby);
        c.noise_threshold = ok;
        assert!(Link::new(c).is_ok(), "{ok}");
    }
}

#[test]
fn the_noise_hold_must_lie_within_one_to_fifteen_seconds() {
    for (hold, valid) in [
        (0u64, false),
        (999, false),
        (1_000, true),
        (5_000, true),
        (15_000, true),
        (15_001, false),
        (u64::MAX, false),
    ] {
        let mut c = cfg(Role::Baby);
        c.noise_hold_ms = hold;
        let got = Link::new(c);
        if valid {
            assert!(got.is_ok(), "{hold}");
        } else {
            assert_eq!(got.err(), Some(ConfigError::InvalidTiming), "{hold}");
        }
    }
}
