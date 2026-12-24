# pairing Specification

## Purpose

Establish trust between exactly one baby unit and one parent unit through a physical QR scan, bind every WebRTC session to that trust, and keep the pairing secret off disk in cleartext and out of logs. Migrated from ADR-003 §3–§4, ADR-004 (with the 2026-10-19 and 2026-10-20 amendments), ADR-017 §1 and ADR-018 §2.

## Requirements

### Requirement: One baby unit and one parent unit

A pairing SHALL connect exactly one baby unit and one parent unit; a baby unit with several parent devices holds one pairing per parent. The invite SHALL close once the baby unit has pinned the first parent, and our relay SHALL refuse a second parent in the room with `PARENT_CAP`. A second parent device SHALL join a baby unit only through its own pairing, with its own invite and PSK.

#### Scenario: Second parent in the room

- **WHEN** a second parent unit joins a room that already has a parent
- **THEN** the relay refuses it with `PARENT_CAP` and the existing pairing is unaffected

#### Scenario: Several parents on one baby unit

- **WHEN** an Android baby unit has stored several parent pairings
- **THEN** it stores at most 10 and serves at most 2 connected parents at once, each through its own pairing, while a web baby unit stays single

#### Scenario: Second parent device

- **WHEN** a baby unit that holds a parent pairing is paired with a second parent device
- **THEN** it shows a new invite with a fresh PSK, and the first pairing keeps its PSK, room and pin

### Requirement: Parent pin

At the first verification the parent unit SHALL send a random 32-byte parent secret and its device name only over the verified DTLS DataChannel, and the baby unit SHALL pin that secret. The device name SHALL be the setting "Name of this device", never the phone model, and empty SHALL be accepted. Later the baby unit SHALL open its microphone path only for a parent that proves the secret, bound to both DTLS fingerprints, and refuse every other parent with a security warning.

#### Scenario: Attacker holds the PSK and every relayed envelope

- **WHEN** someone who photographed the invite and recorded every envelope ever relayed tries to connect to the baby unit while the real parent unit is offline
- **THEN** the baby unit never opens its microphone path for them, its core raises a security warning, and the real parent unit still escalates the outage

#### Scenario: Man in the middle after pairing

- **WHEN** a PSK holder relays between two separate DTLS sessions to the baby unit and the parent unit
- **THEN** the parent proof fails because the fingerprints differ, and the baby unit refuses the attempt

#### Scenario: Forget on the baby device

- **WHEN** the user forgets the pairing on the baby device
- **THEN** the pinned parent secret is deleted and a new invite can pair a new parent device

#### Scenario: Parent without a device name

- **WHEN** a parent unit with an empty "Name of this device" completes the first verification
- **THEN** the baby unit pins the parent secret, accepts the empty name, and the pairing works as with a name

### Requirement: Baby proof for a pinned pairing

The parent unit SHALL count a pinned pairing's attempt as connected only after the baby unit proves the same parent secret, bound to both fingerprints, over the DataChannel. Once pinned, both units SHALL refuse envelopes from the peer role that do not carry a valid pin tag over the whole envelope.

#### Scenario: Man in the middle keeps cycling the parent

- **WHEN** a PSK holder repeatedly gets the parent unit's DTLS session verified during an outage
- **THEN** the parent unit never shows connected without a valid baby proof, and escalation reaches level 2 on schedule

#### Scenario: PSK holder poses as the baby during an outage

- **WHEN** someone with the PSK sends presence and a stop notice to a pinned parent unit while the real baby unit is offline
- **THEN** the parent unit refuses them, escalation reaches level 2 on schedule, and the real baby unit reconnects afterwards

### Requirement: Parent secret persistence

The platform SHALL durably persist the parent secret before executing any later action that could send it, and the secret SHALL be sent only while the invite is valid. After the invite window, a parent unit whose secret the baby unit never acknowledged SHALL show the cause `baby_unrecognised` after 3 baby envelopes or attempts in a row without a pin tag or baby proof, and the baby unit, which never pinned, SHALL show `pair_again`.

#### Scenario: Acknowledgement lost before a parent restart

- **WHEN** the baby unit's acknowledgement of the parent secret is lost and the parent unit restarts
- **THEN** the parent unit still holds the persisted secret and reconnects without forgetting the pairing

#### Scenario: Secret never reached the baby

- **WHEN** the DataChannel fails right after the first verification and the parent unit restarts after the invite expired
- **THEN** the parent unit shows `baby_unrecognised` after the 3rd untagged baby envelope and not after the 2nd, the baby unit shows `pair_again`, and neither sends the secret again

### Requirement: Invite shown by the baby unit

The baby unit SHALL show the invite as a QR code (inverted) and as copyable text. The invite SHALL be valid for 5 minutes with a visible countdown and a "Show new code" action, and each new code SHALL carry a fresh PSK.

#### Scenario: Code expires

- **WHEN** the parent scans a code whose expiry has passed
- **THEN** pairing is rejected as expired and the parent is told to show a new code on the baby unit and to check the date and time of both devices

#### Scenario: Parent clock ahead at the first pairing

- **WHEN** the parent's wall clock is 10 minutes ahead of the baby's and it scans a fresh invite with a 5-minute expiry
- **THEN** the parent refuses the code as expired, stores nothing, and suggests checking the date and time

#### Scenario: Pairing in a dark room

- **WHEN** the baby unit's screen is at 10 % auto brightness and the code is shown
- **THEN** the screen stays at 10 % until the user taps "Make code brighter"

#### Scenario: Camera allowed on first start

- **WHEN** the parent allowed the camera on the first-start screen and opens the scan screen
- **THEN** the camera starts without a permission dialog

### Requirement: Invite payload v4

The invite SHALL be UTF-8 JSON `{"v":4,"k":<PSK>,"m":[<mailbox>…],"x":<expiry>}` of at most 300 bytes: the PSK as unpadded base64url of 32 random bytes, one to six mailbox strings (`r:<host[:port][/path]>` for a relay reached over `wss://`, `l:<address>:<port>` for a LAN mailbox with an RFC 1918 or RFC 4193 address), and the expiry in epoch seconds. It SHALL NOT carry a room id, tag, fingerprint, parent id, device name or any public IP address.

#### Scenario: Invite built by the baby device

- **WHEN** the baby device builds an invite for one relay mailbox
- **THEN** the text has exactly the fields `v`, `k`, `m` and `x`, is at most 300 bytes, and parses back to the same PSK, mailbox and expiry

#### Scenario: Default invite with internet

- **WHEN** a baby device with default settings and internet shows its invite
- **THEN** the invite carries the project server as its relay mailbox and its QR code decodes when shown inverted at 50 % brightness

### Requirement: Invite rejection

A payload with another version (including v3), a PSK of the wrong length, an invalid or unknown mailbox kind (including the removed `n:`), a relay mailbox whose host is an IP literal, a loopback LAN mailbox outside debug builds, more than six mailboxes, more than 300 bytes or a missing expiry SHALL be rejected as not a GuardedSleep code.

#### Scenario: Foreign QR code

- **WHEN** the parent scans a QR code that is not a v4 GuardedSleep invite
- **THEN** pairing is rejected as "not our code" and nothing is stored

#### Scenario: Link-local address

- **WHEN** an invite names a LAN mailbox with an `fe80::` address
- **THEN** it is rejected as not a GuardedSleep code

#### Scenario: Relay given as an IP address

- **WHEN** an invite names the relay mailbox `r:203.0.113.7:443` or `r:[2001:db8::1]`
- **THEN** it is rejected as not a GuardedSleep code

#### Scenario: Invite over the size limit

- **WHEN** an otherwise valid invite is 301 bytes long
- **THEN** it is rejected as not a GuardedSleep code, while the same invite at exactly 300 bytes is accepted

#### Scenario: Loopback in a release build

- **WHEN** a release build reads an invite with the LAN mailbox `l:127.0.0.1:8787` or `l:[::1]:8787`
- **THEN** it is rejected as not a GuardedSleep code, while a debug build accepts it

### Requirement: Invite size limit

When the mailboxes would exceed the size limit, the baby device SHALL drop own relays from the last one backwards, never a LAN mailbox, the project server or the first own relay, and SHALL fail the invite when the protected entries alone are too big.

#### Scenario: Too many relays

- **WHEN** the baby device builds an invite with more relay mailboxes than fit into six entries or 300 bytes
- **THEN** own relays are dropped from the last one backwards, and every LAN mailbox, the project server and the first own relay stay in the invite

### Requirement: Room id derived from the PSK

The signaling room id SHALL be the first 22 characters of base64url(HKDF-SHA256(PSK, info `gs-room/3`)), 128 bits. It SHALL NOT be reversible to the PSK and SHALL NOT be transmitted separately from the PSK.

#### Scenario: Room id from a known PSK

- **WHEN** both units derive the room id from the same PSK
- **THEN** they compute the same 22-character id, matching the conformance vectors

### Requirement: Direction-bound pairing proof

Each attempt SHALL be verified by `mac_role = HMAC-SHA256(PSK, "gs-pair-proof/3|" + role + "|" + room + "|" + fp_sender + "|" + fp_receiver)`. Each side SHALL send its own MAC and verify the peer's MAC with roles and fingerprints swapped, using a constant-time comparison. Peers on protocol v2 and v3 SHALL NOT pair with each other.

#### Scenario: Reflected proof

- **WHEN** an attacker who knows the room id reflects the baby unit's own proof back to it
- **THEN** verification fails and the microphone is never opened for that attempt

### Requirement: Fingerprint source

The fingerprint bound by the proof SHALL be parsed only from SDP lines that start with `a=fingerprint:`; a value inside any other line SHALL be ignored. Exactly one distinct, well-formed SHA-256 value SHALL be accepted. Otherwise the attempt SHALL fail with `fingerprint_invalid`.

#### Scenario: Fingerprint hidden in another line

- **WHEN** a relay puts a second SHA-256 fingerprint into another SDP line next to the real `a=fingerprint:` line
- **THEN** the hidden value is ignored and the proof binds the fingerprint of the real line

#### Scenario: Only a hidden fingerprint

- **WHEN** the only SHA-256 fingerprint of an SDP is inside a line that does not start with `a=fingerprint:`
- **THEN** the attempt fails with `fingerprint_invalid`

### Requirement: DTLS certificate cross-check

An attempt SHALL be verified only when the remote certificate fingerprint reported by the platform after DTLS connects equals the SDP fingerprint bound by the proof. This check SHALL be on by default and MAY be switched off only for a platform that cannot read WebRTC certificate statistics.

#### Scenario: DTLS runs against another certificate

- **WHEN** the DTLS peer presents a certificate whose fingerprint differs from the proven SDP fingerprint
- **THEN** the attempt is not verified

### Requirement: Pairing persisted only after verification

The parent unit SHALL persist a pairing only after its first verified attempt, so a wrong or foreign code never leaves a stored pairing. When no attempt has verified 20 000 ms after the parent accepted the code, it SHALL show that the baby unit is unreachable. A stored pairing SHALL record that the PSK was verified, and SHALL allow monitoring to start again with one tap, without a new QR scan.

#### Scenario: Wrong code

- **WHEN** the parent scans a valid-looking code whose baby unit never verifies
- **THEN** no pairing is stored

#### Scenario: Baby unreachable during pairing

- **WHEN** the parent accepted a code and no attempt has verified
- **THEN** it shows that the baby unit is unreachable at 20 000 ms and not at 19 999 ms, and no pairing is stored

### Requirement: Encrypted storage of pairing material

On Android the PSK, the derived room id, the mailbox set and the parent secret SHALL be stored encrypted with an AES-GCM key held in the Android Keystore (StrongBox when available). A transient decryption failure SHALL keep the record; a lost key SHALL delete it. Pairing material SHALL NOT appear in logs, Intents, Bundles, URLs or saved UI state, and app backup SHALL be disabled.

#### Scenario: Pasted code in the UI

- **WHEN** the parent pastes an invite into the text field and the activity is recreated
- **THEN** the pasted text is not restored from saved instance state

#### Scenario: Mailbox update stored

- **WHEN** the parent receives a mailbox update from the baby device
- **THEN** the new set is stored in the same encrypted record and never in plain preferences

#### Scenario: Keystore busy at start

- **WHEN** decrypting the stored pairing fails transiently at start
- **THEN** the record is kept, monitoring does not start, and the next start reads it and starts monitoring

#### Scenario: Key lost

- **WHEN** the Keystore key of the stored pairing is gone
- **THEN** the record is deleted and the user is asked to pair again

### Requirement: Forget pairing

"Forget" SHALL delete the stored pairing and the peer name of exactly one saved connection, cancel an open invite and, when the device has no saved pairing left in the role, cancel snooze and restore the phone's Do Not Disturb state if the app had changed it. Forgetting a connection SHALL NOT affect another saved connection. The pairings of the other role SHALL be kept.

#### Scenario: Forget on the baby unit

- **WHEN** the user forgets the only pairing on a baby unit that silenced the phone
- **THEN** the baby pairing is deleted and the previous Do Not Disturb state is restored

#### Scenario: Other role kept

- **WHEN** the user forgets the pairing as parent unit on a phone that also has a baby pairing
- **THEN** the baby pairing is still stored

#### Scenario: Forgetting one connection leaves the others

- **WHEN** the parent has stopped monitoring and forgets the saved connection "Grandma's"
- **THEN** "Grandma's" is deleted and the saved connection "Nursery" still connects without a new scan

### Requirement: Signaling transport security

Signaling to the internet SHALL use `wss://`. Every socket and HTTP client of the Android app SHALL come from one guarded connection factory that lets cleartext (`ws://`, `http://`, `mqtt://`) pass only toward the addresses of its closed address policy and TLS to any host, in every build type, and no policy SHALL allow the internet in clear. A `ws://` own relay toward a private address SHALL be used only as a LAN mailbox with admission.

#### Scenario: Address policies

- **WHEN** the LAN listener policy or the alert output policy checks a cleartext target
- **THEN** the LAN listener policy allows private LAN addresses only (RFC 1918 and RFC 4193), the alert output policy also 100.64.0.0/10, link-local addresses and host names whose every resolved address is local, and neither allows loopback or multicast

#### Scenario: Release build with a ws:// URL

- **WHEN** a release build is given a `ws://` signaling URL on the internet
- **THEN** the connection is refused by the platform

#### Scenario: Offline baby unit on the home Wi-Fi

- **WHEN** a release build connects to `ws://192.168.1.20:<port>`
- **THEN** the connection is allowed, and only admission frames and sealed envelopes cross it

### Requirement: One invite codec in the core

The core SHALL build and parse the invite (the current payload version of "Invite payload"), with the PSK bytes and the current epoch seconds supplied by the platform, and SHALL classify a rejected text as not our code, incomplete paste or expired. Unknown fields SHALL be ignored. Every client SHALL use this codec through its binding, conformance vectors SHALL cover it through every binding, and no platform SHALL parse invite text itself.

#### Scenario: Cut-off paste

- **WHEN** a client passes an invite text that starts with `{` but is not complete JSON
- **THEN** the core rejects it as an incomplete paste, on Android and in the browser alike

#### Scenario: Unknown field

- **WHEN** a valid v4 invite carries an extra field `"z":1`
- **THEN** it parses to the same PSK, mailboxes and expiry as without the field

#### Scenario: Expiry boundary

- **WHEN** an invite with expiry `x` is parsed at `x` and at `x - 1` epoch seconds
- **THEN** it is rejected as expired at `x` and accepted at `x - 1`

#### Scenario: Empty paste

- **WHEN** a client passes an empty text or whitespace only
- **THEN** the core rejects it as an incomplete paste

### Requirement: Saved pairings and connection names

A parent device SHALL keep at most 5 saved baby devices and a baby unit at most 10 saved parent devices, each as an independent pairing. Every saved pairing SHALL have a local connection name of 1 to 30 characters that the user can change. The name SHALL be stored encrypted with its pairing and SHALL NOT be sent to any peer or relay, and it SHALL NOT appear on the lock screen, in a notification, in a log or in a text form of the pairing. Forgetting SHALL delete exactly one saved pairing.

#### Scenario: Third baby device on a parent device

- **WHEN** a parent device with 2 saved baby devices sets up a new device
- **THEN** the scan screen opens and a third baby device is saved next to the first two

#### Scenario: Babysitter as fifth parent device

- **WHEN** a baby device with 4 saved parent devices (mum, dad, grandma, grandpa) pairs the babysitter's device
- **THEN** 5 parent devices are saved and none of the 4 was replaced

#### Scenario: New pairing never replaces a saved one (failure)

- **WHEN** a baby device with 10 saved parent devices is asked to pair another parent device
- **THEN** it shows no code and keeps all 10 pairings until the user forgets one

#### Scenario: Forget one parent device

- **WHEN** the user forgets one of two parent pairings on the baby unit
- **THEN** that pairing is deleted and the other parent still connects without a new scan

#### Scenario: Both directions paired

- **WHEN** phone A paired as baby unit with phone B, and later B paired as baby unit with A
- **THEN** each phone holds two pairings and either can start monitoring in either role without a new scan

#### Scenario: Third parent device

- **WHEN** the baby unit holds two parent pairings and asks for a third invite
- **THEN** an invite is created and the third parent device is saved next to the first two

#### Scenario: Renamed connection

- **WHEN** the user renames a connection to "Home – old phone"
- **THEN** the name is shown in lists and status lines on this device, and no message to the peer contains it

#### Scenario: Connection names stay off the lock screen (failure guard)

- **WHEN** a session runs with a connection named "Nursery" while the phone is locked
- **THEN** no notification, lock-screen text, log line or text form of the pairing contains "Nursery"

#### Scenario: Names stay off the monitor over the lock screen (failure guard)

- **WHEN** a session runs with a connection named "Nursery" and the monitor, the kiosk or the alert screen shows over the lock screen
- **THEN** that screen does not contain "Nursery", and the name shows again after an unlock

### Requirement: Security warnings are rate limited

A sender refused by the pin SHALL raise a security warning, `unknown_parent_attempt` on the baby unit and `wrong_key_attempt` on the parent unit, at most once per 300 000 ms per device, whatever the key.

#### Scenario: Warnings are rate limited

- **WHEN** a pinned baby unit refuses an unknown parent at 0 ms, 100 000 ms, 299 999 ms and 300 000 ms
- **THEN** it raises `security_warning` with `unknown_parent_attempt` at 0 ms and at 300 000 ms only

### Requirement: Default connection name

The connection name SHALL be chosen and stored with the pairing when it is saved and SHALL NOT be derived from the list position. On either unit it SHALL be the peer's device name, cut to its first 30 characters, if the peer sent a non-empty one that no saved connection of the role uses, otherwise the first free of "Baby device", "Baby device 2" … (parent unit) or "Parent device", "Parent device 2" … (baby unit).

#### Scenario: Default name on the parent unit

- **WHEN** a parent unit saves its first pairing, then a second one, and the baby devices sent no name
- **THEN** the connections are stored as "Baby device" and "Baby device 2" until the user renames them

#### Scenario: Default name from the baby device

- **WHEN** a parent unit saves a baby device that sent "Nursery", then one that sent no name
- **THEN** the connections are stored as "Nursery" and "Baby device"

#### Scenario: Baby name already used

- **WHEN** a parent unit holds a baby device saved as "Nursery" and a second baby device sends "Nursery"
- **THEN** the second connection is stored as "Baby device"

#### Scenario: Default name does not follow the list

- **WHEN** a parent unit holds "Baby device" and "Baby device 2", forgets "Baby device" and saves a new pairing
- **THEN** "Baby device 2" keeps its name and the new connection is stored as "Baby device"

#### Scenario: Default name on the baby unit

- **WHEN** a baby unit saves a parent that sent "Dad's phone", then one that sent no name, then another that sent no name
- **THEN** the connections are stored as "Dad's phone", "Parent device" and "Parent device 2"

#### Scenario: Peer name already used

- **WHEN** a baby unit already holds a parent saved as "Mum" and a second parent sends "Mum"
- **THEN** the second connection is stored as "Parent device"

### Requirement: Baby device name

At the first verification the baby unit SHALL send its device name ("Name of this device", never the phone model, empty meaning none) to the parent unit only over the verified DTLS DataChannel, like the parent's name. The name SHALL NOT be part of any proof, and the parent unit SHALL read it only at the first verification. It SHALL NOT reach a relay in the clear or appear in a log, a notification or a text form.

#### Scenario: Baby device with a name

- **WHEN** a baby unit with "Name of this device" set to "Nursery" completes the first verification
- **THEN** the parent unit receives "Nursery" inside the DataChannel and offers it as the connection name

#### Scenario: Baby device without a name

- **WHEN** a baby unit with an empty "Name of this device" completes the first verification
- **THEN** the parent unit accepts the empty name, stores the numbered default and the pairing works as before

#### Scenario: Old baby device without the field

- **WHEN** a baby unit that sends no name field completes the first verification
- **THEN** the parent unit accepts the reply and stores the numbered default

#### Scenario: Baby device name never leaves the channel (failure guard)

- **WHEN** a simulation pairs with a baby device named with a known canary name and captures every log line, relay envelope and notification
- **THEN** the canary appears in none of them in any encoding

### Requirement: Last used day

Each saved pairing SHALL record the local calendar day on which a monitoring session last had a verified link with its peer, also when the date changes during a session, stored only inside the encrypted pairing record and only as a day, never a time of day. The day SHALL NOT be sent to any peer or relay and SHALL NOT appear in any log.

#### Scenario: Last used updated by a verified session

- **WHEN** a monitoring session first verifies the link with "Nursery" today
- **THEN** the saved pairing "Nursery" records today as its last used day

#### Scenario: Night across midnight

- **WHEN** a session with "Nursery" started at 22:00 yesterday and is still verified at 07:00 today
- **THEN** the saved pairing "Nursery" records today as its last used day

#### Scenario: Last used day stays private (failure guard)

- **WHEN** a session verifies the link and writes the last used day
- **THEN** the day appears in no log line, no text form of the pairing and no message to the peer or a relay

### Requirement: Forget all connections

The device SHALL offer to forget all saved connections of both roles at once. It SHALL delete every pairing record and its key, including records that cannot be read at that moment, cancel an open invite and snooze, restore Do Not Disturb as a single forget does, and keep the app settings. It SHALL report success only when every record and key is gone. The controller SHALL refuse it while a session is active.

#### Scenario: Device given away

- **WHEN** a device with 2 saved parent devices and 3 saved baby devices forgets all connections
- **THEN** all 5 pairing records and their keys are deleted, and the app settings are unchanged

#### Scenario: Unreadable record deleted too (failure)

- **WHEN** one of the saved pairing records cannot be read at the moment the user forgets all connections
- **THEN** that record and its key are deleted as well, and no pairing remains

#### Scenario: Deletion that fails is reported (failure)

- **WHEN** one pairing file cannot be deleted while the user forgets all connections
- **THEN** the device says that not every connection could be forgotten and does not report success

### Requirement: Invite screen brightness

While the code is shown, the app SHALL NOT raise the screen brightness above its level before the code appeared; it MAY cap it at 50 %. Only "Make code brighter", tapped by the user, MAY raise it.

#### Scenario: Brightness cap

- **WHEN** the code is shown
- **THEN** the app does not raise the brightness above its earlier level, may cap it at 50 %, and raises it only on the user's tap on "Make code brighter"

### Requirement: Parent accepts the invite

The parent unit SHALL accept the invite by scanning it or by pasting the text; on Android the camera permission SHALL come from the first-start permission screen and be requested on the scan screen only if still missing, and the web client SHALL request it when scanning starts.

#### Scenario: Scan or paste

- **WHEN** the parent unit receives an invite
- **THEN** it accepts it by scanning or by pasting the text, and the web client requests the camera when scanning starts

### Requirement: Parent device shown on the baby unit

After pinning, the unlocked baby unit SHALL show "Connected: " followed by the saved connection name of every connected parent device, in the order they connected in this session, or "No parent device is connected" when none is. It SHALL offer no "Not my device" action. Over the system lock screen it SHALL show only the number of connected parents. It SHALL show the security warning when it refuses a parent.

#### Scenario: Someone else paired first

- **WHEN** the baby unit shows "Connected: " with a device name the user does not recognise
- **THEN** the user stops monitoring, forgets that parent device under Parent devices (a connected parent cannot be forgotten, so only after Stop), and pairs again with a new code, and the other saved parent devices stay

#### Scenario: Refused parent

- **WHEN** someone with the PSK but without the parent secret tries to connect to a pinned baby unit
- **THEN** the baby unit shows a security warning and never opens its microphone path for them

#### Scenario: Every connected name

- **WHEN** Mum's phone connected at 19:01 and Dad's phone at 19:02
- **THEN** the baby unit shows "Connected: Mum's phone, Dad's phone", and after Dad's link is released it shows "Connected: Mum's phone"

#### Scenario: Nobody connected

- **WHEN** no parent device is connected
- **THEN** the baby unit shows "No parent device is connected"

#### Scenario: No names over the lock screen (failure guard)

- **WHEN** Mum's phone and Dad's phone are connected and the baby monitor shows over the system lock screen
- **THEN** it shows "2 parents connected" and no device name

### Requirement: Manager flag stored with the pairing

The manager permission of a parent pairing SHALL be stored encrypted with that pairing on the baby device, SHALL be removed with it, and SHALL NOT be restored from a backup, sent to a relay or logged. The baby unit SHALL send it only to the parent it belongs to, over that parent's verified DataChannel.

#### Scenario: Forget removes the permission

- **WHEN** a manager's pairing is forgotten on the baby device
- **THEN** no trace of the permission remains and a new pairing of that device starts without it

#### Scenario: Flag stays off the wire (failure guard)

- **WHEN** a simulation runs with managers and non-managers
- **THEN** no relay frame, log line or message to another parent contains a permission value

### Requirement: Managers see the parent's own device name

The name a manager sees for a parent device SHALL be the device name that parent itself sent in its parent pin. The baby device's own local connection name for a parent SHALL NOT be sent to any other device.

#### Scenario: Names on the Manage places screen

- **WHEN** the baby device calls a parent "Hall tablet" locally and that parent sent "Grandma's tablet"
- **THEN** a manager sees "Grandma's tablet"

### Requirement: A removed pairing may leave a tombstone

A tombstone SHALL be stored sealed with the same Keystore key as a pairing, hold only the material needed to verify the removed device once and answer "removed", live at most 30 days, at most 10 at a time, and SHALL be excluded from backups and never logged.

#### Scenario: Tombstone is purged

- **WHEN** it was delivered, expired or "forget all" ran
- **THEN** no tombstone and no related key material is left

### Requirement: The removed notice reuses the places-full key

The baby's "removed" notice SHALL reuse the places-full key and label: that one key covers both refusal outcomes, separated by a fixed trailing outcome byte in the MAC input (none for "places full", `0x01` for "removed"), so a tag of one outcome never verifies as the other and no new key label exists. A removed notice SHALL bind the fresh DTLS fingerprint pair of the attempt it answers, so an old notice cannot be replayed on another attempt.

#### Scenario: A tag of one outcome never verifies as the other

- **WHEN** a "places full" tag is presented as a "removed" notice, or the reverse
- **THEN** it does not verify

### Requirement: Rejoin from the baby unit only through Allow

The unlocked baby unit SHALL offer the rejoin only through "Allow" in its Parent devices list and SHALL NOT show a "Let another parent device join" button; the parent device keeps its own request.

#### Scenario: Join button gone from the baby unit

- **WHEN** the baby unit is unlocked during monitoring
- **THEN** it shows the "Parent devices" button and no "Let another parent device join" button, and the parent screen keeps its own "Let another parent device join"

### Requirement: Invite built for a trusted parent

The baby unit SHALL build an invite on the request of a trusted parent link (`parent-invite`) exactly as it builds its own: payload v4, 5 minutes, a fresh PSK from its own CSPRNG, its own mailboxes. It SHALL hand the invite only to the requesting parent over the verified DataChannel and SHALL close it once the first parent has proved the pairing.

#### Scenario: Own pairing per parent device

- **WHEN** mum invites grandma's tablet and mum adds it
- **THEN** the baby unit holds three independent pairings with three PSKs, rooms and pins, and forgetting mum's pairing leaves grandma's connection working

#### Scenario: Inviter's secrets stay out (attack)

- **WHEN** a simulation runs the invite with a known PSK and parent secret for mum
- **THEN** the log canary finds neither in any log, in any encoding, and the invite text contains neither

#### Scenario: Single use

- **WHEN** grandma's tablet proved the pairing and a second device scans the same code
- **THEN** the invite is burned, nothing is stored and both devices are told it was not accepted

### Requirement: The new pairing shares nothing with the inviter's

The PSK of an invited pairing SHALL NOT be derived from, or reuse, the requester's PSK or parent secret. The pin of the new parent SHALL stay in memory until the inviter confirmed it (`parent-invite`); persisting it follows "Pairing persisted only after verification".

#### Scenario: Pin waits in memory

- **WHEN** grandma's tablet proved the pairing and mum has not answered yet
- **THEN** the baby unit holds the pin in memory only and has stored no pairing

### Requirement: The pin carries an optional check code

The pin message of a first-pairing parent SHALL carry its 4-digit check code in the optional field `check`, which a receiver without invite support ignores. The code SHALL be drawn at the start of the pairing, shown on the joining device from the scan on, and SHALL carry no key material. A baby unit holding a pending invite SHALL refuse a pin without it.

#### Scenario: Older joining app (failure guard)

- **WHEN** a joining app that sends no `check` field scans an invite
- **THEN** the baby unit refuses it as unsupported and stores nothing, while the same app still pairs through the ordinary join window

### Requirement: No remote pairing

An invite SHALL remain a physical scan or a paste on the new device. The baby unit and the inviting parent device SHALL NOT send an invite to any address, account, messenger or relay on behalf of the user, and the invite SHALL NOT be derivable from any identifier of the new device.

#### Scenario: No send action

- **WHEN** the invite screen of a parent device is shown
- **THEN** it offers no action that sends the invite anywhere

#### Scenario: Pasted text still works

- **WHEN** the new device receives the invite text by any means outside the app and pastes it within 5 minutes
- **THEN** it pairs as for a scan, and the inviter still has to confirm it

### Requirement: No copyable invite text while monitoring

As the one exception to "Invite shown by the baby unit": while it monitors, the baby unit SHALL show an invite only as a QR code, under the rules of `parent-invite` ("Baby-unit invite screen"), and SHALL NOT show it as copyable text.

#### Scenario: No copyable text while monitoring

- **WHEN** the baby unit monitors and shows the code of "Add parent device"
- **THEN** the screen has no "Copy", "Share" or "Save" action, and the copyable text appears only on the invite shown before monitoring
