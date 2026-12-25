//! The daily count of active pairings (`signaling-relay`, change `count-active-pairings`), through
//! `Hub::tick_at`, where a test names the day.

use std::net::{IpAddr, Ipv4Addr};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use guardedsleep_relay::{RelayConfig, UtcDay};
use guardedsleep_server::hub::{Hub, Out};
use tokio::sync::mpsc::Receiver;

use crate::common::hello;

/// 10 January 2027.
const DAY: u64 = 20_828;
const CHILD: &str = "GS_COUNT_LOG_CHILD";
const SECRET_ROOM: &str = "countLogRoomSecret0022";
const CLIENT_IP: &str = "192.0.2.77";

fn hub(counting: bool) -> Hub {
    Hub::new(RelayConfig::default(), false, None).counting_pairings(counting)
}

/// Seats a baby and a parent in `room`; the receivers keep their outboxes open.
fn pair(hub: &Hub, room: &str, ips: [IpAddr; 2]) -> [Receiver<Out>; 2] {
    let [baby, parent] = ips;
    [("baby", baby), ("parent", parent)].map(|(role, ip)| {
        let (id, outbox) = hub.connect(ip);
        hub.frame(id, hello(role, room, 3).to_string().as_bytes());
        outbox
    })
}

/// `n` pairings with their own rooms and addresses, so no per-address limit applies.
fn pairings(hub: &Hub, n: u8) -> Vec<[Receiver<Out>; 2]> {
    (0..n)
        .map(|i| {
            let room = format!("countPairingRoom{i:06}");
            let ips = [1, 2].map(|net| IpAddr::V4(Ipv4Addr::new(10, net, 0, i)));
            pair(hub, &room, ips)
        })
        .collect()
}

/// Runs the hub from the day before `DAY` (counting starts there) into `DAY`.
fn open_day(hub: &Hub) {
    hub.tick_at(UtcDay(DAY - 1));
    hub.tick_at(UtcDay(DAY));
}

// spec: signaling-relay/line-at-midnight
#[test]
fn the_line_of_an_ended_day_holds_its_date_and_its_number() {
    let hub = hub(true);
    open_day(&hub);
    let _open = pairings(&hub, 37);
    assert_eq!(hub.tick_at(UtcDay(DAY)), None, "the day has not ended");
    assert_eq!(
        hub.tick_at(UtcDay(DAY + 1)),
        Some("2027-01-10 active_pairings=37".to_owned())
    );
}

// spec: signaling-relay/own-server-without-the-setting
#[test]
fn a_server_without_the_setting_counts_nothing() {
    let hub = hub(false);
    open_day(&hub);
    let _open = pairings(&hub, 3);
    assert_eq!(hub.tick_at(UtcDay(DAY + 1)), None);
    assert_eq!(hub.tick_at(UtcDay(DAY + 2)), None);
}

// spec: signaling-relay/project-server-with-the-switch
#[test]
fn a_server_with_the_switch_writes_one_line_for_the_ended_day() {
    let hub = hub(true);
    open_day(&hub);
    let _open = pairings(&hub, 1);
    let lines: Vec<String> = [DAY, DAY + 1, DAY + 1, DAY + 1]
        .into_iter()
        .filter_map(|day| hub.tick_at(UtcDay(day)))
        .collect();
    assert_eq!(lines, ["2027-01-10 active_pairings=1"]);
}

/// The server side of the log scan below, in its own process so that its `stderr` can be read. The
/// built binary cannot be moved over midnight; here `Hub::tick` prints the line of a day that was
/// opened as yesterday. Does nothing in a normal test run.
#[test]
fn child_that_logs_a_counted_day() {
    let Ok(events) = std::env::var(CHILD) else {
        return;
    };
    let today = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        / 86_400;
    let hub = Hub::new(RelayConfig::default(), events == "on", None).counting_pairings(true);
    hub.tick_at(UtcDay(today - 1));
    let ip: IpAddr = CLIENT_IP.parse().unwrap();
    let _open = pair(&hub, SECRET_ROOM, [ip, ip]);
    hub.tick();
}

/// Runs [`child_that_logs_a_counted_day`] with relay event logging on or off and returns all it
/// wrote.
fn child_logs(events: &str) -> String {
    let out = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "count::child_that_logs_a_counted_day",
            "--nocapture",
        ])
        .env(CHILD, events)
        .output()
        .unwrap();
    let logs = [out.stdout, out.stderr].map(|b| String::from_utf8(b).unwrap());
    let logs = logs.concat();
    assert!(out.status.success(), "{logs}");
    logs
}

// spec: signaling-relay/no-identifier-in-the-logs-failure
#[test]
fn a_counted_pairing_leaves_no_room_id_and_no_address_in_the_logs() {
    // The count line has its own switch, so it must not depend on event logging.
    for events in ["on", "off"] {
        let logs = child_logs(events);
        if events == "on" {
            assert!(logs.contains("relay: "), "events were logged: {logs}");
        }
        let count_lines = logs.matches("active_pairings=1 incomplete").count();
        assert_eq!(count_lines, 1, "events {events}: {logs}");
        for needle in [SECRET_ROOM, CLIENT_IP] {
            assert_eq!(logs.matches(needle).count(), 0, "{needle} in {logs}");
        }
    }
}
