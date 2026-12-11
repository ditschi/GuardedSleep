//! The address rules: private LAN ranges and relay names.

use super::common::*;

#[test]
fn lan_accepts_the_private_ranges() {
    EntryGroup {
        prefix: "l:",
        rests: &[
            "10.0.0.1:1",
            "10.255.255.255:65535",
            "172.16.0.1:80",
            "172.31.255.254:80",
            "192.168.0.1:80",
            "[fc00::1]:80",
            "[fdff::1]:80",
        ],
    }
    .assert_accepted();
}

// spec: pairing/link-local-address
#[test]
fn lan_refuses_every_other_range_and_form() {
    EntryGroup {
        prefix: "l:",
        rests: &[
            "169.254.1.1:80",
            "8.8.8.8:80",
            "100.64.0.1:80",
            "100.127.255.255:80",
            "172.15.0.1:80",
            "172.32.0.1:80",
            "127.0.0.1:80",
            "0.0.0.0:80",
            "192.169.0.1:80",
            "[fe80::1]:80",
            "[::1]:80",
            "[2001:db8::1]:80",
            "[fbff::1]:80",
            "[fe00::1]:80",
            "gs.local:80",
            "localhost:80",
            "10.0.0.1",
            "10.0.0.1:0",
            "10.0.0.1:65536",
            "10.0.0.1:08080",
            "010.0.0.1:80",
            "fd00::1:80",
            "[fd00::1]80",
        ],
    }
    .assert_refused();
}

#[test]
fn relay_entries_are_strict_about_the_address() {
    EntryGroup {
        prefix: "r:",
        rests: &[
            "",
            "host:",
            "host:0",
            "host:99999",
            "host?q=1",
            "host/a#b",
            "host/a b",
            "[::1]:80",
            "user@host",
            "ws://host",
        ],
    }
    .assert_refused();
}

#[test]
fn relay_entries_are_strict_about_the_kind() {
    EntryGroup {
        prefix: "",
        rests: &[
            "n:",
            "n:host:443",
            "n:host/path",
            "n:-host.example",
            "n:host..example",
            "n:ho st",
            "n:ho_st.example",
            "n:[::1]",
            "n:relay.example\\u00e9",
            "n:wss://host",
            "x:host",
            "host",
            "wss://host",
        ],
    }
    .assert_refused();
}

#[test]
fn relay_entries_accept_a_port_and_a_conservative_path() {
    assert!(
        parse_m(
            r#"["r:host.example:8443","r:host.example/sig","r:host.example:1/a/b-c_d.e~f%20"]"#
        )
        .is_ok()
    );
}

// spec: pairing/relay-given-as-an-ip-address
#[test]
fn a_relay_given_as_a_bracketed_ipv6_address_is_not_our_code() {
    EntryGroup {
        prefix: "r:",
        rests: &["[2001:db8::1]", "[2001:db8::1]:443"],
    }
    .assert_refused();
}

// spec: pairing/relay-given-as-an-ip-address
#[test]
fn a_relay_given_as_an_ipv4_address_is_not_our_code() {
    EntryGroup {
        prefix: "r:",
        rests: &["203.0.113.7:443", "203.0.113.7"],
    }
    .assert_refused();
}

// spec: pairing/relay-given-as-a-local-name
#[test]
fn a_relay_named_localhost_or_by_a_single_label_is_refused() {
    EntryGroup {
        prefix: "r:",
        rests: &[
            "localhost",
            "localhost:443",
            "LocalHost:443",
            "app.localhost",
            "a.b.localhost:8443/x",
            "nas",
            "nas:443",
        ],
    }
    .assert_refused();
}
