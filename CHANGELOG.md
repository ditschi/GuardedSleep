# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

First test version of GuardedSleep for Android. It turns two phones into a baby monitor: one phone listens in the
nursery (baby unit), the other alerts you (parent device). GuardedSleep is an extra pair of ears, not a medical device,
and does not replace supervision.

### Added

- **Alerts for crying:** the parent device alerts when the nursery gets loud, also for short cries with pauses. You set
  the sensitivity, the alert sequence and the volume.
- **Alarm when monitoring fails:** the parent device raises an alarm when the connection is lost or the baby unit stops
  reporting, and warns about a low battery on the baby unit.
- **Listen and talk:** listen to the nursery for a limited time, and hold a button to talk to your child.
- **Quiet and "With the child":** silence noise alerts for a while or while somebody is with the child. Connection
  alarms stay on.
- **Two parent devices at once:** each has its own pairing and its own sensitivity. You can invite, name and remove
  parent devices.
- **Private by design:** pairing by QR code, encrypted audio, no account, no ads, no tracking and no recordings. If a
  direct connection is not possible, the encrypted audio passes through a relay that cannot listen in.
- **Works at home without internet:** both phones find each other on the same Wi-Fi.
- **Lock screen:** the running monitor shows over the lock screen, without names.
- **Smart home (optional, off by default):** the parent device can send copies of alerts, never audio, to your own MQTT
  broker or webhook.
- **Browser client:** a computer can be the baby unit or the parent device.
- **20 languages:** all except English are translated by AI.

### Known limits

- Audio only, no video.
- Android 8 or later; there is no iPhone app. An iPhone can only use the browser client.
- This is a test version. Keep a second way to check on your child, and test the alarm in your home before you rely
  on it.
