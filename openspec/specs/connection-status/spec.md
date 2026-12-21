# connection-status Specification

## Purpose

Show both people involved, the parent and anyone walking past the baby unit, whether monitoring works right now, with colour, symbol and plain words, and without light or sound that could wake the child. Migrated from ADR-013 and ADR-018 §2 (connection visibility), as built on Android from the core's link state.

## Requirements

### Requirement: Parent ambient bar

While monitoring is started, every parent screen, including Settings and open sheets, SHALL show a full-width status bar at the top that renders the core's link state and escalation level. The connected state SHALL have a green frame and a green background taken from the fixed safety colours, one status symbol and words that name the baby device. No second link symbol SHALL be added next to it.

#### Scenario: Normal night

- **WHEN** the link is connected
- **THEN** the bar has the green safety frame and background with one symbol and reads "Connected" with the baby device's connection name

#### Scenario: Green in every scheme

- **WHEN** the link is connected under Dusk, Day or night mode
- **THEN** the bar uses the same green frame and background in all three

#### Scenario: Colour-blind parent at the bedside

- **WHEN** a parent who cannot tell red from green looks at the connected bar
- **THEN** the symbol and the word "Connected" tell the state without the colour

#### Scenario: Settings opened while monitoring

- **WHEN** the parent opens Settings or the More sheet while monitoring
- **THEN** the status bar stays visible and keeps showing the current state

### Requirement: Ambient bar per level

The bar SHALL show level 0 in blue with a refresh symbol, saying "Connecting" in the core state `connecting` and "Reconnecting" in `reconnecting`; level 1 in orange with a 2 px outline, a broken-link symbol and "Can't reach … · Still trying" ("Not connected yet" while `connecting`); level 2 and above in red, slowly pulsing, with a broken-link and exclamation symbol and the outage duration; a stopped peer in grey with a pause symbol; a link that needs the user in red with the reason.

#### Scenario: Short drop

- **WHEN** a link that was connected in this run has been down for 10 seconds
- **THEN** the bar is blue with a refresh symbol and says it is reconnecting, without a timer

#### Scenario: Outage passes level 1

- **WHEN** the link has been down for 25 seconds
- **THEN** the bar is orange with a broken-link symbol and says the baby device cannot be reached and the app is still trying

#### Scenario: First connection not answered

- **WHEN** a link that never connected in this run has been running for 25 seconds
- **THEN** the bar is orange and says "Not connected yet", not blue

#### Scenario: Outage passes level 2

- **WHEN** the link has been down for 70 seconds
- **THEN** the bar is red, pulses slowly and shows how long there has been no connection

### Requirement: Status is never colour alone

Every status SHALL combine colour with a symbol and a text label. Pulsing SHALL become static when the system asks for reduced motion. Screen-reader announcements of status changes SHALL follow "State announcements".

#### Scenario: Colour-blind parent

- **WHEN** a parent who cannot tell red from green looks at the bar
- **THEN** the symbol and text alone tell whether the link is connected or lost

### Requirement: Plain copy

User-facing status copy SHALL NOT contain IP addresses, port numbers, protocol terms (such as WebSocket, DTLS, ICE or socket errors) or internal terms (escalation level numbers, "level", "link", "peer"). Stages SHALL be named by what the device does. A link that needs the user SHALL say what to do in plain words: pair again, or update one of the devices.

#### Scenario: Protocol mismatch

- **WHEN** the link fails with `update_required`
- **THEN** the parent reads that one of the devices needs a GuardedSleep update, without any technical term

#### Scenario: No level numbers

- **WHEN** the link reaches level 3
- **THEN** the parent reads "Loud alarm sounding" and "Still no connection", and no level number or the word "level" appears

### Requirement: Restored notice

After recovery from level 1 or above, the parent SHALL show a card that the link is connected again, how long the baby was not monitored (duration in words) and the missed-sound result, until the parent taps OK, and SHALL post a notification with the same duration. The card SHALL NOT dismiss itself; a new outage SHALL replace it.

#### Scenario: Recovery after 90 seconds

- **WHEN** the link recovers after a 90-second outage
- **THEN** the parent sees "Connected again" with "Monitoring was interrupted for 1 min 30 s", and the card stays until OK is tapped

#### Scenario: Incomplete report

- **WHEN** the link recovers and the missed-events report is not complete
- **THEN** the card says it is not known whether there were sounds, and shows no count

#### Scenario: New drop while the card is shown

- **WHEN** the "Connected again" card is shown and the link drops again
- **THEN** the card disappears and the bar shows the new outage

### Requirement: Weak connection

When the link is connected but rated `poor`, the parent SHALL show a "Weak connection — sound may break up" chip without changing the bar's connected state. When it is rated `slow`, the parent SHALL show "Slow connection — alerts may be delayed by about {seconds} s" with the cause when known (mobile data, relayed through TURN), also without changing the connected state.

#### Scenario: Poor quality while connected

- **WHEN** the link quality drops to poor while the attempt stays verified
- **THEN** the weak-connection chip appears and the bar stays green

#### Scenario: Slow link

- **WHEN** the link is rated `slow` with an expected delay of 3 s over mobile data
- **THEN** the parent shows that alerts may be delayed by about 3 s over mobile data, and the bar stays green

### Requirement: Monitoring notification text

The parent's persistent monitoring notification SHALL say whether it is connected, connecting or reconnecting to the baby unit, and that monitoring continues when the app is closed.

#### Scenario: Reconnecting in the background

- **WHEN** the link is reconnecting while the app is in the background
- **THEN** the notification says it is reconnecting to the baby unit and that monitoring continues when the app is closed

### Requirement: Baby unit edge indicator

The baby unit SHALL code the link state by shape, not hue alone: a solid bar of 160 x 22 dp while a verified parent device monitors, no mark at level 0, a dashed top edge at level 1, and a full frame with a slow pulse (static with reduced motion) from level 2; with several parent links, the best link sets the mark. Every kiosk mark colour SHALL have a relative luminance at most that of `#5A1414`, and the baby unit SHALL never use sound or vibration for any connection state.

#### Scenario: Parent phone goes away at night

- **WHEN** the parent device has been unreachable for 2 minutes
- **THEN** the baby unit shows a dim full frame with a slow pulse and stays silent

#### Scenario: Still trying

- **WHEN** the parent device has been unreachable for 30 seconds
- **THEN** the baby unit shows a dashed top edge, distinguishable from the fine and the lost marks without colour

#### Scenario: Bar size

- **WHEN** a verified parent device is monitoring
- **THEN** the kiosk shows one solid bar 160 dp wide and 22 dp high whose colour stays within the luminance cap

#### Scenario: Best link drives the bar

- **WHEN** mum's link is `connected` and dad's link has been reconnecting for 2 minutes
- **THEN** the kiosk shows the solid bar and no frame

### Requirement: Baby unit status on touch-wake

When someone wakes the baby unit's screen, it SHALL show the link status in plain words: connected, waiting for the parent unit, reconnecting, parent unit not responding — still trying, or parent unit stopped monitoring. With more than one saved parent pairing it SHALL say how many of the 2 places are connected, counting only connected parent devices and not one in its grace period, without names.

#### Scenario: Adult checks the baby phone

- **WHEN** an adult touches the baby phone while the parent unit is unreachable
- **THEN** the screen says the parent unit is not responding and that the app is still trying

#### Scenario: Count on touch-wake

- **WHEN** mum and dad are connected and an adult touches the baby device
- **THEN** the screen says "2 of 2 parent devices connected" and shows no names

#### Scenario: One of two connected

- **WHEN** an adult touches the baby phone while one parent device is connected and 3 more are saved
- **THEN** the screen says "1 of 2 parent devices connected"

#### Scenario: Dad in grace

- **WHEN** mum is connected, dad's network dropped 2 minutes ago and an adult touches the baby phone
- **THEN** the screen says "1 of 2 parent devices connected"

### Requirement: Baby status line

While monitoring, the baby kiosk SHALL always show one dim status line (at least 4.5:1 against black at kiosk brightness) with the state in words and the connection name, such as "Listening · Travel cot" or "Parent device not responding — still trying". The parent-monitoring chip SHALL sit directly above it as its own element; neither replaces the other. The needs-attention square SHALL stay next to the bar. During a granted talk only the talk indicator SHALL show; the chip hides too.

#### Scenario: Adult glances at the tablet

- **WHEN** an adult looks at the locked baby kiosk while it is connected
- **THEN** the status line says it is listening and names the connection, without a touch

#### Scenario: Talk running

- **WHEN** the parent talks to the baby device
- **THEN** the chip, the status line and the edge mark are hidden and only the talk indicator shows

#### Scenario: Chip above the status line

- **WHEN** a verified parent device is connected and the kiosk is dimmed
- **THEN** "Parent is monitoring" sits directly above "Listening · Travel cot", and the bar sits below them

### Requirement: Baby needs-attention mark

When the baby unit's battery is low or critical or its charger was pulled while monitoring, the kiosk SHALL add a separate small square next to the bar and say "Needs attention" with the reason in the status line, without sound, vibration or extra brightness.

#### Scenario: Charger pulled

- **WHEN** someone unplugs the baby tablet during monitoring
- **THEN** the kiosk shows the bar plus the square and "Needs attention: not charging", and stays silent

### Requirement: Baby set-up confirmation

From the first verified contact with a parent device, for at most 60 seconds, and on every touch-wake, the baby kiosk SHALL show a larger confirmation at the touch-wake brightness that names the parent connection and that it is listening ("Connected to the parent device" when no name is known), and then dim back to the status line.

#### Scenario: Grandparent sets up the tablet

- **WHEN** a user starts monitoring on the baby device and the parent device connects
- **THEN** the kiosk shows "Connected to Anna's phone · Listening" from that moment for 60 seconds before it dims

#### Scenario: Parent not there yet

- **WHEN** monitoring starts on the baby device and no parent device has connected
- **THEN** no confirmation is shown and the kiosk stays at minimum brightness with its status line

### Requirement: Full-screen connection alert

From level 2 the parent SHALL show the shared full-screen alert template (`parent-alerts`) with a label of what the phone does, a headline, the outage counter, one sentence with the next stage and its clock time, and, until acknowledged, "I'm checking" as the only filled, pinned action. While acknowledged it SHALL stay red, say "Alarm paused", show when sound returns and have no filled action.

#### Scenario: One minute without connection

- **WHEN** the link reaches level 2
- **THEN** the screen says "Your phone is vibrating", shows the counter and says when the loud alarm starts if there is still no connection

#### Scenario: Parent is checking (failure)

- **WHEN** the parent taps "I'm checking" at 03:12 and the link stays down
- **THEN** the screen stays red, says sound returns at 03:17, and at 03:17 the loud alarm starts

### Requirement: Troubleshooter presentation

The connection alert SHALL render the core's cause hint as one plain cause line with the first step visible, "Try now" and further steps folded behind "More steps". Before the first connection of a run it SHALL also offer "Wrong connection?", the way back to the saved connections. "Stop monitoring" SHALL be a quiet text button at the end of the content.

#### Scenario: Baby device offline

- **WHEN** the cause hint is `peer_absent` at level 2
- **THEN** the card says the baby device isn't online, shows the first step and "Try now", and the other steps stay folded until "More steps" is opened

#### Scenario: Hotel Wi-Fi blocks the media

- **WHEN** the cause hint is `media_blocked`
- **THEN** the card says the connection is blocked on this network and suggests mobile data

### Requirement: Leaving from the alarm needs confirmation

From level 2, "Wrong connection?" and "Stop monitoring" SHALL both open the stop confirmation of `device-setup` "Stopping monitoring on the parent", which silences and acknowledges nothing. Only at levels 0 and 1 MAY "Wrong connection?" stop monitoring with one tap.

#### Scenario: Wrong connection on the red screen (failure)

- **WHEN** a link that never connected reaches level 2 and the parent taps "Wrong connection?"
- **THEN** the stop confirmation opens, vibration and the soft tone continue, and monitoring stops only after the confirmation

#### Scenario: Wrong connection while still blue

- **WHEN** a link that never connected has run for 10 seconds and the parent taps "Wrong connection?"
- **THEN** monitoring stops and the saved connections are shown, without a confirmation

### Requirement: State announcements

Screen readers SHALL hear each stage change once: politely for level 0 and 1, assertively from level 2, for a stopped peer, a link that needs the user and a silent microphone. Counters and countdowns SHALL NOT be in a live region and SHALL be labelled in words. On a full-screen alert, focus SHALL move to the headline and return on close.

#### Scenario: Counter ticking

- **WHEN** a screen reader user stays on the no-connection screen for a minute
- **THEN** the stage was announced once and the ticking counter is not announced, but reads "1 minute 12 seconds" when focused

### Requirement: Feedback before the first connection

Before the first connection of a run, the parent SHALL show orange "Not connected yet" from level 1, play the core's not-connected chain and keep the notification "Not monitoring: no connection to the baby device". It SHALL NOT show a level 2 or 3 alert, play the loud alarm or bypass Do Not Disturb.

#### Scenario: Dad forgot the baby device

- **WHEN** dad starts monitoring at 20:00:00, puts the device in his pocket and the baby device never starts
- **THEN** he hears a soft tone at 20:00:15 and every 15 s until 20:02:00, then every 30 s until 20:04:30, the notification stays, and no loud alarm comes

#### Scenario: Urgent tone and prompt at 5 minutes

- **WHEN** no connection exists at 20:05:00 after a start at 20:00:00
- **THEN** a more urgent tone, distinct from the soft tone, plays and the prompt "Time to act now, or end monitoring" shows "Keep trying" and "Stop monitoring"

#### Scenario: Keep trying restarts the chain

- **WHEN** dad taps "Keep trying" at 20:05:20 and there is still no connection
- **THEN** soft tones follow at 20:05:35 and 20:05:50 and the urgent tone and prompt return at 20:10:20

#### Scenario: Stop monitoring from the prompt

- **WHEN** dad taps "Stop monitoring" in the prompt at 20:05:20
- **THEN** monitoring ends, the tones stop and the notification is removed

#### Scenario: Help before the first connection

- **WHEN** dad taps the orange "Not connected yet" at 20:02 while the baby device is not started
- **THEN** the troubleshooter opens with the cause "the baby device isn't online" and its steps

#### Scenario: Chain ends on connect

- **WHEN** the baby device starts at 20:07
- **THEN** the notification is removed, the chain ends and the monitor shows "Connected"

#### Scenario: Chain ends on stop

- **WHEN** dad stops monitoring at 20:09 before any connection
- **THEN** the tones end and the notification is removed

### Requirement: Prompt at 5 minutes

At 5 minutes without a connection, the parent SHALL show the prompt "Time to act now, or end monitoring" with the actions "Keep trying" and "Stop monitoring", as a heads-up notification plus the same card on the monitor screen, not as a full-screen alert.

#### Scenario: Prompt as heads-up and card

- **WHEN** the prompt is shown at 20:05:00 while the screen is off
- **THEN** it appears as a heads-up notification with "Keep trying" and "Stop monitoring" and as the same card on the monitor screen, and no full-screen alert opens

#### Scenario: No Do Not Disturb bypass

- **WHEN** Do Not Disturb is on at 20:05:00 with no connection
- **THEN** neither the urgent tone nor the prompt bypasses it, and the orange state, the notification and the card stay visible

### Requirement: Urgent tone

While the prompt is unanswered, the urgent tone SHALL repeat every 30 s and the soft tones SHALL NOT resume. The urgent tone SHALL be one fixed tone, whatever connection alarm tone pair is chosen. Each urgent tone SHALL come with one short vibration and soft tones with none.

#### Scenario: Urgent tone repeats until an action

- **WHEN** the prompt stays unanswered after 20:05:00
- **THEN** the urgent tone plays again at 20:05:30, 20:06:00 and 20:06:30 and no soft tone plays, until the user taps an action or the link connects

#### Scenario: Urgent tone ignores the tone pair

- **WHEN** dad chose any connection alarm tone pair in settings and no connection exists at 20:05:00
- **THEN** the urgent tone is the same fixed tone for every pair

#### Scenario: Vibration with the urgent tone only

- **WHEN** no connection exists from 20:00:00 to 20:05:30
- **THEN** the soft tones at 20:00:15 to 20:04:30 come with no vibration, and the urgent tones at 20:05:00 and 20:05:30 each come with one short vibration

### Requirement: Keep trying keeps the state

"Keep trying" SHALL keep the orange state and the notification and SHALL NOT reset the orange clock; only the tone chain restarts.

#### Scenario: Keep trying keeps the orange state

- **WHEN** dad taps "Keep trying" at 20:05:20 after a start at 20:00:00 with no connection
- **THEN** the monitor stays orange "Not connected yet" with its clock still counting from 20:00:20, the notification stays, and only the tone chain restarts

### Requirement: Positive tone on connection

When the link becomes connected, the parent SHALL play one short positive tone from the core's recipe (three rising notes, under 1 second, at about half the volume of the soft tone) together with "Connected", on every connection of a run including the first and every return after a loss, also when no warning has sounded. It SHALL use the soft tone's output, with no Do Not Disturb bypass, no alarm stream and no vibration. The baby device SHALL NOT play it.

#### Scenario: Baby device started later

- **WHEN** mum starts the baby device at 20:07 after dad's chain started at 20:00
- **THEN** one positive tone plays when the monitor shows "Connected"

#### Scenario: Calm start

- **WHEN** dad starts monitoring at 20:00:00 and the link connects at 20:00:03
- **THEN** the positive tone plays although no warning sounded

#### Scenario: All clear after a loss

- **WHEN** mum's link connected at 21:00, is lost at 23:00 and returns at 23:00:40
- **THEN** the monitor shows "Connected" again and the positive tone plays once

#### Scenario: Positive tone uses the soft output

- **WHEN** the positive tone plays with Do Not Disturb on
- **THEN** it plays on the soft tone's output, not on the alarm stream, does not bypass Do Not Disturb and comes with no vibration

#### Scenario: Baby device never plays it

- **WHEN** the baby device's link connects
- **THEN** it plays no sound

### Requirement: Baby battery in the parent bar

While connected and a battery reading is known, the parent status bar SHALL show a battery symbol before the percent, with the charging bolt before the symbol when charging. The spoken label SHALL be unchanged and SHALL say charging when it applies. Without a reading, or when not connected, nothing SHALL be shown. The browser parent bar SHALL show the same symbol, order and labels.

#### Scenario: Connected with battery

- **WHEN** the link is connected and the battery is 55 percent, not charging
- **THEN** the bar shows a battery symbol and "55%", and the spoken label reads "Baby device battery 55 percent"

#### Scenario: Charging

- **WHEN** the battery is 80 percent and charging
- **THEN** the bar shows the bolt, the battery symbol and "80%" in that order

#### Scenario: Battery reading unknown

- **WHEN** no battery reading exists or the link is not connected
- **THEN** no symbol and no percent are shown

#### Scenario: Web shows the same battery

- **WHEN** the browser parent is connected with a reading of 55 percent
- **THEN** its bar shows the same symbol, order and labels

### Requirement: Other parent status

When the baby unit has more than one saved parent pairing, the parent monitoring screen SHALL show a quiet line saying whether another parent device is connected, from the status the baby unit sends, and SHALL hide it while its own link is not connected. It SHALL NOT change the ambient bar, which reflects only this parent's own link.

#### Scenario: Other parent leaves

- **WHEN** the other parent device's link stops
- **THEN** this parent's screen says the other parent device is not connected and its bar stays green

#### Scenario: Own link down

- **WHEN** this parent's own link is lost
- **THEN** the other-parent line is hidden until the link is connected again

#### Scenario: Five saved, two connected

- **WHEN** the baby unit has 5 saved parent pairings and mum and dad are connected
- **THEN** mum's screen says that another parent device is connected

### Requirement: Pair again per parent device

When a parent's proof fails for good on the baby unit (pin mismatch), the baby unit SHALL report that pairing as `needs_pair_again`, a typed status distinct from an outage, SHALL NOT count it as a connected parent and SHALL NOT retry it as an outage.

#### Scenario: Pin mismatch

- **WHEN** a device on parent B's pairing presents a proof that does not match B's pin
- **THEN** B's link reports `needs_pair_again`, is not counted as connected, and A's link is unaffected

### Requirement: Troubleshooter step for a forgotten connection

Whenever the troubleshooter shows the cause `peer_absent`, at level 2 or opened from "Not connected yet", it SHALL also list the step "If the other device was reset or forgot this connection, forget it here too and set it up again." on Android and in the web client.

#### Scenario: Baby device forgot this parent

- **WHEN** the baby device forgot this parent device and the parent, monitoring again, opens the troubleshooter with the cause `peer_absent`
- **THEN** the troubleshooter lists "If the other device was reset or forgot this connection, forget it here too and set it up again."

### Requirement: The monitor names the monitored baby device

While a parent device monitors one baby device, connected or not, the monitor screen SHALL always name that baby device. No extra dialog SHALL be shown.

#### Scenario: Two children, one monitored

- **WHEN** the parent device monitors "Nursery" and "Leo's room" is also saved
- **THEN** the monitor screen names "Nursery"

#### Scenario: Monitor names the device while reconnecting

- **WHEN** the parent device monitors "Nursery" and its link is reconnecting
- **THEN** the monitor screen still names "Nursery"

### Requirement: Liveness line

While connected, the parent SHALL show how long ago the last message from the baby unit arrived ("Connected · checked {seconds} s ago"), updated at least every second, so a quiet night still shows a live link.

#### Scenario: Quiet room

- **WHEN** no audio has flowed for an hour and heartbeats keep arriving
- **THEN** the liveness line keeps counting up from 0 after every heartbeat

### Requirement: Baby parent-monitoring chip

While monitoring, the baby kiosk SHALL show one chip driven only by the core link states of its parent links, with no platform timer, as the state table says: green "Parent is monitoring", neutral grey "Waiting for a parent device" or orange "Parent isn't monitoring", all from the fixed safety colours. A parent link in grace SHALL NOT change the chip while another link is `connected`. Wording and colours SHALL stay the same when dimmed.

#### Scenario: Parent listening

- **WHEN** the link to a verified parent device is `connected`
- **THEN** the kiosk shows the green chip "Parent is monitoring"

#### Scenario: Parent stopped on purpose

- **WHEN** the only connected parent device stops monitoring on purpose
- **THEN** the kiosk shows the orange chip "Parent isn't monitoring" at once

#### Scenario: One of two parents stops

- **WHEN** mum and dad are connected and dad stops monitoring on purpose
- **THEN** the chip stays green "Parent is monitoring" and the solid bar stays

#### Scenario: One of two parents drops

- **WHEN** mum and dad are connected and dad's network drops for 3 minutes
- **THEN** the chip stays green while mum's link is `connected`, during and after dad's grace period

#### Scenario: Last parent stops

- **WHEN** mum stopped monitoring earlier and dad, the last connected parent device, stops on purpose
- **THEN** the kiosk shows the orange chip "Parent isn't monitoring" at once

#### Scenario: Last parent link lost

- **WHEN** the last connected parent device loses the network
- **THEN** the chip turns grey "Waiting for a parent device" when the core leaves `connected`, and orange when that link reaches level 2 with `link_lost`

#### Scenario: Start without a verified parent

- **WHEN** monitoring started on the baby device 1 second ago and no parent device has connected
- **THEN** the kiosk shows the grey chip "Waiting for a parent device", not orange

#### Scenario: Stale heartbeat

- **WHEN** the only verified parent device stops sending DataChannel messages at time T while the transport still looks open
- **THEN** the chip leaves green when the core leaves `connected`, at the latest `liveness_ms` after T (25 s by default, 35 s at most, `link-supervision` "Loss detection"), and the platform runs no timer of its own

#### Scenario: Same wording dimmed

- **WHEN** the kiosk dims after 30 seconds without touch
- **THEN** the chip keeps its wording and colour family at kiosk brightness

#### Scenario: Swiped-away parent app

- **WHEN** the parent swipes the app away and the monitoring service stays connected
- **THEN** the baby chip still reads "Parent is monitoring"

### Requirement: Kiosk bar when the parent is not monitoring

When the last connected parent device deliberately stopped monitoring, the dimmed kiosk SHALL show an orange bar of 160 x 22 dp with a different shape from the green bar, within the kiosk luminance cap, instead of no mark. It SHALL NOT use sound, vibration or extra brightness.

#### Scenario: Parent stopped, kiosk dimmed

- **WHEN** the parent stops monitoring and the kiosk is dimmed
- **THEN** the kiosk shows the orange bar, distinguishable from the green bar without colour, and stays silent

#### Scenario: Parent stopped, kiosk at touch-wake

- **WHEN** someone touches the baby device after the parent stopped monitoring
- **THEN** the status says the parent unit stopped monitoring and the orange bar stays within the touch-wake brightness

### Requirement: Baby parent-monitoring state table

The baby chip and the kiosk bar SHALL follow one table over the core states of all parent links. Green chip and solid bar while a verified link is `connected`. Otherwise, with the last link that was connected: grey chip if none was connected in this run or it is `reconnecting` below level 2; orange chip if it is `peer_stopped` (orange bar) or at level 2 or more. Needs attention adds its square; talk hides both. Design section 6 has the table.

#### Scenario: Two parents listening

- **WHEN** mum and dad are connected and verified
- **THEN** the chip is green "Parent is monitoring" and the green solid bar shows

#### Scenario: Needs attention keeps the chip

- **WHEN** someone unplugs the baby tablet while a verified parent device is connected
- **THEN** the chip stays green, the solid bar stays, and the needs-attention square appears beside the bar

#### Scenario: Talk hides chip and bar

- **WHEN** a verified parent device is connected and a talk is granted
- **THEN** the chip and the bar are hidden and only the talk indicator shows

#### Scenario: Parent never arrives

- **WHEN** the baby device has monitored for 10 minutes and no saved parent device has connected
- **THEN** the chip stays grey "Waiting for a parent device", because no parent device was there to stop, and the kiosk shows the dim full frame with the slow pulse of level 2 and up

#### Scenario: Last parent reconnecting

- **WHEN** the only connected parent device has been unreachable for 40 seconds
- **THEN** the chip is grey "Waiting for a parent device" and the kiosk shows the dashed top edge

#### Scenario: Last parent lost

- **WHEN** the only connected parent device has been unreachable for 60 seconds and the core raised `link_lost`
- **THEN** the chip is orange "Parent isn't monitoring" and the kiosk shows the dim full frame

### Requirement: Who is listening after unlock

After kiosk unlock, the baby unit's connection list SHALL mark the connected parent devices by their local connection names and show the other saved parent devices with their last-used line.

#### Scenario: Names after unlock

- **WHEN** mum and dad are connected and the user unlocks the baby device and opens its connections
- **THEN** "Mum's phone" and "Dad's phone" are marked as connected and the other saved parent devices show their last-used line

### Requirement: Places full notice on the parent

When its session ends with "places full", the parent device SHALL show "Not listening: two other parent devices are using {name}." with OK, play one notification sound without bypassing Do Not Disturb, and keep a notification without the connection name until OK is tapped. It SHALL end the reminders and the "Not monitoring" notification of the run. It SHALL NOT show the monitoring screen or "Connected" for that baby device. OK SHALL return to Home.

#### Scenario: Grandma is told she is not listening

- **WHEN** grandma's device receives "places full" at 21:05
- **THEN** it shows "Not listening: two other parent devices are using {name}." with OK, plays one notification sound and the reminders end

#### Scenario: Screen off at the start

- **WHEN** grandma started monitoring with the screen off and "places full" arrives
- **THEN** the notification stays on the lock screen, without the connection name, until grandma taps OK

#### Scenario: After OK

- **WHEN** grandma taps OK on the notice
- **THEN** her device shows Home and is not monitoring

#### Scenario: Never looks monitored (failure)

- **WHEN** grandma's device has received "places full"
- **THEN** it never shows the monitoring screen or "Connected" for that baby device

### Requirement: Cause line when the place is taken

When a parent link connected since its start receives a verified "places full", its connection alarm SHALL add the cause line "Two other parent devices are using the baby device.", without the connection name, without changing the level, sound or escalation.

#### Scenario: Mum learns why

- **WHEN** mum's device, connected since its start, receives a verified "places full" while it escalates
- **THEN** its connection alarm shows "Two other parent devices are using the baby device." and escalates exactly as before

### Requirement: Join hint before the first connection

When the troubleshooter is opened before the first connection of a run, or from a connection alarm while other parent devices of the baby device may be connected, it SHALL also list the step "If the baby device is on and other parent devices are connected, ask one of them, or the baby device, to let you join." on Android and in the web client.

#### Scenario: Grandma missed the start

- **WHEN** grandma starts at 21:00 after the join window closed and taps the orange "Not connected yet"
- **THEN** the troubleshooter lists "If the baby device is on and other parent devices are connected, ask one of them, or the baby device, to let you join."

#### Scenario: Mum missed the window after a baby restart

- **WHEN** the baby device was restarted by hand at 22:00, dad joined at once, mum's device was out of range until 22:05 and her connection alarm escalates
- **THEN** the troubleshooter of her alarm lists "If the baby device is on and other parent devices are connected, ask one of them, or the baby device, to let you join."

### Requirement: A removed parent device is told plainly

A parent device that is removed by a manager SHALL show a Home card "{name} removed this device from the baby device. To listen again, add it on the baby device." until dismissed, with no alarm style, and one notification that sounds once if its app is running. A parent that has had no answer from a baby unit for 24 hours SHALL show a calm "Can't reach the baby device. Check that it is on and still paired." in the same place. Neither SHALL use safety colours or alarm sounds.

#### Scenario: Card after removal

- **WHEN** a verified "removed" arrives
- **THEN** the baby disappears from the list and the card shows once

#### Scenario: Calm hint (failure guard)

- **WHEN** a baby unit has not answered for 24 hours
- **THEN** the hint shows with no alarm and the pairing is kept

### Requirement: Hint to the baby device

From the 5-minute prompt on, a parent device without a connection SHALL also say "It keeps trying by itself. If it stays disconnected: on the baby device, open Parent devices; if this device shows Allow there, tap it." Before the prompt it SHALL NOT show this hint.

#### Scenario: Hint with the prompt

- **WHEN** Dad's phone has had no connection since 22:00 and the prompt appears at 22:05
- **THEN** its help also says "It keeps trying by itself. If it stays disconnected: on the baby device, open Parent devices; if this device shows Allow there, tap it."

#### Scenario: No hint before the prompt

- **WHEN** Dad's phone has had no connection since 22:00 and it is 22:04
- **THEN** the hint to the baby device is not shown
