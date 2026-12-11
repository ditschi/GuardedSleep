# talk-back Specification

## Purpose

Let a parent speak to the child through the baby unit's loudspeaker while holding a talk button, only over a trusted, pinned link, briefly, gently, accountably and without ever hiding the child's crying or raising a false noise alert.

## Requirements

### Requirement: Push-to-talk

The parent unit SHALL offer a talk button on the monitoring screen while the link is connected and the device is unlocked, and talk SHALL run only while the button is held, except for the screen-reader path of "Screen-reader talk". Pressing SHALL ask the baby unit for a talk; the microphone SHALL be sent only after the grant and only until release; releasing SHALL end the talk at once, also after the finger slid off.

#### Scenario: Parent reassures the child

- **WHEN** the parent holds the talk button on a connected link and the baby unit grants the talk
- **THEN** the parent unit shows "Speak now", and the parent's voice plays on the baby unit until the button is released

#### Scenario: Not connected

- **WHEN** the link is not connected
- **THEN** the talk button is unavailable and pressing it sends nothing

#### Scenario: Released before the grant

- **WHEN** the parent releases the button before the baby unit granted the talk
- **THEN** the parent's microphone is never sent, and the baby unit stops its chime and plays nothing else

#### Scenario: No answer from the baby unit (failure)

- **WHEN** neither a grant nor a denial arrives within 3 seconds of the press
- **THEN** the parent unit ends the request and says that the baby device did not answer

#### Scenario: Release after ten seconds

- **WHEN** the parent releases the button 10 seconds into a talk
- **THEN** the microphone closes and the baby unit stops playing

#### Scenario: Finger slides off

- **WHEN** the finger slides off the button and lifts
- **THEN** the talk ends, and sliding up shows "Talk-back can't be locked" without locking it

### Requirement: Talk ends when the hold is interrupted

The parent unit SHALL end a talk and close its microphone at once when the touch is cancelled, the app leaves the foreground, the screen turns off, a phone call starts, the microphone fails or its permission is revoked.

#### Scenario: Incoming call mid-hold

- **WHEN** a call arrives on the parent phone while the parent holds the talk button
- **THEN** the talk ends, the microphone closes and the baby unit stops playing

#### Scenario: Locked parent device (failure)

- **WHEN** someone touches the screen of the parent device over its lock screen
- **THEN** no talk request is sent and the baby unit plays nothing

### Requirement: Microphone permission before the first talk

On Android, the parent unit SHALL take the microphone permission from the first-start permission screen; the web client SHALL ask at the first talk. If it is still missing at a press, the parent unit SHALL ask for it in a separate step, never during a hold; a press without permission SHALL send no talk request and SHALL offer the permission step instead.

#### Scenario: Allowed on first start

- **WHEN** the parent allowed the microphone on the first-start screen and presses the talk button for the first time
- **THEN** the talk request is sent without a permission step

#### Scenario: First press without permission

- **WHEN** the parent presses the talk button without microphone permission
- **THEN** no talk request is sent, and a sheet explains why the microphone is needed and asks for it

#### Scenario: Permission refused

- **WHEN** the parent refuses microphone permission
- **THEN** no talk request is sent, and the parent unit says that talk-back needs the microphone and how to allow it

### Requirement: Half duplex

While the parent holds the talk button, the parent unit SHALL NOT play the baby's audio and SHALL keep showing the live level meter. After release it SHALL resume the previous listening state; if the parent was not listening, it SHALL listen for 60 seconds so the parent hears the child's reaction (requirement "After-talk listening is shown apart from sending").

#### Scenario: Parent was listening

- **WHEN** the parent listens with the lock on, holds the talk button and releases it
- **THEN** the baby's audio is silent on the parent unit while the button is held and plays again after release

#### Scenario: Reaction after the talk

- **WHEN** the parent was not listening and releases the talk button
- **THEN** the parent unit listens for 60 seconds and then stops, unless the parent keeps listening or stops earlier

### Requirement: Talk only over a trusted, pinned link

The baby unit SHALL grant a talk only to a parent link that is trusted and pinned: the attempt verified, a parent secret pinned for this pairing and its proof passed on this attempt, and the link alive. Talk audio SHALL travel only on that attempt's media, encrypted by DTLS-SRTP. No talk message SHALL be accepted through a mailbox.

#### Scenario: Stranger in the room

- **WHEN** a client without the pairing key sends a talk request through any mailbox
- **THEN** the baby unit ignores it and plays nothing

#### Scenario: Verified attempt before the pin (failure)

- **WHEN** a talk request arrives on a verified attempt before any parent secret is pinned
- **THEN** the baby unit ignores it and plays nothing

### Requirement: Playback only for the granted link

The baby unit SHALL play talk audio only from the talk line of the attempt whose talk it granted, and only while that talk runs. Talk receivers SHALL start disabled before any audio can play, every other talk receiver SHALL stay disabled during a talk, and talk audio received outside a grant SHALL be discarded and counted as a security warning, without its content.

#### Scenario: Audio without a grant (failure)

- **WHEN** audio arrives on a talk line while no talk is granted on that attempt
- **THEN** the baby unit plays none of it and records a security warning

#### Scenario: Second parent streams during another talk (failure)

- **WHEN** parent A's talk is granted and parent B's attempt sends audio on its talk line
- **THEN** only A's audio plays

### Requirement: Talk ends with the link

The baby unit SHALL end a talk when its attempt closes or is declared lost, when monitoring stops or the link is released, and at the latest at the talk deadline. Every grant SHALL carry a playback deadline that the baby unit's media layer enforces by itself, so the speaker turns silent at the deadline even if a stop instruction is lost.

#### Scenario: Link lost during a talk (failure)

- **WHEN** the attempt closes or liveness declares it lost while a talk is running
- **THEN** the baby unit stops playing, and the talk ends on both devices

#### Scenario: Stop instruction lost (failure)

- **WHEN** the baby unit's media layer misses the instruction to stop a talk
- **THEN** the speaker turns silent at the talk deadline on its own

#### Scenario: Baby app killed mid-talk (failure)

- **WHEN** the baby app is killed while a talk plays
- **THEN** the speaker is silent, and at the next start any volume the app changed is restored

### Requirement: Talk limits

The baby unit SHALL end a talk by itself 30 seconds after granting it, independent of the parent. The parent unit SHALL show the remaining time and give a haptic signal 5 seconds before the end. The baby unit SHALL accept at most one talk request per link per second.

#### Scenario: Button stuck or parent app frozen (failure)

- **WHEN** the parent unit stops sending anything 5 seconds into a talk
- **THEN** the baby unit stops playing at the latest 30 seconds after the grant

#### Scenario: Long message

- **WHEN** the parent holds the button for 40 seconds
- **THEN** the talk ends after 30 seconds, and the parent unit says that the limit was reached and when the button can be held again

### Requirement: Talk budget

A new talk request SHALL be granted as soon as the previous talk has ended, within the budget: across all parent links, talks SHALL pause noise detection for at most 90 seconds within any 10 minutes, and a request beyond it SHALL be denied. A talk released before its grant SHALL count toward the budget. On a budget denial the parent unit SHALL say when talk-back is available again and offer Listen.

#### Scenario: Talk again right after a slip

- **WHEN** the parent releases the talk button at 00:05 by accident and holds it again at 00:06
- **THEN** after the 500 ms hold the request is sent and granted and the parent speaks again, with no wait message and no denial

#### Scenario: Chained presses while the baby cries (failure)

- **WHEN** one or two parents press and release the talk button as often as they can for 10 minutes and the baby starts crying at minute 3
- **THEN** a noise alert reaches the parents no later than 92 seconds (the 90-second budget plus the 2-second tail) after the cry started

#### Scenario: Budget used up

- **WHEN** talks have paused noise detection for 90 seconds within the last 10 minutes
- **THEN** the next talk request is denied, the parent sees when talk-back is available again and is offered Listen, and noise detection keeps running

### Requirement: One talker at a time

The baby unit SHALL run at most one talk at a time. A talk request from another parent link while a talk runs SHALL be denied, and every other trusted parent SHALL be told that a parent is talking and when it ends.

#### Scenario: Both parents press

- **WHEN** parent A is talking and parent B presses the talk button
- **THEN** B is denied, B's screen says that the other parent device is talking, and A's talk continues

### Requirement: Gentle start

Before the parent's voice, the baby unit SHALL play a soft chime, unless the chime is switched off on the baby unit, and then fade the voice in, at the talk-back volume set on the baby unit and independent of the ringer mode. The chime and the voice SHALL play through the baby unit's built-in loudspeaker, never its earpiece; a connected Bluetooth or wired output MAY be used instead. The parent unit SHALL NOT change the baby unit's volume.

#### Scenario: Baby phone ringer off

- **WHEN** the baby phone's ringer is off and a talk is granted
- **THEN** the chime and the voice play at the talk-back volume, and the ringer stays off

#### Scenario: Loudspeaker, not earpiece (failure guard)

- **WHEN** a talk is granted on a baby phone with no headset connected
- **THEN** the voice comes out of the loudspeaker and is audible across the room at the default volume

### Requirement: Loudness cap on the baby unit

The baby unit SHALL cap the loudness of talk audio by itself, independent of the sender: it SHALL judge the incoming talk level before its own gain, SHALL lower the gain within 200 ms when that level exceeds a fixed ceiling, and its highest volume SHALL stay at or below about 70 % of the device's maximum alarm volume. The cap SHALL NOT lower the gain for speech at normal level.

#### Scenario: Sender sends full-scale audio (failure)

- **WHEN** talk audio jumps from silence to full scale
- **THEN** the baby unit lowers the gain within 200 ms and never plays above its ceiling

#### Scenario: Normal speech

- **WHEN** the parent speaks at a normal level close to the phone
- **THEN** the voice plays at the set volume without the cap lowering it

### Requirement: Volume restored after a talk

The baby unit SHALL restore any system volume it changed for a talk when the talk ends, but only if the user has not changed that volume meanwhile.

#### Scenario: After the talk

- **WHEN** a talk ends and nobody touched the volume
- **THEN** the baby unit's volumes are as they were before the talk

#### Scenario: User changed the alarm volume during a talk

- **WHEN** the user changes the alarm volume on the baby phone during a talk
- **THEN** the baby unit keeps the user's new volume when the talk ends

### Requirement: Honest playability

The baby unit SHALL report talk-back to every trusted parent as on, off, muted or not supported, and SHALL report muted, and deny requests as muted, when the device would not make the talk audible (alarm sounds blocked by the user's own Do Not Disturb, or the volume could not be set). Before a press, the parent unit SHALL show the talk button as unavailable with the reason whenever talk-back is not on.

#### Scenario: Baby phone in total silence

- **WHEN** the baby phone's own Do Not Disturb blocks alarm sounds
- **THEN** the parent's talk button says that the baby device cannot play sound right now, and no talk is granted

### Requirement: Playback check

The baby unit SHALL check with its own microphone whether each talk was audible, by comparing the room level during the chime (or the voice, with the chime off) with the level just before, and SHALL report the talk as heard or unconfirmed to the talking parent. After an unconfirmed talk the parent unit SHALL say that the voice may not be audible on the baby device; it SHALL never claim the child heard it. The check SHALL use level numbers only and SHALL keep and send no audio.

#### Scenario: Laptop baby unit with the sound off (failure)

- **WHEN** a browser baby unit's system output is muted and a parent talks
- **THEN** the parent sees that the voice may not be audible on the baby device

#### Scenario: Headphones on the baby device (failure)

- **WHEN** talk audio plays only into headphones connected to the baby device
- **THEN** the talk is reported as unconfirmed

#### Scenario: Normal talk

- **WHEN** the chime and the voice play from the baby unit's loudspeaker
- **THEN** the talk is reported as heard and the parent sees no warning

### Requirement: Playback check only where it can decide

The playback check SHALL report unknown instead of unconfirmed when the level before the talk is at or above the noise threshold, a noise event is running, the level before the talk is unstable, or the baby unit does not capture raw; an unknown result SHALL count neither as heard nor as unconfirmed and SHALL show no warning.

#### Scenario: White-noise machine in the room

- **WHEN** a steady white-noise machine keeps the level at the noise threshold and a parent talks
- **THEN** the check reports unknown and the parent sees no warning

### Requirement: Repeated unconfirmed talks

After three unconfirmed talks in a row the baby unit SHALL report that talk-back may not be audible, and the parent SHALL show this before the next press, until a talk is heard or an adult opens the talk-back settings on the baby unit. This warning SHALL NOT deny talk requests.

#### Scenario: Baby device output stays off

- **WHEN** three talks in a row are unconfirmed
- **THEN** the parent's talk button warns that the voice may not be audible on the baby device, and talking stays possible

#### Scenario: Crying child (failure)

- **WHEN** the baby is crying and a parent talks three times
- **THEN** the checks report unknown, talk-back stays available without a warning, and no talk is denied for audibility

### Requirement: Alerts take precedence over talk

A talk press SHALL count as acknowledgment of the running noise event for that parent. Any alert sound or vibration on the parent unit SHALL end a running talk first and then play at its normal level. A test alert SHALL be unavailable while a talk runs. After a talk, the parent unit's alert audio SHALL play on the same output at the same level as before.

#### Scenario: Battery warning during a talk

- **WHEN** a baby battery warning with sound is due on the parent unit while the parent holds the talk button
- **THEN** the talk ends, the microphone closes, and then the warning plays

#### Scenario: Alert audio after a talk (failure)

- **WHEN** a noise alert plays on the parent unit after a talk ended
- **THEN** it plays on the same output and at the same level as before the talk

### Requirement: Talk-back indicators and accountability

While it plays a talk, the baby unit SHALL show a static, dim microphone indicator with "Parent is talking" that does not wake the kiosk screen to normal brightness. Its touch-wake status SHALL name the last talk with the parent device's local connection name, time and duration, kept only on the device. The parent unit SHALL show the talk state: one moment, speak now, ended with the reason, or denied with the reason.

#### Scenario: Adult in the baby room

- **WHEN** an adult wakes the baby unit's screen after a parent talked
- **THEN** the status shows which parent device talked, when and for how long

### Requirement: No speech into the open microphone

While its microphone is open, the parent unit SHALL make no spoken screen-reader announcements and play no sounds of its own, and SHALL signal grant, 5 seconds left and end by haptics and visible state.

#### Scenario: Screen reader on the parent

- **WHEN** a parent uses a screen reader and holds the talk button
- **THEN** nothing is spoken by the parent device until the talk ends, and the grant is felt as a haptic signal

### Requirement: Talk-back settings

The baby unit's Basic settings SHALL let an adult switch talk-back off and on for each saved parent pairing (on by default), set its volume on a slider in alarm-volume steps (about 10 % to 70 %, 50 % by default) with a button that plays the chime at the chosen volume, and switch the chime off and on (on by default). These settings SHALL be changeable only on the baby unit; no message from a parent SHALL change them. Switching talk-back off during a talk SHALL end it at once.

#### Scenario: Silent baby unit wanted

- **WHEN** an adult switches talk-back off on the baby unit
- **THEN** the baby unit denies every talk request and the parent's talk button shows that talk-back is off on the baby device

#### Scenario: Switched off during a talk

- **WHEN** an adult switches talk-back off while a parent talks
- **THEN** the playback stops at once and the parent sees that talk-back was switched off

#### Scenario: Remote change attempt (failure)

- **WHEN** a trusted parent sends any message that tries to turn talk-back on or change its volume
- **THEN** the baby unit's settings stay unchanged

#### Scenario: Trying the volume

- **WHEN** the adult moves the volume slider and taps the try button
- **THEN** the chime plays through the loudspeaker at the chosen volume

### Requirement: No recording of talk audio

Neither device SHALL store, record or log talk audio, and talk audio SHALL NOT be kept beyond what the media pipeline needs to play it. The parent's microphone SHALL be open only while the talk button is held.

#### Scenario: After a talk

- **WHEN** a talk has ended
- **THEN** no talk audio exists on either device, and the parent's microphone is closed

### Requirement: Deliberate hold

The parent unit SHALL request a talk only after the talk button was held for 500 ms; Listen keeps 150 ms. A shorter press SHALL send nothing and show "Hold the button to talk". From the press the unit SHALL fill a ring around the button until activation and give one short haptic tick; with reduced motion the ring is a static indicator. The grant keeps the "Speak now" colour flip, filled ring and haptic.

#### Scenario: Press shorter than the hold

- **WHEN** the parent holds the talk button for 400 ms and releases it
- **THEN** no talk request is sent and the hint "Hold the button to talk" shows

#### Scenario: Press reaches the hold

- **WHEN** the parent holds the talk button for 500 ms
- **THEN** a talk is requested and the state is "One moment…"

#### Scenario: Ring during the hold

- **WHEN** the parent presses and keeps holding the talk button
- **THEN** a short haptic tick is felt at the press and a ring fills around the button until the talk is requested

#### Scenario: Reduced motion

- **WHEN** reduced motion is on and the parent holds the talk button
- **THEN** a static indicator shows during the hold and nothing animates

#### Scenario: Press that began on Listen (failure)

- **WHEN** a press starts on the Listen bar and slides onto the talk button
- **THEN** no talk request is sent

### Requirement: Talk only while unlocked and in front

The parent unit SHALL send a talk request only while the device is unlocked, the screen is on and the app is in front, on every path including the screen-reader path.

#### Scenario: Locked device with a screen reader (failure)

- **WHEN** the "Start talking" action is invoked while the device is locked
- **THEN** no talk request is sent

### Requirement: Screen-reader talk

For a screen-reader user the talk button SHALL offer the accessibility actions "Start talking" and "Stop talking", and a visible Stop button of at least 48 dp SHALL show while talking. "Start talking" SHALL request the talk without a hold and the talk SHALL run until Stop or the 30 second cap, with the haptics at 5 seconds left and at the cut. This is the only talk that does not end on release.

#### Scenario: Start and stop with TalkBack

- **WHEN** a TalkBack user invokes "Start talking" and later "Stop talking" or the Stop button
- **THEN** the talk runs until then and ends at once on Stop

#### Scenario: Screen-reader talk reaches the cap

- **WHEN** a screen-reader talk is not stopped
- **THEN** haptics mark 5 seconds left and the cut, and the talk ends after 30 seconds

### Requirement: After-talk listening is shown apart from sending

Releasing the talk control SHALL end sending at once, whatever the hold length, and the tile SHALL leave the speaking look in the same step. When the parent was not already listening, the tile SHALL read "Listening · {seconds} s" with the listening look and a Stop control for the 60 s listen, then return to "Hold to talk"; Stop ends it at once. Pressing it during the listen starts a new request; the countdown restarts at that release. The browser parent SHALL behave the same.

#### Scenario: Hold 5 s

- **WHEN** the parent holds the talk control from 0 s and releases at 5.0 s
- **THEN** the talk ends with reason `released` at 5.0 s, the tile reads "Listening · 60 s" counting down with a Stop control, and at 65.0 s it reads "Hold to talk"

#### Scenario: Hold 12 s

- **WHEN** the grant allows 30 s and the parent releases at 12.0 s
- **THEN** the talk ends at 12.0 s and the 60 s listen starts at 12.0 s

#### Scenario: Talk again while listening

- **WHEN** the parent holds the talk control 20 s into the listen and releases it later
- **THEN** the countdown goes, the talk starts after the hold, and after the release the countdown starts again from 60 s

#### Scenario: Stop the after-talk listen

- **WHEN** the parent taps Stop 10 s into the listen
- **THEN** the audio stops at once and the tile reads "Hold to talk"

#### Scenario: Parent was already listening

- **WHEN** the parent listened on purpose before the talk, talks and releases
- **THEN** no countdown shows and listening simply continues

#### Scenario: Keep listening

- **WHEN** the parent taps the keep-listening line during the countdown
- **THEN** the countdown disappears and the listen control reads on

#### Scenario: Web shows after-talk listening

- **WHEN** the browser parent releases the talk control
- **THEN** its tile shows the same listening look, 60 s countdown and Stop control

### Requirement: After-talk listening does not acknowledge

The acknowledgment by a talk press SHALL last only while the talk runs. The after-talk listen SHALL NOT acknowledge the running noise event: when it ends or the parent stops it while the event still runs, that parent's normal alert chain SHALL start.

#### Scenario: Parent fell asleep after talking (failure)

- **WHEN** a noise event starts at 2 s, the parent holds the talk button from 3 s to 8 s, does not touch the phone again, and the child is still crying at 68 s
- **THEN** the alert stops while the parent talks, and that parent's normal alert chain starts at 68 s when the after-talk listen ends

#### Scenario: Cry ends during the after-talk listen

- **WHEN** the parent talked during a noise event and the child stops crying 30 s into the after-talk listen and stays quiet
- **THEN** no alert sound or vibration starts when the listen ends, because the child has not been loud for more than 13 s

#### Scenario: Stop while the cry goes on

- **WHEN** the parent taps Stop during the after-talk listen while the noise event still runs
- **THEN** that parent's normal alert chain starts at once

### Requirement: Talk never silences other parents or fault alarms

Neither a talk nor an after-talk listen SHALL silence noise alerts on another parent device beyond the noise pause of the talk itself, and neither SHALL delay or silence a connection alarm or a battery warning.

#### Scenario: Other parent keeps alerts

- **WHEN** parent A talks and then listens after the talk, and a cry starts 5 s after A's release
- **THEN** parent B, who does not listen, gets a noise alert for that cry

#### Scenario: Link loss during the after-talk listen (failure)

- **WHEN** the link of parent A drops during A's after-talk listen
- **THEN** the connection status and alarm apply at once, as without a listen

#### Scenario: Battery warning during the after-talk listen

- **WHEN** a baby battery warning with sound is due during the after-talk listen
- **THEN** it plays as without a listen

### Requirement: After-talk listen is felt at its end and survives the lock

When the listen ends on its own, the parent unit SHALL vibrate once briefly; the browser parent only where it can vibrate. Locking the phone SHALL NOT end the listen.

#### Scenario: End of the listen is felt

- **WHEN** the after-talk listen ends at 65.0 s and no noise event runs
- **THEN** the parent phone vibrates once briefly and the monitor is in its normal state

#### Scenario: Locked phone keeps listening

- **WHEN** the parent locks the phone 30 s into the listen
- **THEN** the listen goes on until 60 s
