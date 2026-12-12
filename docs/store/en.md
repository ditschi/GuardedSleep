# Store texts (English)

Plain Markdown for the store consoles and the GitHub release page (add-android-release D5). These are not UI copy, so
`locales/` does not hold them. Canonical product name: **GuardedSleep – Privacy Baby Monitor**
([vision](../concept/vision.md#app-name-and-store-discovery-aso)). Translations are AI-generated like the app copy and
are not part of the alpha.

## Google Play (`org.guardedsleep.app`)

**Title** (30 characters at most; Play's limit): `GuardedSleep` (the store name; "GuardedSleep – Privacy Baby Monitor" and "GuardedSleep Baby Monitor" stay in the description for search)

**Short description** (80 characters at most):
`Privacy-first, encrypted, open-source baby monitor. Audio only, no cloud.`

**Full description:**

GuardedSleep – Privacy Baby Monitor turns two phones into an encrypted baby monitor. One phone listens in the
nursery, the other alerts you when your baby needs you. It is a baby monitor that keeps your family's audio to
yourselves: open source, no account, no ads, no trackers.

- **Audio only.** Never a continuous picture; it tells you when to act instead of keeping you watching.
- **Private by design.** Audio travels directly between your two devices, encrypted. You pair the devices in person with a QR code.
- **Works on your home network.** Local-only mode keeps everything inside your own Wi-Fi.
- **Alerts you can trust.** The parent phone raises an alarm when the baby device stops reporting or the link is lost.
- **Open source** (AGPL-3.0-or-later): read and verify the code.

This version is part of a test programme: it is not public yet. Please report problems privately through the feedback
channel named in your invitation, or on the project page.

GuardedSleep is an extra pair of ears, not a medical device. It makes no health claims and does not replace
supervision or safe-sleep practice.

## Searchable terms

baby monitor, privacy, encrypted, open source, no cloud, nursery, audio monitor, local network, no ads, no tracking

## Where to get it

- **Google Play closed test** (the test programme): testers join through an invitation link; the listing is not public
  until Play grants production access.
- **GitHub Releases:** the signed APK with its SHA-256, for phones without Google Play.
- **F-Droid clients via our own F-Droid repository; F-Droid main repository later.** (Use exactly this wording; make no promise of the
  F-Droid main repository, see AGENTS.md section 9.)

## Release page footer (GitHub Releases)

SHA-256 of the APK is in the notes and in the `.sha256` asset: `sha256sum -c guardedsleep-release.apk.sha256`.
