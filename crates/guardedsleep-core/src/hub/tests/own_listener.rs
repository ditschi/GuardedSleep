//! `baby-joins-own-listener`: a link that was not running when the platform reported the listener
//! joins it once it starts, and only at the address the listener has by then.

use super::super::test_support::*;
use super::super::*;

const OWN: &str = "ws://192.168.1.20:8787";
const MOVED: &str = "ws://192.168.1.77:8787";

fn listener_at(ip: &str) -> LinkInput {
    LinkInput::LanListener {
        host: ip.into(),
        port: 8787,
        join: true,
    }
}

/// The platform tells every link of the hub.
fn tell(hub: &mut BabyHub, now: u64, links: u8, input: &LinkInput) -> Vec<HubAction> {
    (0..links)
        .flat_map(|i| {
            let link = id(i);
            let input = input.clone();
            hub.handle(now, HubInput::Link { link, input })
        })
        .collect()
}

/// The LAN addresses that `link` opened in `actions`.
fn lan_opens(actions: &[HubAction], link: LinkId) -> Vec<&str> {
    of_link(actions, link)
        .into_iter()
        .filter_map(|a| match a {
            LinkAction::OpenMailbox { url, .. } if url.starts_with("ws://") => Some(url.as_str()),
            _ => None,
        })
        .collect()
}

/// Link 1 of a hub of two joined the listener and was released; `parked` is told to both links
/// then, and a parent asks for the released one again. The addresses link 1 opens.
fn reopened_after(parked: &LinkInput) -> Vec<String> {
    let mut hub = started_hub(2);
    tell(&mut hub, 1, 2, &listener_at("192.168.1.20"));
    trust(&mut hub, id(0));
    tick(&mut hub, 1_000);
    tick(&mut hub, 1_000 + JOIN_WINDOW_MS);
    let at = 2_000 + JOIN_WINDOW_MS;
    let told = tell(&mut hub, at, 2, parked);
    assert_eq!(of_link(&told, id(1)), Vec::<&LinkAction>::new());
    member_mut(&mut hub, id(0)).ask_rejoin_for_test();
    let actions = tick(&mut hub, at + 1_000);
    assert!(
        !of_link(&actions, id(1)).is_empty(),
        "the released link starts again"
    );
    lan_opens(&actions, id(1))
        .into_iter()
        .map(str::to_owned)
        .collect()
}

// spec: offline-lan/both-units-meet-on-the-baby-s-listener
#[test]
fn a_link_of_the_second_wave_joins_the_listener_when_it_starts() {
    let links = (0..10).map(link_config).collect();
    let mut hub = BabyHub::new(HubConfig { links }).expect("ten links");
    hub.handle(0, HubInput::Start { entropy: 1 });
    let told = tell(&mut hub, 1, 10, &listener_at("192.168.1.20"));
    assert_eq!(lan_opens(&told, id(5)), Vec::<&str>::new(), "not yet");
    let second = tick(&mut hub, 20_000);
    for i in 5..10 {
        assert_eq!(lan_opens(&second, id(i)), [OWN], "link {i}");
    }
}

// spec: offline-lan/both-units-meet-on-the-baby-s-listener
#[test]
fn a_released_link_that_is_opened_again_joins_the_listener_again() {
    assert_eq!(reopened_after(&LinkInput::Tick), [OWN]);
}

// spec: offline-lan/own-listener-moves-to-a-new-address
#[test]
fn a_parked_link_opens_only_the_address_the_listener_moved_to() {
    assert_eq!(reopened_after(&listener_at("192.168.1.77")), [MOVED]);
}

// spec: offline-lan/own-listener-stops
#[test]
fn a_listener_that_stopped_while_a_link_was_parked_is_not_opened() {
    let opens = reopened_after(&LinkInput::LanListenerStopped);
    assert_eq!(opens, Vec::<String>::new());
}
