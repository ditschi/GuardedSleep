# distribution Specification

## Purpose

Give GuardedSleep one identity everywhere and publish what self-hosters need, the signaling server and the web client, as reproducible multi-architecture container images. Migrated from ADR-005 (naming), ADR-008 and ADR-020 §6/§9, as built.

## Requirements

### Requirement: Product identity

The product SHALL be named "GuardedSleep – Privacy Baby Monitor" (shortened to "GuardedSleep Baby Monitor" where a store limits the title). Engineering names SHALL be `GuardedSleep`, the npm scope `@guardedsleep`, Docker images `guardedsleep-*`, and the Android application id `org.guardedsleep.app`, with `org.guardedsleep.app.alpha` for alpha builds and `org.guardedsleep.app.dev` for dev (debug) builds.

#### Scenario: Alpha build installed next to a later release

- **WHEN** an alpha build and a later release build are installed on one phone
- **THEN** they do not replace each other, because the alpha uses its own application id

#### Scenario: Dev build installed next to an alpha build

- **WHEN** a tester has the alpha release installed and installs a dev build from `main`
- **THEN** both apps stay installed with their own pairings, and the launcher shows them as two distinguishable apps

### Requirement: Container images

The project SHALL publish `guardedsleep-signaling` and `guardedsleep-web` to GHCR. Each image SHALL be built natively on amd64 and arm64 runners and merged by digest into one multi-architecture manifest, with base images pinned by digest and a health check.

#### Scenario: Raspberry Pi self-hoster

- **WHEN** a self-hoster pulls `guardedsleep-signaling` on an arm64 machine
- **THEN** the manifest provides a native arm64 image

### Requirement: Staging web image

The project SHALL publish a non-release `guardedsleep-web-staging` image for the owner's test deployment: the same web client built with Vite mode `staging` and the official-deployment flag, so that new invites carry the project server. It SHALL be built like the release images, published only from `main` and manual runs (`:dev`, `:edge`, `:sha-<short>`), never for pull requests and never on a release tag, and SHALL NOT enable loopback mailboxes.

#### Scenario: Staging image and release tag

- **WHEN** a maintainer pushes the tag `web-v0.1.0` and later a commit lands on `main`
- **THEN** no `guardedsleep-web-staging` image is published for the tag, and the commit publishes it as `:dev`, `:edge` and `:sha-<short>`

### Requirement: Image tags

A push to `main` SHALL publish `:dev` and `:sha-<short>`. A release tag (`signaling-server-v*` for signaling, `web-v*` for the web image built from `apps/web`) SHALL publish `:latest`, `:vX.Y.Z` and `:vX.Y`. Pull requests SHALL only build, with a read-only token and no registry login or push.

#### Scenario: Pull request from a fork

- **WHEN** a pull request changes the signaling Dockerfile
- **THEN** both architectures are built without pushing any image

#### Scenario: Web release tag

- **WHEN** a maintainer pushes the tag `web-v0.1.0`
- **THEN** the web image is published as `:latest`, `:v0.1.0` and `:v0.1`, and a `mobile-v*` tag publishes nothing

### Requirement: Self-hosting stacks

The repository SHALL provide Compose stacks to run web and signaling together: built from source, from the GHCR images without a clone, and behind an existing Traefik with the app at `/` and signaling at `/signaling`.

#### Scenario: Self-hosting without cloning

- **WHEN** an operator downloads only the GHCR Compose file and its example environment
- **THEN** they can start web and signaling from the published images

### Requirement: No test hooks in release builds

Release APKs SHALL NOT contain the debug launch activity, the audio-injection receiver or its intent action, and debug-only test hooks (autostart and configuration extras, PoC logs) SHALL exist only in debug builds. An inspection of the release APK SHALL fail the build otherwise.

#### Scenario: Injection receiver left in a release build

- **WHEN** the release APK's manifest or dex still contains the audio-injection receiver
- **THEN** the release-surface check fails

### Requirement: Core size budget

The stripped Rust core library SHALL add at most 15 MB to the APK, summed over every packaged ABI.

#### Scenario: Core grows past the budget

- **WHEN** a change makes the packaged core libraries larger than 15 MB in total
- **THEN** the size check fails

### Requirement: Hardened signaling image

The signaling image SHALL run as a non-root user on a distroless base with a read-only root filesystem.

#### Scenario: Container compromise

- **WHEN** the server process is compromised
- **THEN** it cannot write to the image's file system or find a shell

### Requirement: Derived Android version code

The Android `versionCode` of release builds SHALL be derived from `versionName` in `version.properties` and SHALL NOT be edited by hand.

#### Scenario: New alpha build

- **WHEN** `versionName` changes from `0.1.0-alpha.1` to `0.1.0-alpha.2`
- **THEN** the build computes a higher `versionCode` without a manual edit

#### Scenario: Version name outside the supported form

- **WHEN** `versionName` is `1.0.0-snapshot`
- **THEN** the build fails

### Requirement: Version code format

The `versionCode` SHALL be `major*10_000_000 + minor*100_000 + patch*1_000 + stage*100 + n` with stage alpha=1, beta=2, rc=3 and release=9, from a `versionName` of `MAJOR.MINOR.PATCH[-(alpha|beta|rc).N]` with minor, patch and N at most 99 and major at most 209.

#### Scenario: Pre-release orders below release

- **WHEN** `0.1.0-rc.99` and `0.1.0` are compared
- **THEN** the release has the higher `versionCode`

### Requirement: Shrunk release build

The Android release build SHALL be minified and resource-shrunk with R8, and the keep rules a library needs SHALL live in that module's `consumer-rules.pro`.

#### Scenario: Release APK built

- **WHEN** `:app:assembleRelease` runs
- **THEN** R8 shrinks the dex and resources, and the release-surface and core-size checks still pass

### Requirement: Release permission allow-list

The release-surface check SHALL compare the permissions of the release APK with an allow-list file and fail on any permission not listed.

#### Scenario: Unexpected permission in release build

- **WHEN** a dependency adds a permission that is not in the allow-list
- **THEN** the release-surface check fails

### Requirement: Adaptive launcher icon

The Android app SHALL declare an adaptive launcher icon with background, foreground and monochrome layers as `android:icon` and `android:roundIcon`.

#### Scenario: Icon in the APK

- **WHEN** `aapt2 dump badging` reads a built APK
- **THEN** it names a launcher icon resource for the application

### Requirement: Compressed native libraries

The Android app SHALL package its native libraries compressed, and the published dev APK SHALL contain only the `arm64-v8a` libraries.

#### Scenario: Dev APK published

- **WHEN** the `dev-apk` job publishes the gate-tested APK
- **THEN** the APK holds no `lib/x86_64/` entries and still verifies with `apksigner`

### Requirement: Brand app icon

The Android launcher icon and the web favicon and PWA icons SHALL show the GuardedSleep night-crescent mark (a sage crescent with a warm cream breath wave, separated by a dark gap) on the night tile, derived from one vector master in the repository.

#### Scenario: Circular launcher mask

- **WHEN** the app is installed on a launcher that masks icons to a circle
- **THEN** the whole mark, including both ends of the wave, is visible and not clipped

#### Scenario: Dark home screen at night

- **WHEN** a parent opens a dark home screen at night
- **THEN** the GuardedSleep icon shows a dark tile with the crescent and the warm wave, not a bright light tile

#### Scenario: Themed icons enabled

- **WHEN** the user turns on themed icons on Android 13 or later
- **THEN** the launcher shows the crescent and the wave in the system's single colour, separated by a visible gap

#### Scenario: Same mark on web and Android

- **WHEN** a tester installs the PWA and the Android app on one device
- **THEN** both home-screen icons show the same mark on the same night tile

#### Scenario: Browser tab at 16 px

- **WHEN** the web client is open in a browser tab that shows a 16 px favicon
- **THEN** the tab shows the crescent alone, and larger icons show the full mark

#### Scenario: Master changed

- **WHEN** the vector master is changed
- **THEN** the next web build produces PWA icons from it without a manual step, and `just lint` fails until the Android icon layers match it again

### Requirement: Dev repository job isolation

The job that builds the dev F-Droid repository SHALL NOT have access to the dev APK signing key or a token that can write to the repository or its releases, and SHALL install its tools only from hash-pinned packages.

#### Scenario: Compromised repository tool

- **WHEN** a dependency of the repository tool is compromised
- **THEN** it cannot sign an APK with the dev APK key or change the `android-dev` pre-release, because neither that key nor a write token is present in that job, and an installed dev build rejects any update signed with another key

### Requirement: Commit-derived dev version

Dev builds SHALL derive their version from the committer time and hash of the commit they are built from: `versionName` SHALL be the base `versionName` plus `dev.<UTC committer time as YYYYMMDDHHMMSS>` as a SemVer pre-release part and `+<sha8>` as build metadata, and `versionCode` SHALL be the seconds from 2026-01-01T00:00:00Z to the committer time. The same commit SHALL always produce the same dev version.

#### Scenario: Later commit on main

- **WHEN** a commit merged to `main` at 2026-11-19 14:30:12 UTC follows one merged at 2026-11-18 09:00:00 UTC
- **THEN** its dev build has the higher `versionCode`, and its `versionName` is `0.1.0-alpha.1.dev.20261119143012+<sha8>` for the base `0.1.0-alpha.1`

#### Scenario: Old branch rebased onto main

- **WHEN** a commit authored a week ago is rebased and merged onto `main` today
- **THEN** its dev `versionCode` is computed from today's committer time and is higher than the previous dev build's, so F-Droid clients offer it as an update

#### Scenario: Build without commit information

- **WHEN** a dev build runs without commit information, for example from an IDE
- **THEN** it gets `versionCode` 1 and a `versionName` that says the commit is unknown

#### Scenario: Release build unaffected

- **WHEN** the release build is assembled from the same commit
- **THEN** its `versionName` and `versionCode` follow `version.properties` and the version code format, without the dev part

### Requirement: Dev F-Droid repository

Every dev build published from `main` SHALL also be published to an F-Droid repository at `https://ditschi.github.io/GuardedSleep/fdroid/dev/repo`, whose index is signed with a key used for nothing else. The repository SHALL list only the dev application id, keep the three most recent dev builds with one entry per `versionCode`, and mark the app as an unreviewed test build. Its URL, index key and application id SHALL NOT be reused for any release channel.

#### Scenario: Tester updates with Neo Store

- **WHEN** a tester has added the dev repository to Neo Store and a new commit on `main` passes the emulator gate
- **THEN** Neo Store offers the new dev build as an update, and installing it keeps the pairing

#### Scenario: Release channel added later

- **WHEN** the project later publishes releases through IzzyOnDroid or an own stable F-Droid repository
- **THEN** a tester can keep the dev repository and the release source side by side, and neither offers its app as an update of the other

#### Scenario: Same commit published twice

- **WHEN** the dev build of a commit is published again by a re-run or a manual dispatch
- **THEN** the repository lists that `versionCode` once, next to the two older builds

#### Scenario: Repository key missing

- **WHEN** the dev repository key secret is not set in the `dev-repo` environment
- **THEN** the repository job fails with a message naming the missing secret, the published repository is not replaced by an unsigned one, and the `android-dev` pre-release is still updated

### Requirement: Dev pre-release title

The rolling `android-dev` pre-release SHALL be titled with the full dev `versionName` of the build it holds.

#### Scenario: New dev build published

- **WHEN** a new dev build replaces the asset of `android-dev`
- **THEN** the release title changes to the new `versionName`

### Requirement: Dev build launcher identity

Dev builds SHALL show a launcher label and icon that set them apart from alpha and release builds, also when the launcher shows themed icons.

#### Scenario: Dev build next to alpha in the launcher

- **WHEN** a dev build and an alpha build are installed
- **THEN** the launcher label and icon of the dev build differ from the alpha build

#### Scenario: Themed launcher icons

- **WHEN** the launcher shows themed icons
- **THEN** the dev build's icon still differs from the alpha and release icons

### Requirement: Dev repository app icon

The dev F-Droid repository SHALL list the dev app with the dev launcher icon (the mark with the DEV pill, `docs/brand/logo-dev.svg`) as a PNG of at least 512 × 512 pixels.

#### Scenario: Tester opens the dev app in an F-Droid client

- **WHEN** a tester opens "GuardedSleep Dev" in Neo Store or F-Droid
- **THEN** the listing shows the dev launcher icon with the DEV pill, not a placeholder

### Requirement: Dev build changelog

Every dev build in the dev F-Droid repository SHALL carry an English "What's new" text of at most 500 characters: one line `- <subject>` per commit of type `feat`, `fix`, `perf` or `security` since the previous listed build, newest first, then a link to all changes of that range. The previous build SHALL come from the signature-verified live index, and a build SHALL keep its text when later builds are added.

#### Scenario: User-facing and internal commits since the last build

- **WHEN** the dev build of commit `93095dcd` follows the listed build of `bf2d24d0`, and the commits in between are `feat(parent-alerts): rework noise alerting (presets, pause, alert sequence) (#152)` and `ci: bump actions/checkout`
- **THEN** its "What's new" text is the line `- feat(parent-alerts): rework noise alerting (presets, pause, alert sequence) (#152)` followed by `All changes: https://github.com/ditschi/GuardedSleep/compare/bf2d24d0...93095dcd`, without the `ci` commit

#### Scenario: Only internal commits since the last build

- **WHEN** every commit since the previous listed build is of type `ci`, `test`, `docs`, `build`, `chore`, `refactor` or `style`
- **THEN** the text is `No user-facing changes (build, tests, docs).` followed by the link to all changes

#### Scenario: More changes than fit

- **WHEN** the user-facing subjects since the previous build exceed the 500 characters
- **THEN** the text keeps the newest subjects that fit, adds `- and <n> more`, and still ends with the link to all changes

#### Scenario: No verified previous build

- **WHEN** the repository starts fresh, or the previous build's commit is not in the history of the new one
- **THEN** the text is `Changes: https://github.com/ditschi/GuardedSleep/commits/<sha8>` for the new build's commit

#### Scenario: Older builds keep their text

- **WHEN** a new dev build is added and the two previous builds stay listed
- **THEN** each previous build still shows the "What's new" text it was published with, taken from the verified live index

### Requirement: Role notification icons

The Android app's notifications SHALL use GuardedSleep small icons instead of system icons: a crescent while the device runs as the baby device, and a crescent with listening bars while it runs as the parent device, alerts included. Each SHALL be a single-colour silhouette that stays legible at 24 dp.

#### Scenario: Baby device monitoring

- **WHEN** a device runs as the baby device and its monitoring notification is shown
- **THEN** the status bar shows the GuardedSleep crescent, not a microphone or alarm-clock system icon

#### Scenario: Alert on the parent device

- **WHEN** the parent device raises a noise or link-loss alert at night
- **THEN** the alert notification's small icon is the parent glyph (crescent with listening bars), so the parent recognises the app in the notification shade

### Requirement: Android adaptive launcher icon

The Android icon SHALL be an adaptive icon whose mark lies entirely inside the adaptive-icon safe zone, and SHALL provide a monochrome layer for themed icons in which wave and crescent stay separated.

#### Scenario: Adaptive icon layers

- **WHEN** the Android launcher icon is built
- **THEN** it is an adaptive icon whose mark lies entirely inside the safe zone, with a monochrome layer in which wave and crescent stay separated

### Requirement: Favicon and generated icons

At 16 px the favicon SHALL show the crescent alone. Raster icons SHALL be produced from the master by the build, and the Android vector layers SHALL be checked against the master.

#### Scenario: Icons generated from the master

- **WHEN** the web build runs
- **THEN** the favicon shows the crescent alone at 16 px, the raster icons are produced from the master, and the Android vector layers are checked against it
