//! A verified link survives hostile signaling.

use crate::common::{BABY, PARENT, PSK_A, World};
use crate::frames::*;
use guardedsleep_core::link::{LinkInput, LinkState};
use proptest::prelude::*;
use serde_json::json;

/// The frames of a hostile relay or stranger that carry a relayed `signal`.
fn hostile_signal() -> impl Strategy<Value = String> {
    let id = prop::sample::select(vec!["c1", "c2", "c3", "x", ""]);
    let aid = prop::sample::select(AIDS.to_vec());
    let sdp_type = prop::sample::select(vec!["offer", "answer"]);
    prop_oneof![
        (id.clone(), aid.clone(), sdp_type).prop_map(|(from, aid, t)| {
            let payload =
                json!({"type":"sdp","aid":aid,"re":aid,"sdp":{"type":t,"sdp":sdp(FP_AABB)}});
            signal_frame(from, payload)
        }),
        (id.clone(), aid.clone()).prop_map(|(from, aid)| signal_frame(from, ice_payload(aid))),
        (id.clone(), aid.clone())
            .prop_map(|(from, aid)| signal_frame(from, request_offer_payload(aid))),
        id.clone()
            .prop_map(|from| signal_frame(from, stop_notice_payload())),
        (id, aid, "[0-9a-f]{64}").prop_map(|(from, aid, mac)| {
            signal_frame(from, json!({"type":"stop_notice","aid":aid,"mac":mac}))
        }),
    ]
}

/// Room membership and server errors a hostile relay can send.
fn hostile_server_frame() -> impl Strategy<Value = String> {
    let code = error_choice(vec![
        "UNSUPPORTED_PROTOCOL",
        "BABY_TAKEN",
        "PARENT_CAP",
        "ROOM_FULL",
        "NOT_JOINED",
        "RATE_LIMITED",
        "BAD_JSON",
    ]);
    prop_oneof![
        1 => code,
        1 => Just(json!({"type":"welcome","clientId":"c9","roomId":room()}).to_string()),
        1 => Just(json!({"type":"peer","peerId":"c2"}).to_string()),
        1 => Just(json!({"type":"peer","peerId":null}).to_string()),
        4 => members_choice(&[
            &[],
            &[("c1", "baby")],
            &[("c2", "parent")],
            &[("c1", "baby"), ("c2", "parent"), ("c3", "parent")],
        ]),
    ]
}

/// The two groups hold 8 and 5 alternatives, and the free text 1 of 14: all stay equally likely.
fn hostile_signaling_text() -> impl Strategy<Value = String> {
    prop_oneof![8 => hostile_server_frame(), 5 => hostile_signal(), 1 => ".{0,60}"]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 120, .. ProptestConfig::default() })]

    /// After a real verification, nothing a (compromised) relay or stranger can say over
    /// signaling closes the live attempt or moves either side off `connected`.
    #[test]
    fn verified_links_ignore_any_signaling_text(
        to_parent in prop::collection::vec(hostile_signaling_text(), 0..40),
        to_baby in prop::collection::vec(hostile_signaling_text(), 0..40),
    ) {
        let mut w = World::pair(&PSK_A, &PSK_A);
        w.connect_pair();
        let handles = [
            w.nodes[BABY].link.live_attempt().unwrap(),
            w.nodes[PARENT].link.live_attempt().unwrap(),
        ];
        for i in 0..to_parent.len().max(to_baby.len()) {
            for (node, texts) in [(PARENT, &to_parent), (BABY, &to_baby)] {
                if let Some(text) = texts.get(i) {
                    w.input(node, LinkInput::MailboxFrame { id: 0, bytes: text.clone() });
                }
            }
            w.advance(100);
            for (k, node) in [BABY, PARENT].into_iter().enumerate() {
                prop_assert_eq!(w.state(node), LinkState::Connected, "node {} at step {}", node, i);
                prop_assert_eq!(w.nodes[node].link.live_attempt(), Some(handles[k]));
            }
        }
    }
}
