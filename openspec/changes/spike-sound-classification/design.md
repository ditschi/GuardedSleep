# Design

## Context

See proposal.md (Why) and the delta spec `sound-classification`. Facts that shape the approach:

- **Gate:** the noise gate (`crates/guardedsleep-core/src/noise/gate.rs`, `NoiseGate::sample(now, rms)`) runs inside the core's `Link`, fed by the platform with about 10 RMS samples per second (`RunListener.onMicLevel`). A loud change sends `NoiseAlert` to the parent; the platform gets no baby-side "gate loud/quiet" event (`SetMicEnabled` also follows parent listen, the probe and the verified link, so it is no proxy).
- **PCM seam:** `CaptureTap.onBuffer` (platform `media/CaptureTap.kt`) sees every capture buffer of libwebrtc's `JavaAudioDeviceModule` (16-bit PCM at the capture rate, usually 48 kHz) before it is measured and sent.
- **Models (host test 2026-12-05, tract-onnx 0.23.11, x86_64):**
  - CED-tiny: ONNX from sherpa-onnx, 22 MB, Apache-2.0, 64-bin Kaldi log-mel input, 43 ms per 10 s, peak RSS 62 MB.
  - CED-mini: 39 MB, 69 ms, RSS 94 MB.
  - YAMNet: ONNX, 16 MB, raw 16 kHz waveform input (mel front end inside the graph), 117 ms per 10 s.
  - EfficientAT: no ONNX release; it would need a torch export.
  - tract builds for wasm32; it builds for aarch64-linux-android only inside the NDK build image.
- **Data (licence review):**
  - Training: FSD50K dev clips licensed CC0 or CC-BY only (HF mirror `Fhrozen/FSD50k`, licence per clip from the Zenodo metadata) and LibriSpeech dev-clean (CC-BY).
  - Evaluation only: FSD50K eval (CC0/CC-BY), ESC-50 (non-commercial), Donate-a-Cry (provenance unclear).
  - FSD50K has no infant-cry class: the child group comes from `Crying_and_sobbing`, `Child_speech_and_kid_speaking`, `Giggle` and `Screaming`.
- **Build:** debug builds are published to the dev F-Droid repository by CI; this spike's APK is built locally.

## Goals / Non-Goals

**Goals:**

- One pure-Rust inference path, the same on the host, on Android and in WASM.
- A host comparison whose test numbers nobody tuned on.
- A dev APK that collects and scores loud periods with the owner's privacy rules.

**Non-Goals:**

- Any read of a score by the core or the alert path.
- A web or WASM collection UI (the WASM build is only compile-checked).
- EfficientAT tonight.
- Multiple models in one APK.
- Accuracy targets for a product decision.

## Decisions

### 1. Crates and layers

- `crates/guardedsleep-sound` (library, `forbid(unsafe_code)`, sans-IO). It holds:
  - the log-mel front end (rustfft);
  - the rational resampler;
  - the tract model runner;
  - zero-shot group mapping;
  - linear head inference;
  - a `Collector` state machine that turns RMS samples into loud periods using the core's own `NoiseGate`.
- `crates/guardedsleep-sound-ffi`: the UniFFI façade, built as `libguardedsleep_sound.so`. Only the dev APK packages it.
- `tools/sound-lab`: the host binary (`prep`, `eval`, `train`, `bench`). It is not shipped. Tool-only dependencies (`hound`, `serde_json`, `clap` where already in the lockfile) are allowed here.
- Layers:
  - Core stays sans-IO and gains no dependency.
  - The sound crate depends on core; core never depends on it.
  - Platform debug code is the only caller of the sound bindings.

Privacy: no I/O in the sound crate; files and keys live in the platform.

### 2. Which gate drives collection

| Option                                                                                                                                                                                                         | Pros                                                                                                                      | Cons                                                                                                                                                                                                              |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **A. Shadow gate:** make `NoiseGate`, `GateParams` and `GateChange` `pub`; the sound `Collector` runs its own instance fed with the same RMS samples, settings (`NoiseGateChanged`) and pauses (`NoisePaused`) | Core runtime, link, events and binding surfaces unchanged; reuses the one gate implementation; no duplicated safety logic | A second instance can diverge from the real gate during a talk (the core then feeds only the playback check) or if a sample is missed; "noise event sent" is inferred                                             |
| B. New core `LinkEvent::NoiseGate { loud }` emitted in `on_gate_change`                                                                                                                                        | Exact parity with the real gate                                                                                           | Touches the alert-path function, the core API, both binding snapshots and every exhaustive `LinkEvent` match in Kotlin and TypeScript; under the stop rule this counts as a module-boundary and alert-path change |
| C. Re-implement the gate in Kotlin                                                                                                                                                                             | No Rust change                                                                                                            | Duplicates safety logic (AGENTS.md §5.1 calls that a bug)                                                                                                                                                         |

**Recommendation: A.**

- It is a visibility-only core change with no behaviour change.
- Parity: the collector gets no samples while `NoisePaused` is on and calls `restart_hold` when it ends, as the core does. Residual divergence (a dropped sample) only shifts a dev report, never an alert.
- Logged as D1; option B stays available for a product version.

**Discarded alternatives:**

- C: duplicates safety logic.
- Using `SetMicEnabled` as the trigger: wrong signal (see Context).

### 3. Audio buffering and the FFI shape

- Kotlin keeps a ring buffer of raw capture PCM: max hold (`MAX_NOISE_HOLD_MS`) + 2 s lead-in + 30 s, about 4 MB at 48 kHz. It exists only while "Classify noise" is on.
- `CaptureTap` gets one optional sink, called after the RMS measurement and before the probe-tone mix, so the sink sees the same audio the gate measured. Without a sink it does exactly what it does today.
- The 10 Hz RMS samples go to the `Collector` through the sound bindings (cheap scalar calls).
- When the collector reports a finished loud period (quiet, or the 30 s cap), Kotlin copies the period's PCM, starting at loud time − hold − 2 s, and makes one FFI call on a background thread. Rust returns:
  - the 32 kHz PCM for the snippet;
  - the scores: top 10, groups, head groups, and inference ms.
- No FFI call ever runs on the audio thread.

Alternative: ring buffer in Rust. That puts an FFI call on the audio thread 100 times a second: rejected.

### 4. Model choice and the head

- Host candidates tonight:
  - YAMNet, CED-tiny and CED-mini zero-shot;
  - a linear head per model on frozen embeddings (multinomial logistic regression in Rust, groups: baby/child, adult speech, music/TV, door/knocks, other).
- **Split by source:**
  - Train: FSD50K dev "train" split plus LibriSpeech dev-clean speakers A.
  - Validation: FSD50K dev "val" split plus speakers B.
  - Test, never tuned: FSD50K eval, ESC-50, Donate-a-Cry and speakers C.
- **Metric:** choose the baby/child threshold on validation for a recall ≥ 0.98. On test, report the child recall and the share of non-child loud clips held back. The winner is the best held-back share on test whose child recall stays ≥ 0.98. Ties go to lower phone latency.
- A head ships only if it beats its own model's zero-shot groups on test.
- **Zero-shot groups** take the **maximum** of their AudioSet class scores. A sum can exceed 1 and counts correlated classes twice (D2).
- Only the winner (model file plus an optional head JSON) goes into the dev APK.

### 5. Android placement

| Part                                                                                                                         | Place                                                                                                                  |
| ---------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `DevSound` entry point (`create(context): DevSound?`)                                                                        | `platform/src/debug` (real), `platform/src/release` (returns `null`)                                                   |
| Store, Keystore cipher (alias `gs_devsound_v1`, AES-256-GCM like `KeystorePairingCipher`), retention, export, collector glue | `platform/src/debug`                                                                                                   |
| Switch persistence                                                                                                           | DataStore file of its own in `platform/src/debug`                                                                      |
| Developer settings section and the notification line                                                                         | `app/src/debug` (real), `app/src/release` (no-op), wired through a small `DevSettings` interface in `ui-contract` (D3) |
| Sound bindings and `libguardedsleep_sound.so`                                                                                | Generated into the debug source set, git-ignored                                                                       |
| Model file                                                                                                                   | `app/src/debug/assets/sound/` (git-ignored), fetched by `scripts/sound-model.sh` with a pinned URL and SHA-256         |

- When the model file is missing (CI dev builds), "Classify noise" is disabled with a note. Builds published by CI can therefore collect nothing (D4).
- Privacy:
  - Files live in `filesDir/devsound/`, AES-GCM per file, so `run-as` copies are ciphertext.
  - Export goes to `getExternalFilesDir(null)/sound-export/`.
  - The debug code has no network API; a JVM test greps for one.

### 6. Deletion timing

Retention (30 days, 1 GB) and the 24 h export expiry are checked at app start, at monitoring start, after each stored period, and once an hour while monitoring (a coroutine in the monitoring service scope). No WorkManager (D5).

### 7. Release exclusion

`scripts/poc/release-check.sh` fails if the release APK contains:

- `lib/*/libguardedsleep_sound.so`;
- any `*.onnx`;
- the class names `DevSound` or `DevSettingsSection`.

The release source sets hold only no-op stubs. R8 strips the en-only dev strings (they are referenced only from debug code).

## Risks / Trade-offs

| Risk                                                                          | Mitigation                                                                                                                          |
| ----------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| The shadow gate diverges from the real gate                                   | Same code, same inputs, same pauses; D1 names option B for a product version                                                        |
| The Kaldi fbank in Rust does not match the reference, so CED scores are wrong | Golden test against the reference features of a test wav, and a top-1 sanity check on labelled clips before trusting the comparison |
| The child group is data-poor (no infant cry in FSD50K)                        | Donate-a-Cry and ESC-50 crying test on an untouched test set; the report states the counts; the head ships only if it wins          |
| tract fails for aarch64 in the build image                                    | Bench and APK report SKIPPED with the error; the host comparison still stands (stop rule: a runtime switch is the owner's decision) |
| YAMNet ONNX mirror has no licence file                                        | Upstream is Apache-2.0; noted in CREDITS; dev builds only                                                                           |
| Raw audio on a device                                                         | Off by default, encrypted, 30 d / 1 GB, local export only, absent in release; a Security/Privacy review gates the plan              |
| CI time for the sound crate (tract compile)                                   | Debug only; measured in the PR; sccache shared                                                                                      |

## Migration Plan

None. Dev builds only; removing the debug source sets and the two crates reverts it.

## Open Questions

None that change the specs or the slices.
