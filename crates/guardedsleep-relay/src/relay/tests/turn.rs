//! When the relay asks the platform for TURN credentials (`signaling-relay` "ICE servers from the
//! relay", "TURN credential caps"): the gate, the ordering before the room-completing update, the
//! half-lifetime renewal, one credential per member and the per-address cap.

use super::common::*;

const TTL: Millis = 600_000;
const ROOM_A: &str = "AAAAAAAAAAAAAAAAAAAAAA";
const ROOM_B: &str = "BBBBBBBBBBBBBBBBBBBBBB";

/// Limits off and pings out of the way: the tests jump over whole credential lifetimes without
/// answering pings.
fn turn_config(max_live: usize, ttl: Option<Millis>) -> RelayConfig {
    RelayConfig {
        max_connections_per_client: 0,
        ping_interval_ms: Millis::MAX / 2,
        turn_credential_ttl_ms: ttl,
        turn_max_live_per_addr: max_live,
        ..unlimited()
    }
}

/// A member's connection id and the address group it connects from.
#[derive(Clone, Copy)]
struct At {
    id: ConnId,
    net: ClientKey,
}

const fn at(id: ConnId, net: ClientKey) -> At {
    At { id, net }
}

/// Member `n` on an address group of its own.
const M1: At = at(ConnId(1), ClientKey(1));
const M2: At = at(ConnId(2), ClientKey(2));
const M3: At = at(ConnId(3), ClientKey(3));

/// Members that share the address group 7, which the per-address cap counts together.
const S1: At = at(ConnId(1), ClientKey(7));
const S2: At = at(ConnId(2), ClientKey(7));
const S3: At = at(ConnId(3), ClientKey(7));
const S4: At = at(ConnId(4), ClientKey(7));

/// Members of another address group, which the cap of group 7 does not touch.
const O5: At = at(ConnId(5), ClientKey(8));
const O6: At = at(ConnId(6), ClientKey(8));

/// Effects in the order the relay produced them, as `<conn>:<what>`.
struct T {
    relay: Relay<DeterministicEntropy>,
    trace: Vec<String>,
    welcomes: Vec<Value>,
    now: Millis,
}

impl T {
    fn from_config(cfg: RelayConfig) -> Self {
        Self {
            relay: Relay::new(cfg, DeterministicEntropy::new(3)),
            trace: Vec::new(),
            welcomes: Vec::new(),
            now: 0,
        }
    }

    fn with(max_live: usize, ttl: Option<Millis>) -> Self {
        Self::from_config(turn_config(max_live, ttl))
    }

    fn new(max_live: usize) -> Self {
        Self::with(max_live, Some(TTL))
    }

    fn apply(&mut self, fx: Vec<RelayEffect>) {
        for e in fx {
            match e {
                RelayEffect::Send { conn, text } => {
                    let v: Value = serde_json::from_str(&text).unwrap();
                    if v["type"] == "welcome" {
                        self.welcomes.push(v.clone());
                    }
                    self.trace
                        .push(format!("{}:{}", conn.0, v["type"].as_str().unwrap()));
                }
                RelayEffect::IssueIceServers { conn } => self.trace.push(format!("{}:ICE", conn.0)),
                RelayEffect::Close { .. } | RelayEffect::Ping { .. } | RelayEffect::Log { .. } => {}
            }
        }
    }

    /// Connects a member from its address group and joins it.
    fn join_with_version(&mut self, member: At, role: Role, room: &str, version: u32) {
        let fx = self.relay.on_connect_in_net(
            member.id,
            ClientKey(u128::from(member.id.0)),
            member.net,
            self.now,
        );
        self.apply(fx);
        let hello =
            json!({"type":"hello","role":role.as_str(),"roomId":room,"protocolVersion":version});
        let frame = hello.to_string();
        let fx = self.relay.on_frame(member.id, frame.as_bytes(), self.now);
        self.apply(fx);
    }

    fn join(&mut self, member: At, role: Role, room: &str) {
        self.join_with_version(member, role, room, 3);
    }

    /// A baby and a parent join `room`, which completes it.
    fn room_of_two(&mut self, room: &str, baby: At, parent: At) {
        self.join(baby, Role::Baby, room);
        self.join(parent, Role::Parent, room);
    }

    fn leave(&mut self, id: ConnId) {
        let fx = self.relay.on_close(id);
        self.apply(fx);
    }

    fn tick_to(&mut self, now: Millis) {
        self.now = now;
        let fx = self.relay.on_tick(now);
        self.apply(fx);
    }

    fn issued_to(&self, id: ConnId) -> usize {
        let want = format!("{}:ICE", id.0);
        self.trace.iter().filter(|t| **t == want).count()
    }

    fn clear(&mut self) {
        self.trace.clear();
    }
}

#[test]
fn never_into_a_room_with_one_role() {
    let mut t = T::new(8);
    t.join(M1, Role::Baby, ROOM_A);
    t.tick_to(TTL * 3);
    assert_eq!(t.trace, ["1:welcome", "1:members", "1:peer"]);

    let mut t = T::new(8);
    t.join(M1, Role::Parent, ROOM_A);
    t.tick_to(TTL * 3);
    assert!(!t.trace.iter().any(|x| x.ends_with(":ICE")));
}

#[test]
fn a_complete_room_issues_to_each_member_before_the_completing_update() {
    let mut t = T::new(8);
    t.join(M1, Role::Baby, ROOM_A);
    t.clear();
    t.join(M2, Role::Parent, ROOM_A);
    assert_eq!(
        t.trace,
        [
            "2:welcome",
            "1:ICE",
            "2:ICE",
            "1:members",
            "2:members",
            "1:peer",
            "2:peer"
        ]
    );
}

#[test]
fn the_order_holds_when_the_baby_joins_last() {
    let mut t = T::new(8);
    t.join(M1, Role::Parent, ROOM_A);
    t.clear();
    t.join(M2, Role::Baby, ROOM_A);
    let ice = t.trace.iter().position(|x| x == "1:ICE").unwrap();
    let members = t
        .trace
        .iter()
        .position(|x| x.ends_with(":members"))
        .unwrap();
    assert!(ice < members);
    assert_eq!(t.issued_to(ConnId(2)), 1);
}

#[test]
fn legacy_rooms_and_unconfigured_relays_issue_nothing() {
    let mut t = T::new(8);
    t.join_with_version(M1, Role::Baby, "legacy-room", 2);
    t.join_with_version(M2, Role::Parent, "legacy-room", 2);
    t.tick_to(TTL * 2);
    assert!(!t.trace.iter().any(|x| x.ends_with(":ICE")));

    let mut t = T::with(8, None);
    t.room_of_two(ROOM_A, M1, M2);
    t.tick_to(TTL * 2);
    assert!(!t.trace.iter().any(|x| x.ends_with(":ICE")));
}

#[test]
fn both_members_get_a_fresh_credential_at_half_the_lifetime() {
    let mut t = T::new(8);
    t.room_of_two(ROOM_A, M1, M2);
    t.clear();
    t.tick_to(TTL / 2 - 1);
    assert!(t.trace.is_empty());
    t.tick_to(TTL / 2);
    assert_eq!(t.trace, ["1:ICE", "2:ICE"]);
    t.clear();
    t.tick_to(TTL / 2 + 1_000);
    assert!(t.trace.is_empty(), "one renewal per half lifetime");
    t.tick_to(TTL);
    assert_eq!(t.trace, ["1:ICE", "2:ICE"]);
}

#[test]
fn no_renewal_after_a_role_leaves_and_a_new_completion_issues_to_both() {
    let mut t = T::new(8);
    t.room_of_two(ROOM_A, M1, M2);
    t.leave(ConnId(2));
    t.clear();
    t.tick_to(TTL / 2);
    t.tick_to(TTL * 2);
    assert!(
        !t.trace.iter().any(|x| x.ends_with(":ICE")),
        "the baby waits alone"
    );
    t.join(M3, Role::Parent, ROOM_A);
    let ice: Vec<&String> = t.trace.iter().filter(|x| x.ends_with(":ICE")).collect();
    assert_eq!(ice, ["1:ICE", "3:ICE"]);
}

#[test]
fn a_renewal_supersedes_the_previous_credential_in_the_count() {
    // Cap 2 = this room's two members. If renewals added to the count they would be refused.
    let mut t = T::new(2);
    t.room_of_two(ROOM_A, S1, S2);
    for k in 1..=4 {
        t.tick_to(k * (TTL / 2));
    }
    assert_eq!(t.issued_to(ConnId(1)), 5);
    assert_eq!(t.issued_to(ConnId(2)), 5);
}

#[test]
fn the_per_address_cap_refuses_further_credentials_but_the_room_still_works() {
    let mut t = T::new(2);
    t.room_of_two(ROOM_A, S1, S2);
    t.clear();
    t.room_of_two(ROOM_B, S3, S4);
    assert!(!t.trace.iter().any(|x| x.ends_with(":ICE")));
    assert!(t.trace.contains(&"3:members".to_owned()));
    // Another address is not affected.
    t.room_of_two("CCCCCCCCCCCCCCCCCCCCCC", O5, O6);
    assert_eq!(t.issued_to(ConnId(5)), 1);
    assert_eq!(t.issued_to(ConnId(6)), 1);
}

#[test]
fn a_departed_members_credential_counts_until_it_expires_then_the_capped_room_is_retried() {
    let mut t = T::new(2);
    t.room_of_two(ROOM_A, S1, S2);
    t.room_of_two(ROOM_B, S3, S4);
    assert_eq!(t.issued_to(ConnId(3)), 0);
    t.leave(ConnId(1));
    t.leave(ConnId(2));
    t.clear();
    // The first retry (half lifetime) still finds the departed credentials live.
    t.tick_to(TTL / 2);
    assert_eq!(t.issued_to(ConnId(3)), 0);
    // They expire at the full lifetime; the next retry gets through.
    t.tick_to(TTL);
    assert_eq!(t.issued_to(ConnId(3)), 1);
    assert_eq!(t.issued_to(ConnId(4)), 1);
}

#[test]
fn a_cap_of_zero_issues_nothing() {
    let mut t = T::new(0);
    t.room_of_two(ROOM_A, M1, M2);
    assert!(!t.trace.iter().any(|x| x.ends_with(":ICE")));
}

#[test]
fn a_second_parent_joining_a_complete_room_gets_its_own_credential_only() {
    let mut t = T::from_config(RelayConfig {
        max_parents_per_room: 2,
        ..turn_config(8, Some(TTL))
    });
    t.room_of_two(ROOM_A, M1, M2);
    t.clear();
    t.join(M3, Role::Parent, ROOM_A);
    let ice: Vec<&String> = t.trace.iter().filter(|x| x.ends_with(":ICE")).collect();
    assert_eq!(ice, ["3:ICE"]);
}

/// The welcome of a baby joining a relay with this TURN setting, which advertises one STUN URL.
fn stun_welcome(ttl: Option<Millis>) -> Value {
    let mut t = T::from_config(RelayConfig {
        stun_urls: vec!["stun:gs.example:3478".to_owned()],
        ..turn_config(8, ttl)
    });
    t.join(M1, Role::Baby, ROOM_A);
    t.welcomes.first().unwrap().clone()
}

fn assert_stun_only(w: &Value) {
    assert_eq!(w["iceServers"], json!(["stun:gs.example:3478"]));
    assert!(w.get("credential").is_none() && w.get("username").is_none());
}

#[test]
fn welcome_carries_the_configured_stun_urls_and_nothing_secret() {
    assert_stun_only(&stun_welcome(None));

    let mut plain = T::new(8);
    plain.join(M1, Role::Baby, ROOM_A);
    assert!(plain.welcomes.first().unwrap().get("iceServers").is_none());
}

#[test]
fn welcome_with_turn_on_carries_the_stun_urls_and_no_credential() {
    assert_stun_only(&stun_welcome(Some(TTL)));
}

// `baby-hub-five-parents` design section 7: one baby device is a member of up to 5 rooms, and the
// whole household may sit behind one address. The cap must hold 2 trusted rooms, 3 answering rooms
// and the overlap of renewals (14 in the worst case).

/// Room number 0 to 25 of the household tests.
#[derive(Clone, Copy)]
struct RoomNo(u8);

impl RoomNo {
    /// A valid room id.
    fn id(self) -> String {
        format!("{}{}", "A".repeat(21), char::from(b'A' + self.0))
    }

    /// The baby of the room is connection `2n + 1`, its parent `2n + 2`.
    fn members(self) -> (ConnId, ConnId) {
        let base = u64::from(self.0) * 2;
        (ConnId(base + 1), ConnId(base + 2))
    }
}

/// Everything behind the one shared address group.
fn behind_one_address(id: ConnId) -> At {
    at(id, ClientKey(7))
}

fn pair_in(t: &mut T, room: RoomNo) {
    let (baby, parent) = room.members();
    t.room_of_two(
        &room.id(),
        behind_one_address(baby),
        behind_one_address(parent),
    );
}

fn default_cap() -> usize {
    RelayConfig::default().turn_max_live_per_addr
}

#[test]
fn the_default_cap_is_sixteen() {
    assert_eq!(default_cap(), 16);
}

#[test]
fn five_rooms_of_one_baby_device_all_get_a_credential_and_the_trusted_links_renew() {
    let mut t = T::new(default_cap());
    // Rooms 0 and 1 are the trusted links, rooms 2 to 4 are answering a new parent.
    for n in 0..5 {
        pair_in(&mut t, RoomNo(n));
    }
    for id in 1..=10 {
        assert_eq!(
            t.issued_to(ConnId(id)),
            1,
            "connection {id} has no credential"
        );
    }

    t.tick_to(TTL / 2);

    for id in 1..=4 {
        assert_eq!(
            t.issued_to(ConnId(id)),
            2,
            "trusted connection {id} did not renew"
        );
    }
}

#[test]
fn renewals_never_count_against_the_cap_of_two_households_behind_one_address() {
    let mut t = T::new(default_cap());
    // Two households, each with 2 trusted rooms and 1 answering room: 12 credentials live.
    for n in 0..6 {
        pair_in(&mut t, RoomNo(n));
    }
    t.tick_to(TTL / 2);
    for id in 1..=12 {
        assert_eq!(t.issued_to(ConnId(id)), 2, "connection {id} did not renew");
    }

    // The renewal of all twelve kept the count at twelve: the cap of sixteen has room for two more
    // rooms and refuses the one after that.
    pair_in(&mut t, RoomNo(6));
    pair_in(&mut t, RoomNo(7));
    pair_in(&mut t, RoomNo(8));
    assert_eq!(t.issued_to(ConnId(16)), 1);
    assert_eq!(t.issued_to(ConnId(17)), 0);
}
