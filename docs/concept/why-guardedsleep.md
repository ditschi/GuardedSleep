# Why GuardedSleep?

> STATUS: UNDER DISCUSSION -- Product positioning. Reference only; binding behaviour lives in [`openspec/specs/`](../../openspec/specs/).

Privacy is our reason to build GuardedSleep, but it is not everyone's reason to use it. This page explains what GuardedSleep does better than the two things parents use today, **for parents who do not care about privacy**:

- **A. an open phone or messenger call** (WhatsApp, Signal, FaceTime) between two phones;
- **B. a dedicated baby monitor** (DECT or radio parent unit, or a Wi-Fi camera).

It also says honestly where each alternative is still simpler. Privacy arguments are in [vision.md](vision.md), the market overview in [competitive-analysis.md](competitive-analysis.md), the event and long-distance scenarios in [personas.md](personas.md) (Persona A) and [use-cases.md](use-cases.md).

Each benefit is tagged **built** (in a spec today), **decided** (in an active change in [`openspec/changes/`](../../openspec/changes/)) or **idea** (in the [backlog](../backlog.md)).

## At a glance

| What parents need                | Phone call               | Baby monitor (DECT/radio) | GuardedSleep                                         |
| -------------------------------- | ------------------------ | ------------------------- | ---------------------------------------------------- |
| Notice noise without listening   | ✗ headset all evening    | ✓                         | ✓ vibration, screen, level meter                     |
| Know when the connection is lost | ✗ sounds like silence    | ~ beep when out of range  | ✓ escalating alarm, missed-noise report              |
| Distance                         | unlimited                | ✗ a few rooms             | ✓ unlimited over the internet                        |
| Works without internet           | ✗                        | ✓                         | ✓ local Wi-Fi (planned for alpha)                    |
| Alerts through silent mode / DND | ✗                        | – own device              | ✓                                                    |
| Silent next to the child         | ✗ rings, two-way audio   | ✓                         | ✓ silent unless you talk back (decided)              |
| Check before you leave the room  | ✗                        | ~                         | ✓ test alert, battery, mic check                     |
| Your phone stays free            | ✗ line busy              | ✓                         | ✓                                                    |
| Extra hardware                   | none                     | ✗ two devices to charge   | none, an old phone will do                           |
| Mobile data                      | continuous stream        | –                         | audio only on noise                                  |
| Setup                            | ✓ none                   | ✓ switch on               | install twice, scan a QR code                        |
| See the child                    | ✗ (✓ on a video call)    | ✓ camera models           | ✗ audio only, [on purpose](#why-audio-only-no-video) |
| Talk back to the child           | ✓                        | often ✓                   | ~ push-to-talk (decided, alpha)                      |
| Privacy                          | depends on the messenger | radio can be overheard    | end-to-end encrypted, no server hears it             |

✓ yes · ~ partly · ✗ no · – not applicable. Details and the honest downsides follow below.

## The core difference

A call is a **pipe**: it carries sound for as long as it lasts, and the parent has to listen to know anything. A dedicated monitor is a watcher, but **tied to a radio range and to extra hardware**. GuardedSleep is a watcher that runs on the phones you already carry and **reaches as far as the internet does**: the baby unit decides when something happens and tells the parent, and it also tells the parent when it can no longer watch.

## Why audio only, no video

> STATUS: DECIDED for the current product (owner, 2026-12-05). A continuous video feed is `REJECTED`; video as part of an alert is an `IDEA` for later ([backlog](../backlog.md)).

Today GuardedSleep transmits sound and alerts, no camera picture. This is a product decision, not a missing feature.

- **It is built for being out.** Its main use is the evening away from the cot: a dinner, a party, a wedding, the neighbours' garden. A parent who keeps looking at a live picture of their sleeping child is half absent, and the people they are talking to feel it. A phone that stays in the pocket until it matters lets the evening stay an evening.
- **A picture distracts for nothing.** A video feed shows every movement, and most movements mean nothing: the child turns over, stretches, settles again. Each one catches the eye and asks "is everything all right?", so the parent never switches off. Sound that crosses a threshold is a much better signal for "you need to go now".
- **The goal is to be needed, not to watch.** GuardedSleep should tell you when you have to act, and otherwise leave you alone. You can talk to people undisturbed and enjoy the evening, and you are still there for your child as soon as it needs you. Link supervision (A2) makes the quiet trustworthy: silence means quiet, not a lost connection.

- **A phone camera does not see in the dark.** GuardedSleep runs on the phone you already own, and the child sleeps in a dark room. Video baby monitors use an infrared camera with an infrared light that gives a usable black-and-white picture in darkness. A normal phone camera usually filters infrared out and needs visible light, which is exactly what a sleeping child must not get. A video feature would therefore show a dark, noisy picture on most phones, or need extra hardware, which contradicts "no device to buy".

Side effects that point the same way: no camera pointed into the child's room, much less mobile data and battery than a video stream, and a smaller attack surface. They support the decision, but they are not the reason for it.

**If video comes later**, then only as an extra on an alert, never as a feed to watch: when the baby unit detects that the child is awake, the alert carries a picture next to the sound, so in a real moment of need the parent sees and hears what is happening, and the rest of the evening stays undisturbed. Whether that is worth building depends on the darkness problem above; it is an `IDEA` without a target ([backlog](../backlog.md), "platforms").

Using the camera only on the baby unit, to notice a lot of movement without sending any picture, is a separate idea that still needs evaluation ([backlog](../backlog.md), "later product ideas").

Parents who want to see their child sleep are better served by a camera monitor (see "Where the alternatives are still better").

## A. Compared with a phone call

### A1. You do not have to listen

- **Call:** you hold the phone to your ear or wear a headset all evening, or you miss the crying. At a party, a dinner or in the garden that does not work.
- **GuardedSleep:** the baby unit runs the noise detection. The parent phone stays in your pocket or on the table and reacts only when the child makes noise: vibration, screen on, full-screen alert over the lock screen, live level meter (**built**, [parent-alerts](../../openspec/specs/parent-alerts/spec.md)). The visual alert stays until the room has been quiet for 2 minutes, so a glance at the screen is enough to see that something happened (**built**). You then decide whether to listen or go and check.
- **Discreet profile:** vibration and screen only, the child's audio only when you tap Listen (**decided**, `add-discreet-alert-profile`, target alpha). Alerts on a smartwatch would complete the party use case (**idea**, backlog `parent-alerts`).

### A2. Silence is not mistaken for "all quiet"

The most important safety argument.

- **Call:** if the call drops (network change, flat battery, the messenger ends a long call, an incoming call), you hear silence -- exactly what a sleeping child sounds like. Nobody tells you.
- **GuardedSleep:** heartbeats run all the time. A lost link escalates on the parent: yellow, orange, then red with vibration, then an audible alarm that bypasses Do Not Disturb (**built**, [link-supervision](../../openspec/specs/link-supervision/spec.md)). "All quiet since {time}" is shown only while connected. After recovery the parent sees how long the child was not monitored and gets a report of noise missed during the outage (**built**, [audio-monitoring](../../openspec/specs/audio-monitoring/spec.md)).

### A3. Alerts get through a muted phone

- **Call:** a parent phone on silent or Do Not Disturb (cinema, meeting, night) means no sound at all.
- **GuardedSleep:** noise alerts play on the alarm stream and get through silent mode and Do Not Disturb (**built**, [parent-alerts](../../openspec/specs/parent-alerts/spec.md)).

### A4. The baby phone never makes a sound

- **Call:** the baby phone still rings for a second call and plays message tones, and the call is two-way: your voice, the party or the TV around you can come out of the phone next to the child.
- **GuardedSleep:** audio flows only from baby to parent. The baby unit never plays audio, vibrates or lights up (**built**, [audio-monitoring](../../openspec/specs/audio-monitoring/spec.md)). It sets a Do Not Disturb rule while monitoring and tells the parent if it is still not silent (**built**). The one planned exception is talk-back: while a parent holds the talk button, the baby unit plays their voice; it can be switched off on the baby unit (**decided**, `add-talk-back`, target alpha).

### A5. You can trust the setup before you leave the room

- **Call:** you find out that the volume was too low, the microphone was covered or the battery was empty when it is too late.
- **GuardedSleep:** a test alert runs the full alert chain with no sound on the baby side (**built**). The parent sees the baby phone's battery and charging state, and a warning if its microphone delivers only silence (**built**).

### A6. Your phone stays your phone

- **Call:** the line is busy all evening; incoming calls interrupt or end the "monitor"; the parent phone decodes audio for hours.
- **GuardedSleep:** no phone line is used. Audio is sent only while there is noise or while you listen; otherwise only small heartbeats flow, which saves mobile data and battery (**built**; a measured data estimate is an **idea**). Listen on demand, a check of 60 seconds ("+1 min" to go on, Stop to end it), and Quiet for this device, 10 minutes with "+10 min" up to 30 minutes ahead, which never silences connection warnings and ends by its time or when the child cries loudly for a minute (**decided**, `one-quiet-rule`).

### A7. Network changes do not end monitoring

- **Call:** a switch between Wi-Fi and mobile data often drops the call, and you have to call again by hand.
- **GuardedSleep:** the connection recovers by itself and is supervised while it does (**built**). LAN and internet paths are used in parallel with no manual switch (**decided**, `alpha-connection-model`).

### A8. No phone number, no account

Pairing is a QR scan between the two devices. A babysitter or grandparent needs neither your number nor a messenger account (**built**, [pairing](../../openspec/specs/pairing/spec.md)).

## B. Compared with a dedicated baby monitor

### B1. Unlimited distance over the internet

The biggest practical difference.

- **Dedicated monitor:** DECT and radio units reach a few dozen metres indoors and rarely more than a few hundred outdoors; concrete floors, a second building or a garden end it. Our Persona A compares against "the reach of a hardware monitor" and is let down by exactly this ([personas.md](personas.md)).
- **GuardedSleep:** when there is no shared local network, the phones connect over the internet, either directly or through an encrypted TURN relay on the pairing's own signaling host, with mobile data as a fully valid path (**decided**, `alpha-connection-model`). Distance stops mattering:
  - the wedding reception in the hotel hall while the child sleeps in the room two floors up;
  - the restaurant down the street, the neighbours' garden party, the allotment;
  - a holiday rental where the bedroom is in another building;
  - the child sleeps at the grandparents' house and the parents can still check from home.
- Link supervision (A2) applies on every path, so a long-distance link that degrades is reported, not silently lost.

### B2. No extra device to buy, charge, pack or forget

- **Dedicated monitor:** a parent unit you have to charge, carry and not forget at home; another device on the packing list for every trip.
- **GuardedSleep:** the parent unit is the phone you carry anyway, and the baby unit can be an old phone from the drawer (**built**, Android; web client for other devices, [web-client](../../openspec/specs/web-client/spec.md)). Nothing to buy, so trying it costs nothing.

### B3. Works the same everywhere

- **Dedicated monitor:** range and interference change with every building.
- **GuardedSleep:** at home on the local Wi-Fi, offline without internet in a holiday home or a basement flat (**decided**, `add-offline-lan`, target alpha), and over the internet anywhere else, with the same app and the same pairing.

### B4. Smarter alerts and status

Many hardware monitors show a few level LEDs and beep when out of range. GuardedSleep adds: alerts that get through silent mode and Do Not Disturb (A3), an escalation chain instead of a single beep and a report of the noise you missed during an outage (A2), the baby unit's battery on the parent screen, a microphone-silence warning and a test alert (A5), and snooze that never hides connection problems (A6) (all **built**).

### B5. Not tied to a cloud account (compared with Wi-Fi cameras)

Wi-Fi monitors that reach over the internet usually need a vendor account, a subscription or the vendor's cloud, and stop working when the vendor shuts down the service. GuardedSleep needs no account and can run with your own signaling server or fully offline (**built** for the server, **decided** for offline LAN). The software is open source, so it outlives any one company.

## Where the alternatives are still better

Honest positioning matters for trust:

- **Zero setup (call):** a call works with any two phones. GuardedSleep needs the app on both and a QR pairing once.
- **Single-purpose reliability (hardware):** a dedicated monitor is not affected by phone battery-saving, OS updates, other apps or a phone you need for something else. GuardedSleep has to prove that on the emulator gate and on real hardware before families rely on it.
- **Internet dependency at distance:** beyond the local network GuardedSleep needs mobile coverage or internet on both phones and a reachable signaling server. A radio monitor needs neither, within its range.
- **Platform reach:** the native client is Android only; iPhones use the web client until iOS (`DEFERRED`, Phase 2).
- **Talk-back and extras:** a call is full duplex; GuardedSleep plans only half-duplex push-to-talk of up to 30 s per press, which the baby unit can switch off (**decided**, `add-talk-back`, target alpha). Some monitors add a nightlight or a thermometer (**idea**).
- **Seeing the child (camera monitors, video calls):** GuardedSleep shows no picture today, by design ([why](#why-audio-only-no-video)). If watching the child sleep is what you want, a camera monitor does that.
- **Maturity:** GuardedSleep is alpha and not yet tested with real families.

## Message for the store listing and website (draft)

> Put your phone in your pocket and enjoy the evening -- in the next room or across town. GuardedSleep listens for you, only buzzes when your child makes noise, and warns you if the connection is lost, so silence really means quiet. No extra hardware, no phone line, no account, no tracking.
