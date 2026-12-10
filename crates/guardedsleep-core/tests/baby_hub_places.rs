//! `baby-hub-five-parents`, slice "five links, two places": the hub holds up to five saved parent
//! pairings. The place rules between them run end to end in `guardedsleep-sim`
//! (`five-parents-*` scenarios).

mod common;

use common::{PSK_A, cfg};
use guardedsleep_core::hub::{BabyHub, HubAction, HubConfig, HubInput};
use guardedsleep_core::link::LinkAction;
use guardedsleep_core::protocol::Role;

fn pairings(n: u8) -> HubConfig {
    let links = (0..n)
        .map(|i| {
            let mut psk = PSK_A;
            psk[0] = 0x40 + i;
            let mut c = cfg(Role::Baby, &psk);
            c.seed = vec![8 + i; 32];
            c
        })
        .collect();
    HubConfig { links }
}

// spec: link-supervision/two-saved-parents
#[test]
fn a_hub_with_five_saved_parents_gets_a_link_each_with_its_own_room() {
    for n in 2..=5u8 {
        let mut hub = BabyHub::new(pairings(n))
            .unwrap_or_else(|e| panic!("{n} saved parents are a valid hub (cap 5): {e:?}"));
        let actions = hub.handle(0, HubInput::Start { entropy: 1 });
        assert_eq!(
            hub.link_count(),
            usize::from(n),
            "one link per saved parent"
        );
        let opened = actions
            .iter()
            .filter(|a| {
                matches!(
                    a,
                    HubAction::Link {
                        action: LinkAction::OpenMailbox { .. },
                        ..
                    }
                )
            })
            .count();
        assert!(opened >= usize::from(n), "every link opens its mailbox");
    }
}
