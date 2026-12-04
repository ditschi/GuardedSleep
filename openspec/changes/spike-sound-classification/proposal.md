# Proposal

## Why

Parents get false noise alerts from sustained sounds that are not the child: adults talking in the hallway, someone loud on the way to the toilet during a party, music outside. The hold time of the noise gate already hides short sounds such as a door slam; it cannot tell a long adult conversation from a crying child. The owner (2026-12-05) wants to find out, with measurements and before any product decision, whether a small on-device audio classifier, run entirely in Rust, could cut these false alerts without ever hiding a real one, which open models and training data we may legally use, and what it costs on a phone.

This change picks up part of the backlog `IDEA` "Sound categorisation on the device" (Phase 3+) early, as a **research spike in dev builds only**, and relaxes the AGENTS.md §9 rule "No TFLite / YAMNet / MFCC code" for that spike. It also records raw nursery audio on a device for the first time. Both change scope and touch the privacy model, so the Critical Reviewer and the Security/Privacy Architect roles apply (AGENTS.md section 6).

## What Changes

- **Rust inference spike:** a new crate runs small pretrained audio-tagging models (YAMNet, CED-tiny, CED-mini; EfficientAT later, it needs a torch export) in pure Rust (log-mel front end plus `tract`), on the host and on Android (aarch64); a WASM build is a later check. Plan B if `tract` cannot run them: `burn` or `candle`; a non-Rust runtime only after the owner decides.
- **Host evaluation harness:** a reproducible comparison on the developer's machine: zero-shot scores of the original models, then a small classification head per model trained on licence-cleared data, split by source into train, validation and a never-tuned test set; the head ships only if it beats the zero-shot groups on that test set; metrics are the recall of child sounds and the share of non-child sounds that would have been held back.
- **Licence review of training data:** training on FSD50K (CC0 and CC-BY clips only) and LibriSpeech dev-clean (CC-BY); evaluation only on FSD50K eval, ESC-50 (non-commercial) and Donate-a-Cry (provenance unclear); ICSD, CryCeleb, Baby Chillanto and UrbanSound8K are excluded; Common Voice and MUSAN are usable later.
- **Dev-build collection (baby device):** two switches in developer settings that only the dev build shows, both off by default and kept across restarts: "Classify noise (report only)" stores one report entry (metadata and model scores, no audio) per loud period of the noise gate; "Keep audio snippets" also stores the audio of that period (2 s lead-in, 30 s cap, 32 kHz mono 16-bit). Data stays on the device, encrypted with a key from the Android Keystore, deleted after 30 days or beyond 1 GB (oldest first); "Delete collected data" deletes it at once. "Export" writes decrypted snippets and `report.jsonl` to the app's external folder for `adb pull` or a USB copy; the export is deleted after 24 h. While a switch is on, the monitoring notification shows "Dev: classifying noise". No upload, no network path. The report holds only an allowed field list and never pairing or room ids, names, network data or location.
- **Dev-build shadow mode:** one model (the host winner, plus its head if the head wins) scores each loud period on the device while "Classify noise" is on and stores its scores and the resource use in the report entry. **The classifier never changes an alert:** no score reaches the core's alert decisions in this change.
- **Phone resource benchmark:** a benchmark binary for aarch64 run over `adb` on the owner's Pixel and an old phone (latency, memory), without an APK build.
- **Docs:** the backlog item is narrowed to the product decision that follows the spike; the AGENTS.md §9 row allows this spike in dev builds only.

**Tier:** T0 (alpha), dev builds only. Alpha and release builds contain none of it.

**Out of scope:** any effect of a classifier on alerts (holding back, delaying or adding alerts) and any label shown to parents — a later change decides that from the spike's numbers, under the owner's wording rule of 2026-12-04 (the app names no cause); the web client beyond the WASM build check; donating audio ("Donate a Cry", backlog `IDEA` community data contribution); telemetry or any automatic report; training on the phone; the PLANNED "Detection quality at the baby unit" change (this spike may feed it data).

**Persona impact** (`docs/concept/personas.md`): no effect on any persona's app today. The spike serves **B (daily home)** and **A (event)** later, whose false alerts come from hallway voices and party noise. **C (hardware recycler)** is the reason the benchmark includes an old phone; a model that only runs on a recent Pixel would trade C off.

## Capabilities

### New Capabilities

- `sound-classification`: the dev-build collection and shadow scoring of noise snippets on the baby device: off by default, local and encrypted storage, automatic deletion, export by the developer only, no effect on alerts, absent from release builds.

### Modified Capabilities

None.

## Impact

- **Rust:** new crate `crates/guardedsleep-sound` (front end, model runner, golden vectors), not a dependency of `guardedsleep-core` (keeps the core's dependency guard and `forbid(unsafe_code)` scope); façade exposure only in dev builds; new dependencies (`tract-onnx`, `rustfft`) justified in the PR; cargo-deny licence check.
- **Tools:** host harness and data preparation under `tools/sound-lab/` (not shipped); a benchmark binary for aarch64.
- **Android:** debug source set only (`apps/android/app/src/debug`, a dev-only module or source set in `platform`): developer settings with the two switches, collection, encrypted store, export, shadow scoring through a separate debug-only native library `libguardedsleep_sound.so` (UniFFI façade over `guardedsleep-sound`) packaged only in the dev build. Dev UI strings are en-only, non-critical keys in `locales/en.json`, stripped from release by R8. Release-APK assertion extended: no model file, no `libguardedsleep_sound.so`, no collection code.
- **Model files:** one model of a few MB in the dev APK only, fetched by a script from a pinned URL with a SHA-256 check into a git-ignored path, never committed; licences YAMNet Apache-2.0, EfficientAT MIT, CED-tiny Apache-2.0.
- **Docs:** `docs/backlog.md`, AGENTS.md §9 row, `docs/ci-gates.md` only if a CI check is added.
- **Privacy:** raw audio stays on the baby device, encrypted, auto-deleted, never on the network; no telemetry; no change to the media, alert or signaling path.
