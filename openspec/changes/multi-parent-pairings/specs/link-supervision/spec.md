# Spec Delta

## MODIFIED Requirements

### Requirement: Never give up while monitoring

The `Link` SHALL keep retrying while monitoring is on, except where the baby hub releases a link while another parent link is trusted. From escalation level 2 it SHALL surface a troubleshooter while retrying, with the cause hint `server_unreachable` (no mailbox opens), `peer_absent` (at least one mailbox open, no current `here` or room membership of the peer), or `media_blocked` (offer and answer done, no verification after 3 attempts). "Try now" SHALL send `network_available` to the `Link`, which resets the backoff.

#### Scenario: Peer never arrives

- **WHEN** the parent starts alone with an open mailbox and no `here` arrives
- **THEN** level 2 with cause `peer_absent` comes 60 s after start and level 3 at 180 s, `here` keeps going at 5 s, 15 s and 60 s and then every 5 minutes for at least 10 minutes, and the link never reaches `failed_needs_user`

#### Scenario: Project server unreachable

- **WHEN** the project server is the only mailbox and it cannot be reached
- **THEN** the cause is `server_unreachable` from level 2 and the mailbox is reopened on the normal backoff, at most 15 s apart

#### Scenario: Media blocked

- **WHEN** offer and answer complete but media is blocked
- **THEN** after 3 unverified attempts and from level 2 the cause is `media_blocked`

### Requirement: Deliberate stop is not an outage

`stop` SHALL send a stop notice over the DataChannel and over every open mailbox before closing. On an authenticated stop notice for the current session the peer link SHALL close the verified attempt and go to `peer_stopped`: the parent raises one non-repeating alert, the baby shows a calm grey state, and no escalation runs. The link SHALL then reopen its mailboxes, create no attempt toward the stopped peer, and wait until the peer announces a new session that confirms.

#### Scenario: Baby is stopped on purpose

- **WHEN** the baby user stops monitoring and later starts it again
- **THEN** the parent shows exactly one "baby unit stopped monitoring" alert, stays at level 0 for 300 s without `link_lost`, makes no attempt toward the stopped baby for 30 s, and is `connected` within 20 s of the restart without `link_lost` or `link_restored`

#### Scenario: Parent is stopped on purpose

- **WHEN** the parent user stops monitoring
- **THEN** the baby is `peer_stopped` at level 0

#### Scenario: Stop notice lost (failure)

- **WHEN** the baby is stopped while its network is already gone, so the notice never reaches the parent
- **THEN** the parent treats it as an outage: `reconnecting`, level 2 at the latest at `last_alive` + 62 s and `link_lost`

#### Scenario: One of two parents stops

- **WHEN** parent B stops monitoring while parent A's link is trusted
- **THEN** the baby unit releases B's link at once and A stays connected

### Requirement: Process death

The parent foreground service SHALL be sticky and resume monitoring from the persisted, encrypted pairing. When the OS kills the baby process, the baby SHALL post a "tap to resume monitoring" notification where possible, and the parent SHALL escalate as usual meanwhile. The parent setup screen SHALL state that alerts arrive only on this parent device, the single point of failure for alerting.

#### Scenario: OS kills the baby process

- **WHEN** the baby process is force-stopped
- **THEN** the parent raises `link_lost` at most 75 s later and level 3 at 180 s, held until the baby app runs again

#### Scenario: Baby cannot restart monitoring (failure)

- **WHEN** the baby service starts without a readable pairing or its foreground service is refused
- **THEN** it posts exactly one `babyResume` notification and ends, while the parent role never posts it

#### Scenario: Parent service is sticky

- **WHEN** the parent service runs with a valid pairing, and later after `stop`
- **THEN** it returns `START_STICKY` and monitoring runs again, and after `stop` it returns `START_NOT_STICKY`

#### Scenario: Onboarding names the single point of failure

- **WHEN** the user sets up a parent device on Android or the web
- **THEN** the setup screen shows one catalogue sentence that alerts arrive only on this parent device, found by test id

#### Scenario: Resume with two parents

- **WHEN** the baby resumes after process death and parent A reconnects within 20 s while parent B is still in backoff
- **THEN** B's link stays open for the 5-minute grace period and B reconnects without a rejoin

## ADDED Requirements

### Requirement: Baby hub

While monitoring, the baby unit SHALL run one core `Link` per parent pairing, with at most 2 parent links open at a time, under one sans-IO core baby hub that owns every rule between them. Platforms SHALL feed and execute the hub's link-tagged inputs and actions and SHALL NOT start, stop or prioritise links on their own. A parent link counts as trusted only while its attempt is pin-proven and alive.

#### Scenario: Two parent pairings

- **WHEN** a baby unit with two parent pairings starts monitoring
- **THEN** the hub creates two links, each with its own room and mailboxes

### Requirement: Released link

The hub SHALL release a link by closing its attempt and mailboxes without a stop notice, so the parent treats it as an outage and escalates on its own phone. A link released after it was trusted in this session SHALL open its mailboxes for 60 seconds every 10 minutes, so its parent can reconnect without help; a link never trusted in this session SHALL stay closed until a rejoin or until no parent link is trusted. A parent that connects in an opening SHALL be accepted as on rejoin.

#### Scenario: Release sends no stop notice

- **WHEN** the hub releases parent B's link
- **THEN** no stop notice is sent, and B's link escalates as a lost link

#### Scenario: Parent returns by itself

- **WHEN** parent B was trusted, its link was released, and its network returns 8 minutes later
- **THEN** B reconnects at the next 60-second opening, within 10 minutes

#### Scenario: Never-trusted link stays closed

- **WHEN** a link was released at the end of the join window without ever being trusted
- **THEN** it opens no probe and opens its mailboxes only on a rejoin or at the next start of monitoring

### Requirement: Join window

The join window SHALL open when the baby unit starts monitoring and close at the later of 2 minutes after the start and 2 minutes after the first parent link became trusted. When it closes, every link that has not been trusted in this session SHALL be released. While no parent link is trusted, no link SHALL be released, every released link SHALL reopen (also one never trusted), and the next trusted link SHALL start a new join window.

#### Scenario: Second parent stays away

- **WHEN** parent A is trusted 30 s after the start and parent B never connects
- **THEN** B's link is released 2 min 30 s after the start

#### Scenario: Nobody connects

- **WHEN** no parent is trusted within 2 minutes
- **THEN** both links keep waiting until a parent is trusted

#### Scenario: Late second parent

- **WHEN** parent B starts monitoring 3 hours after the window closed and B was never trusted in this session
- **THEN** B connects only after a rejoin

### Requirement: Parent grace period

When a trusted parent link goes down while another parent link is trusted, the hub SHALL let it recover for 5 minutes and then release it. When the last trusted parent link goes down, the hub SHALL cancel running grace timers and release no link; a link still down when another becomes trusted starts a new grace period.

#### Scenario: One parent's phone leaves

- **WHEN** both parents are connected and parent B's phone loses the network for 6 minutes
- **THEN** B's link is released after 5 minutes, parent A stays connected, and B's own link escalates the outage on B's phone

#### Scenario: Back within the grace period

- **WHEN** parent B's phone returns after 3 minutes
- **THEN** B's link verifies a new attempt and both parents are connected again

#### Scenario: Both drop within A's grace

- **WHEN** parent A drops, then parent B drops 2 minutes later while A is still down
- **THEN** neither link is released at A's 5-minute mark, both places are free, and whichever parent connects first is served

#### Scenario: Last parent drops

- **WHEN** parent A is the only connected parent and loses the network
- **THEN** the baby unit keeps retrying A's link, and B's link reopens

### Requirement: Rejoin limits

The hub SHALL open every released link's mailboxes for 2 minutes on `reopen_join`, accepted from the unlocked baby unit's UI or as a message from a trusted parent link, and only while no rejoin window is open. With no released link it SHALL do nothing.

#### Scenario: Remote rejoin

- **WHEN** parent A asks the baby unit to let the other parent rejoin
- **THEN** B's link opens its mailboxes for 2 minutes and B can connect without touching the baby unit

#### Scenario: Request during an open window

- **WHEN** a second `reopen_join` arrives while a rejoin window is open
- **THEN** the open window stays as it is and the request is ignored

### Requirement: Shared noise gate and event ids

The hub SHALL run one noise gate and one alert log for all parent links. Every noise event SHALL get an id made of a random nonce chosen at each start of the hub and a counter, carried in each `noise_alert`, so ids never repeat across restarts. A rejoining parent SHALL receive the missed events since its link was released in its missed-events list, and they SHALL NOT ring.

#### Scenario: Same event on both parents

- **WHEN** the room gets loud while both parents are connected
- **THEN** both receive a noise alert with the same event id

#### Scenario: Missed events after rejoin

- **WHEN** parent B rejoins after its link was released and a noise event happened meanwhile
- **THEN** B receives that event in its missed-events list and it does not ring

### Requirement: Link after a deliberate stop

After a deliberate stop the link SHALL reopen its mailboxes and wait until the peer announces a new session that confirms; on the baby unit, the hub SHALL instead release the link at once when another parent link is trusted.

#### Scenario: Baby waits for a new session

- **WHEN** the peer stopped on purpose and no other parent link is trusted
- **THEN** the link reopens its mailboxes and waits until the peer announces a new session that confirms

### Requirement: Grace period after the baby resumes

When the baby resumes, links that were trusted or in grace when it was interrupted SHALL start in the grace period instead of a new join window; links released after being trusted in the session SHALL start released with their probe due.

#### Scenario: Trusted parent starts in the grace period

- **WHEN** the baby resumes and a parent was trusted in the interrupted session
- **THEN** that parent's link starts in the grace period instead of a new join window

#### Scenario: Released parent returns after baby restart

- **WHEN** parent B was trusted, then released, and the baby process dies and resumes
- **THEN** B's link starts released with its probe due and B can reconnect, while a link never trusted in the session stays closed
