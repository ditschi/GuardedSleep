# Proposal

## Why

The owner cannot tell how many people use GuardedSleep. The app sends no usage data and the project server logs nothing about use, so before the closed test there is no number that shows whether the product is used at all. The project server already sees which baby and parent devices meet; one daily total answers the question without the devices sending anything new.

## What Changes

- The signaling relay can count **active pairings** per UTC day: a pairing counts at most once a day, when its baby and parent device are in the room together.
- At 00:00 UTC the server writes one log line with the date and the number, for example `2027-01-10 active_pairings=37`, and deletes the room ids it held in memory for counting. A day that was not counted in full carries the marker `incomplete`.
- Counting is **off** unless the operator sets `GS_COUNT_PAIRINGS=1`. The public deployment gets the variable, still off by default; the owner switches it on for the project server when the closed test starts.
- Privacy policy, website privacy page, threat model and AGENTS.md §7.5 say what is counted, before the counting is switched on.
- Backlog: an opt-in, identifier-free app report stays an `IDEA`; linking pairings to households is `REJECTED`.

Tier: T0 (alpha). Existing numbers (Play Console, GitHub download counts) are used as they are and need no work.

**Not in this change:** a report from the app or web client, publishing the number, a database or dashboard, counting households, session length, alerts or errors, and any change to what the devices send.

**Personas:** no visible change for Festtags-Eltern (A), Alltags-Eltern (B) or Hardware-Recycler (C). Users who run their own server are not counted, neither by the project nor on their own server unless they switch it on.

**Review relevance:** touches the security model (room ids stay in server memory until the day changes) and a public privacy promise, so Security/Privacy and Critical Reviewer apply. Architecture and the core safety logic do not change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `signaling-relay`: new requirements for the daily count of active pairings, for what may leave memory, and for the off-by-default switch. "Metadata only, no IP logging" stays as it is.

## Impact

- Code: `crates/guardedsleep-relay` (counter), `crates/guardedsleep-server` (switch, UTC day, log line). No change to the protocol, the bindings, Android or the web client; no new dependency.
- Deployment: `docker/public-server` (variable, README). The live deployment in the owner's homelab repository is switched on by the owner.
- Texts: `docs/legal/privacy-policy.md`, `apps/site` privacy page (en, de, es, fr), the owner's published German policy, `docs/concept/threat-model.md`, `AGENTS.md` §7.5, `openspec/config.yaml`.
