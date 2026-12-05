# Accessories: sensor mats, wearables and radar

> STATUS: IDEA -- market research and options (owner request, 2026-12-05). Reference only; nothing here is decided. Backlog items: [backlog](../backlog.md), "later product ideas".

## Question

Families also use other monitoring products: movement mats under the mattress, clips and socks worn by the child, radar or camera systems. Many have a short range of their own. Could the baby unit, which already sits next to the child, connect to such an accessory over Bluetooth or Wi-Fi, take its alarms in, and forward them to the parent over the GuardedSleep link, so the accessory reaches as far as the internet does?

## Market overview

Research of 2026-12-05, one web search round per product group. Prices and ranges are indicative; "?" means not found.

| Product                         | Type                        | Detects                                       | Connection (stated range)                                  | Alarm without app or cloud      | Open interface                                     |
| ------------------------------- | --------------------------- | --------------------------------------------- | ---------------------------------------------------------- | ------------------------------- | -------------------------------------------------- |
| Angelcare AC417 / AC517 / AC527 | Mat under the mattress      | No movement for 20 s                          | Proprietary radio to its own parent unit (AC517: 250 m in) | Yes, standalone                 | None                                               |
| Babysense 7                     | Mat under the mattress      | No movement for 20 s, too few micro-movements | Wired to its own unit                                      | Yes                             | None                                               |
| Jablotron Nanny BM-02           | Mat under the mattress      | Breathing movement                            | Wired control unit                                         | Yes                             | None                                               |
| Snuza Hero / Hero SE            | Clip on the nappy           | Abdominal movement                            | None, alarms on the clip                                   | Yes                             | None                                               |
| Snuza Pico                      | Clip on the nappy           | Movement, skin temperature, rollover          | BLE to the vendor app (about 9 m indoors)                  | Local alarm yes                 | None found                                         |
| Owlet Dream Sock                | Sock (pulse oximetry)       | Pulse rate, SpO2                              | BLE to its base (about 9 m), base to the Owlet cloud       | Base alarms yes; remote = cloud | Cloud API only (community Home Assistant plug-ins) |
| Sense-U Smart Sock / Pro Baby   | Wearable                    | Heart rate, movement, rollover                | BLE to the vendor app (about 15 m open space)              | Partly                          | None found                                         |
| MonBaby Smart Button            | Clip                        | Movement, rollover                            | BLE to the vendor app                                      | ?                               | None found                                         |
| Masimo Stork                    | Camera plus sensor boot     | SpO2, pulse, skin temperature                 | Wi-Fi and Bluetooth, app                                   | ?                               | None found                                         |
| Nanit Pro + Breathing Wear      | Camera, patterned band      | Breathing motion by computer vision           | Wi-Fi to the cloud                                         | No                              | Reverse-engineered cloud API (community)           |
| Miku Pro                        | Camera with radar           | Breathing, sleep                              | Wi-Fi to the cloud                                         | No                              | None found                                         |
| Cubo Ai                         | Camera                      | Covered face, rollover, crying                | Wi-Fi to the cloud                                         | No                              | None found                                         |
| SNOO                            | Smart bassinet              | Keeps the child on its back                   | Wi-Fi to the app, works offline                            | Not an alarm device             | None found                                         |
| Seeed MR60BHA2 (DIY)            | 60 GHz radar kit with ESP32 | Breathing, heartbeat, presence (about 1.5 m)  | Wi-Fi, ESPHome to Home Assistant                           | Yours                           | Yes: ESPHome, configurable                         |

Sources: [Angelcare AC417 review](https://motherandbaby.com/reviews/baby-monitors/angelcare-ac417-video-wireless-movement-and-sound-monitor), [Babysense 7 guide](https://oricom.com.au/wp-content/uploads/2022/08/Babysense7-User-Guide-16102020.pdf), [movement monitor roundup](https://www.babygearlab.com/topics/health-safety/best-movement-monitor), [Snuza Hero SE](https://babygearlab.com/reviews/health-safety/movement-monitor/snuza-hero-se), [Snuza Pico](https://www.babybargains.com/smart-baby-monitor-snuza/), [Owlet Dream Sock](https://support.owletcare.com/hc/en-us/articles/22580462114445-Dream-with-Health-Notifications-Dream-Sock-Overview), [Owlet FDA De Novo DEN220091](https://www.accessdata.fda.gov/cdrh_docs/reviews/DEN220091.pdf), [Sense-U connectivity](https://sense-u.zendesk.com/hc/en-us/articles/13509999433231-Pro-Baby-Connection-Tips-to-Improve-Connectivity), [Masimo Stork](https://www.medtechdive.com/news/masimo-stork-baby-monitor-fda-OTC/715310/), [Nanit Breathing Wear](https://www.nanit.com/products/breathing-band), [Miku Pro](https://reviewed.com/baby-monitors/content/miku-pro-smart-wi-fi-baby-monitor-review), [SNOO De Novo](https://aasm.org/snoo-smart-sleeper-granted-fda-de-novo-approval/), [ESPHome MR60BHA2](https://esphome.io/components/seeed_mr60bha2/).

Not researched yet: Bebcare, Philips Avent sensor models, Aqara FP2 and LD2410 (presence radar, breathing unverified).

### Findings

- **No commercial accessory has an open, local interface.** They are either sealed standalone alarms (wired or proprietary radio) or a vendor app plus cloud. Community projects for Owlet and Nanit go through the vendor cloud.
- **The range problem is real.** BLE wearables reach about 9-15 m to their base or phone; mats with a radio parent unit reach further but end at the building, like any DECT monitor.
- **Almost all of them alarm locally with sound.** Mats, clips and the Owlet base beep next to the child when they trigger.
- **No standard fits.** The Bluetooth health profiles have no infant breathing profile; Matter has no breathing or sleep sensor device type (occupancy is the closest, [CSA device types](https://csa-iot.org/all-solutions/matter/device-types/)).
- **DIY radar is open.** ESPHome radar kits run on an ESP32 that the user controls.

## Options

### A. Acoustic bridge: hear the accessory's alarm

The baby unit's microphone already hears the accessory beep, so a beeping mat already triggers a GuardedSleep noise alert today. A next step would recognise the alarm tone (a narrow-band, periodic beep is easy to tell from crying) and raise it as a separate, more urgent alert ("accessory alarm") instead of an ordinary noise alert.

- Pros: works with every accessory that beeps, no pairing, no vendor interface, no reverse engineering, no extra permission; fits the sans-IO core (a detector next to the noise gate); the accessory stays the certified device and GuardedSleep only carries its alarm further.
- Cons: tones differ per product (needs a small catalogue or a learn-this-tone step); the accessory must be loud enough at the phone; the wording rule of 2026-12-04 (the app names no cause) needs an explicit exception for "your accessory is alarming".
- Recommendation: the most promising first step; measure tone detection with recordings of a few devices, possibly next to `spike-sound-classification`.

### B. Generic local alarm input for open sensors

The baby unit accepts alarm and status events from a sensor on the same network or over BLE, for example an ESPHome radar (MR60BHA2) or an ESP32 under-mattress sensor. The core treats them as one more alarm source and forwards them through the sealed link.

- Pros: open, local, no cloud; covers DIY and future open products; can also carry "sensor offline" so a lost sensor is reported, not silent.
- Cons: a new listening surface on the baby unit (must follow the LAN listener rules of AGENTS.md §7.8: bind only while a session runs, authenticate the sensor, validate every message); a small audience (people who build sensors); every sensor kind needs a small adapter.
- Recommendation: second step, with one reference sensor (ESPHome radar) and a pairing step for the sensor.

### C. BLE wearables by reverse engineering

Connect the baby unit directly to a BLE clip or sock (Snuza Pico, Sense-U, MonBaby) and read its alarm.

- Pros: solves exactly the range problem of these products.
- Cons: no public protocol, so a firmware update can break it at any time; possible conflicts with vendor terms; unknown BLE security; the vendor app may fight over the connection; Android needs the foreground service (the baby unit already runs one) and is exposed to OEM battery killers ([Android BLE background](https://developer.android.com/develop/connectivity/bluetooth/ble/background)).
- Recommendation: only as a time-boxed spike for one device, if A and B prove insufficient.

### D. Vendor cloud integrations

Read alarms from the Owlet, Nanit or Miku cloud.

- Cons: puts a third-party cloud into the alert path, which AGENTS.md §7.1 forbids; account credentials of another service in our app.
- Recommendation: not an option (backlog: `REJECTED`).

### E. Wait for a standard

Watch Matter and the Bluetooth SIG for a sleep or breathing sensor type. No action now.

## Cross-cutting points

- **Not a medical device.** The AAP advises against home cardiorespiratory monitors as a way to reduce SIDS risk and warns of false security ([AAP 2022](https://www.aap.org/en/news-room/news-releases/aap/2022/american-academy-of-pediatrics-updates-safe-sleep-recommendations-back-is-best)); the Owlet clearance covers pulse oximetry notices only. Forwarding an accessory alarm puts GuardedSleep into that chain. Any of A-C needs a clear "supplementary, not a medical device" position decided by the owner (and a legal check, including CE MDR, which was not researched).
- **Safety logic stays in the core.** An accessory alarm is one more input to the core; escalation, link supervision and the parent alert reuse what exists. Platform code only delivers the event.
- **A lost accessory must not look like quiet.** Like `mic_silent`, a sensor that stops reporting should become a visible warning.
- **False alarms.** Mats can miss the child when other vibrations mask it and need a rigid base; no published false-alarm rates were found. Hardware tests would be needed.
