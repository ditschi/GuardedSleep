# Spec Delta

## MODIFIED Requirements

### Requirement: Product identity

The product SHALL be named "GuardedSleep – Privacy Baby Monitor" (Play store name "GuardedSleep"). Every release build, including Play testing tracks, SHALL use the Android application id `org.guardedsleep.app`; dev (debug) builds SHALL use `org.guardedsleep.app.dev`; no separate alpha id SHALL exist. Other engineering names: `GuardedSleep`, npm scope `@guardedsleep`, Docker images `guardedsleep-*`.

#### Scenario: Alpha build installed next to a later release

- **WHEN** an alpha build from the Play closed testing track is installed and the same app later reaches production
- **THEN** they are one app under `org.guardedsleep.app` and the later release updates the alpha in place, because no separate alpha application id exists

#### Scenario: Dev build installed next to an alpha build

- **WHEN** a tester has the alpha release installed and installs a dev build from `main`
- **THEN** both apps stay installed with their own pairings, and the launcher shows them as two distinguishable apps

## ADDED Requirements

### Requirement: Android release tags

At alpha, an Android release SHALL be made by pushing a manual `android-v<version>` tag, which builds, signs and publishes that version from the protected release environment. The tag version SHALL equal `versionName` in `apps/android/version.properties`, and the tagged commit SHALL have a green strict emulator gate run that includes the AC-12 UI journey.

#### Scenario: Alpha release

- **WHEN** the owner pushes `android-v0.1.0-alpha.2` on a commit whose `versionName` is `0.1.0-alpha.2` and whose strict gate run with the UI journey is green
- **THEN** the release workflow builds and signs that version and publishes it to the alpha channels

#### Scenario: Tag does not match the version name

- **WHEN** the owner pushes `android-v0.1.0-alpha.3` while `versionName` is `0.1.0-alpha.2`
- **THEN** the release workflow fails before it builds anything and names both versions

#### Scenario: Tag is not an Android version tag

- **WHEN** the tag check receives a tag that is not `android-v<semver>`
- **THEN** the release workflow fails before it builds anything and names the expected tag form

#### Scenario: No green gate run on the tagged commit

- **WHEN** the tagged commit has no successful strict gate run with the UI journey
- **THEN** the release workflow fails before signing and says how to dispatch the gate

### Requirement: Release signing keys

The Play upload key SHALL live only in the protected release environment, and only the signing job SHALL read it; the build job holds no key. The app signing (main) key SHALL be generated offline, SHALL never be stored in CI, SHALL be imported into Play App Signing, SHALL also sign the GitHub APK and any later build of the own F-Droid release repository, and SHALL have a written rotation-lineage plan. Every channel SHALL ship the same application id with the same signing certificate.

#### Scenario: CI compromise

- **WHEN** an attacker gains access to CI secrets
- **THEN** they can neither sign a direct-distribution APK nor a build that updates an installed app, because they hold only the replaceable upload key

#### Scenario: Update across channels

- **WHEN** a user installed the GitHub APK and later receives the Play build of a newer version
- **THEN** the update installs over it with the pairing intact, because both carry the same certificate

#### Scenario: Compromised build step

- **WHEN** a dependency runs code during the release build
- **THEN** that job has no signing key or Play credential to read

### Requirement: Alpha channels

Alpha builds SHALL be published to a Google Play closed testing track under `org.guardedsleep.app` (testers join through a Google Group opt-in link; open testing is not used) and as an APK on GitHub Releases, with its SHA-256. Store texts SHALL describe F-Droid availability only as "F-Droid clients via our own F-Droid repository; F-Droid main repository later".

#### Scenario: Tester without Play

- **WHEN** a tester cannot use Google Play
- **THEN** they can install the signed APK from GitHub Releases and compare its SHA-256

#### Scenario: Play closed test listing

- **WHEN** a person who has not joined the closed test searches the Play store
- **THEN** the app is not listed, and the project website points testers to the opt-in link

#### Scenario: Play not set up yet

- **WHEN** the repository variable `GS_PLAY_ENABLED` is not `true`
- **THEN** the release still publishes the GitHub Releases APK, and the run summary states that the Play upload was not done

### Requirement: Beta entry

The project SHALL stay in the alpha phase until all of these hold: the alpha exit items are done (security review, threat model, `SECURITY.md`, hardware rounds); a 14-day Play closed test ran without a security incident; release builds use the offline main key; and they are published as GitHub APKs and in an own F-Droid repository on GitHub Pages. User-facing texts SHALL call the Play closed test the "test programme" and SHALL NOT call it beta.

#### Scenario: Closed test running, exit items open

- **WHEN** the closed test has run 14 days but the security review is not done
- **THEN** the version stays `0.1.0-alpha.N` and no text calls the phase beta

#### Scenario: All four conditions met

- **WHEN** the exit items are done, the 14-day closed test had no security incident, the release is signed with the offline main key and is published as a GitHub release APK and in the own F-Droid release repository
- **THEN** the next release may use a `-beta.N` version

### Requirement: Release APK assertions

The release-APK inspection SHALL also fail on tracker classes, a missing backup exclusion, and `debuggable=true`, and SHALL read permissions from the `<uses-permission>` elements of the merged manifest rather than from every permission-shaped string.

#### Scenario: Dependency brings a tracker

- **WHEN** a dependency adds a class from a listed tracker package
- **THEN** the release-APK inspection fails and names the package

#### Scenario: Debuggable release

- **WHEN** the release manifest sets `android:debuggable="true"`
- **THEN** the release-APK inspection fails

#### Scenario: Backup not excluded

- **WHEN** the release manifest allows backup without excluding the pairing data
- **THEN** the release-APK inspection fails

#### Scenario: Protection attribute is not a requested permission

- **WHEN** a receiver is guarded by `android:permission="android.permission.DUMP"`
- **THEN** the inspection does not treat `DUMP` as a requested permission
