# project-website Specification

## Purpose

The public GuardedSleep project website on GitHub Pages: an honest pitch, docs and an FAQ. It gives testers a one-step path to the dev build and serves the dev F-Droid repository from the same deploy. The site itself makes no third-party requests.

## Requirements

### Requirement: Site address

The project website SHALL be served at `https://ditschi.github.io/GuardedSleep/`, without a custom domain.

#### Scenario: Visitor opens the project address

- **WHEN** a visitor opens `https://ditschi.github.io/GuardedSleep/`
- **THEN** the English landing page of the project website loads

### Requirement: One Pages deploy with the dev F-Droid repository

Every GitHub Pages deploy SHALL contain both the project website and the dev F-Droid repository at `/fdroid/dev/repo`. A deploy of either one SHALL NOT remove or change the other. A site-only change SHALL deploy without the Android build, and no deploy SHALL happen without the dev repository. Until `add-offline-lan` is archived, a deploy MAY carry the dev repository alone (see "Local Wi-Fi described as built"); a deploy SHALL NEVER carry the site without the repository.

#### Scenario: Site deploy keeps the dev repository

- **WHEN** a site change is deployed to GitHub Pages
- **THEN** `https://ditschi.github.io/GuardedSleep/fdroid/dev/repo/index-v1.jar` serves the same signed index as before the deploy, and a tester who added the dev repository notices no change

#### Scenario: Site-only change deploys without the Android pipeline

- **WHEN** a push to `main` changes only `apps/site/src/content/docs/en/faq.mdx`
- **THEN** the site is redeployed within one workflow run, without the Android build or the emulator gate, and the deploy carries the dev repository from the latest successful `android-native` run on `main`

#### Scenario: New dev build deploys with the current site

- **WHEN** a new dev build passes the emulator gate on `main`
- **THEN** the next deploy carries the new F-Droid index and the current site, and the site is not replaced by the repository alone

#### Scenario: No dev repository artifact available

- **WHEN** no successful `android-native` repository artifact is available, for example because it expired after 90 days
- **THEN** the deploy fails with a message naming the missing artifact, nothing is deployed, and the live site stays as it was

### Requirement: Direct dev build download

The landing page SHALL offer a direct download of the dev APK from its hero and from its "Try it today" section.

#### Scenario: Tester downloads from the hero

- **WHEN** a visitor activates the download button in the hero or in "Try it today"
- **THEN** the browser requests `https://github.com/ditschi/GuardedSleep/releases/download/android-dev/guardedsleep-dev.apk`

#### Scenario: Tester reads the download caption

- **WHEN** a visitor reads the caption next to the download button
- **THEN** it says the APK is an unreviewed test build from `main`, for arm64 only, with its own app id next to a later release

### Requirement: F-Droid onboarding section

"Try it today" SHALL contain a collapsed section that opens to show the dev repository URL, its fingerprint, a tappable `fdroidrepos://` link, a QR code of that link and a short description of the repository.

#### Scenario: Tester opens the F-Droid section

- **WHEN** a visitor expands "Add the F-Droid repository"
- **THEN** the section shows `https://ditschi.github.io/GuardedSleep/fdroid/dev/repo`, the fingerprint `B923BF7A8ABEFF37A1A797BE22ECD38124FC511F1026CF869BA38D64072720AE`, the link `fdroidrepos://ditschi.github.io/GuardedSleep/fdroid/dev/repo?fingerprint=B923BF7A8ABEFF37A1A797BE22ECD38124FC511F1026CF869BA38D64072720AE`, a QR code of that link and a short description

#### Scenario: QR code matches the repository link

- **WHEN** the rendered QR code in the F-Droid section is decoded
- **THEN** it equals the `fdroidrepos://` link shown next to it, byte for byte

### Requirement: Two-device install wording

The site SHALL tell visitors to install GuardedSleep on two devices, one as the baby device and one as the parent device, and SHALL NOT tell them to install it twice.

#### Scenario: Visitor reads the install steps

- **WHEN** a visitor reads the install steps on the landing page, the docs or the FAQ
- **THEN** the steps say to install on two devices, one baby device and one parent device, and no page says "install twice"

### Requirement: Release-channel links

Once the first release APK ships, every download target, store step, QR code and docs link that names the dev build SHALL point at the release channel, and the dev build SHALL remain only as a marked tester option.

#### Scenario: First release published

- **WHEN** the first release APK is published
- **THEN** the "Try it" download, the F-Droid/IzzyOnDroid steps with their QR code and the docs install links point at the release channel, and the dev build appears only as a marked option for testers

### Requirement: Download targets in one place

Every APK URL, F-Droid repository link and QR target on the site SHALL come from one source, so that changing it once changes every page.

#### Scenario: Download URL changed in one place

- **WHEN** the APK URL is changed in the site's download data
- **THEN** the hero button, the "Try it today" button and the docs install page all use the new URL, and no page contains a download URL from anywhere else

### Requirement: Rendered repository documents

The site SHALL render `README.md`, `docs/concept/why-guardedsleep.md`, `docs/concept/vision.md` and `docs/concept/personas.md` from the repository as site subpages at build time, so that each deploy shows the current text.

#### Scenario: Vision edited in the repository

- **WHEN** `docs/concept/vision.md` changes on `main` and the site is deployed
- **THEN** the vision subpage shows the changed text, and the site holds no hand-made copy of the document

#### Scenario: Link between rendered documents

- **WHEN** a rendered document links to another rendered document, such as `vision.md` to `personas.md`, or to another repository file
- **THEN** the first link leads to the site subpage, and the second leads to `https://github.com/ditschi/GuardedSleep/blob/main/…`

#### Scenario: Rendered document missing

- **WHEN** one of the rendered documents is renamed or deleted in the repository
- **THEN** the site build fails and names the missing path, and no empty page is published

### Requirement: Status tags hidden

Rendered repository documents SHALL NOT show the repository's internal STATUS tags: a STATUS blockquote SHALL be omitted, and an inline STATUS tag SHALL read as its plain word in lower case.

#### Scenario: STATUS blockquote and inline tag

- **WHEN** a rendered document contains the blockquote line `> STATUS: DECIDED -- …` and the inline tag `` `STATUS: **IDEA**` ``
- **THEN** the page shows nothing of that blockquote, and the inline tag reads "idea"

### Requirement: Technical links to GitHub

The "For the technically curious" section of the docs SHALL link to the repository on GitHub, and each such link SHALL be marked as an external link.

#### Scenario: Developer follows a technical link

- **WHEN** a visitor opens a link in "For the technically curious"
- **THEN** it leads to `https://github.com/ditschi/GuardedSleep/…`, and the link carries an external-link icon and a screen-reader hint

### Requirement: No third-party requests

The site SHALL load nothing from any origin other than its own: no analytics, no cookies, no third-party fonts, scripts or CDNs.

#### Scenario: Visitor loads the landing page

- **WHEN** a visitor loads the landing page, the docs hub, the FAQ, a rendered document or the search page
- **THEN** the browser makes no request to another origin, and `document.cookie` is empty

#### Scenario: Third-party embed added

- **WHEN** a content change embeds an image from `https://img.shields.io/…`
- **THEN** the site check fails and names the page and the URL

### Requirement: Site languages

The landing page, the docs hub and the FAQ SHALL be available in English, German, French and Spanish, with English at the site root, the others under `/de/`, `/fr/` and `/es/`, a language switcher, and an English fallback with a note where a translation is missing.

#### Scenario: German visitor

- **WHEN** a visitor opens the landing page, the docs hub or the FAQ in German, French or Spanish
- **THEN** the page is shown in that language

#### Scenario: Visitor switches language

- **WHEN** a visitor on `/GuardedSleep/faq/` picks German in the language switcher
- **THEN** `/GuardedSleep/de/faq/` opens

#### Scenario: Rendered document in German

- **WHEN** a visitor opens a rendered repository document on the German site
- **THEN** the document is shown in English, with one German line saying it is only available in English

#### Scenario: Translated page footer

- **WHEN** a visitor reads a German, French or Spanish page
- **THEN** the footer says the text is machine-translated

#### Scenario: Translation missing

- **WHEN** a German page has no translation
- **THEN** the visitor sees the English page with the "only available in English" note, not a 404

### Requirement: Alpha notice

Every page SHALL show a slim alpha notice at its top.

#### Scenario: Visitor lands on a rendered document

- **WHEN** a visitor opens any page of the site, including a rendered repository document
- **THEN** the alpha notice is shown at the top of the page

### Requirement: Built-state ledger placement

The "What exists / What does not" ledger SHALL sit just before "Try it today", near the end of the landing page.

#### Scenario: Visitor scrolls the landing page

- **WHEN** a visitor reads the landing page from the top
- **THEN** the ledger appears after the pitch, examples, comparison and privacy sections, directly before "Try it today"

### Requirement: Local Wi-Fi described as built

The site SHALL describe a connection over the same Wi-Fi without internet as working, and SHALL only be published with that copy once offline LAN is built. Until then a deploy from `main` publishes the dev F-Droid repository alone, so testers keep receiving updates.

#### Scenario: Visitor without internet at home

- **WHEN** a visitor reads how the devices connect
- **THEN** the site says the two devices work over the internet and over the same Wi-Fi without internet

#### Scenario: Deploy before offline LAN is built

- **WHEN** the site is deployed from `main` while `add-offline-lan` is still an active change and a page carries local Wi-Fi copy
- **THEN** the deploy carries only the dev F-Droid repository, the site is not published, and the workflow log names "local Wi-Fi copy needs add-offline-lan archived"

### Requirement: Audio-only framing

The site SHALL present GuardedSleep as audio only, so that the parent can stay present, and SHALL NOT feature the absence of video as a selling point. The FAQ SHALL explain why there is no permanent livestream and what constant moving pictures do socially.

#### Scenario: Visitor asks about video

- **WHEN** a visitor opens the FAQ question "Can I use video?"
- **THEN** the answer explains why GuardedSleep has no permanent livestream and the social downsides of constant moving pictures, and no other page lists "no video" as a feature

### Requirement: Use-case examples within reach

Use-case examples on the site SHALL show only situations in which the parent can still act. The evening example SHALL be the sequence cooking, TV in another room, toilet or basement without reception, back in reach.

#### Scenario: Evening example

- **WHEN** a visitor reads the evening example
- **THEN** it shows cooking, TV in another room, and a toilet or basement without reception, where a lost-link warning comes after about 20 s and vibration with a full-screen alert after about a minute, and then the parent back in reach; it mentions no car or tunnel

### Requirement: Party example

The site SHALL include an example in which the parent device screen serves as a visual signal in a loud room, and it SHALL describe only behaviour that exists.

#### Scenario: Parent on the dance floor

- **WHEN** a visitor reads the party example
- **THEN** it shows the parent device's vibration, lit screen, level meter and alarm colours as the signal on a loud dance floor, and it does not claim a table mode that stays lit

### Requirement: Device wording

Site copy SHALL say "baby device" and "parent device", never "phone".

#### Scenario: Visitor reads the steps

- **WHEN** a visitor reads any English page of the site
- **THEN** the devices are called "baby device" and "parent device", and the word "phone" does not name one of them

### Requirement: GitHub icon in the navigation

Every page SHALL show a GitHub icon at the far right of the top navigation, including the mobile header.

#### Scenario: Visitor on a narrow screen

- **WHEN** a visitor opens any page at 1440 px or at 390 px width
- **THEN** a GitHub icon linking to `https://github.com/ditschi/GuardedSleep` is the last item of the top navigation

### Requirement: Layout on narrow and wide screens

No page SHALL scroll horizontally at 390 px or at 1440 px width.

#### Scenario: Narrow and wide screens

- **WHEN** any page is shown at 390 px or 1440 px width
- **THEN** the page has no horizontal scroll

### Requirement: Reduced motion and no JavaScript

With reduced motion requested, the connection diagram SHALL be static, and all content SHALL be readable without JavaScript.

#### Scenario: Reduced motion requested

- **WHEN** a visitor's system requests reduced motion
- **THEN** the connection diagram does not animate

#### Scenario: JavaScript disabled

- **WHEN** a visitor opens the landing page, the docs hub or the FAQ with JavaScript disabled
- **THEN** all text content, including the F-Droid section, is readable

### Requirement: Accessibility check

The landing page, the docs hub, the FAQ and the rendered documents SHALL have no serious or critical accessibility violation in an automated axe check.

#### Scenario: Automated accessibility check

- **WHEN** axe runs on the landing page, the docs hub, the FAQ and one rendered document
- **THEN** it reports no serious or critical violation
