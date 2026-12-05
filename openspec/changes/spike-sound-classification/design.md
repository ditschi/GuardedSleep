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

- `crates/guardedsleep-sound` (library, `forbid(unsafe_code)`, no I/O of its own; tract pulls rayon and getrandom, so the sans-IO bans of `deny.core.toml` stay on core and relay only). It holds:
  - the log-mel front end (rustfft);
  - the rational resampler;
  - the tract model runner;
  - zero-shot group mapping;
  - linear head inference;
  - a `Collector` state machine that turns RMS samples into loud periods using the core's `GateObserver` (decision 2).
- `crates/guardedsleep-sound-ffi`: the UniFFI façade, built as `libguardedsleep_sound.so`. Only the dev APK packages it.
- `tools/sound-lab`: the host binary (`eval`, `train`, `bench`) plus `prep.sh` (curl and unzip, fetching only the listed classes per file from the HF mirror, at most 400 clips per class, about 2 GB in `~/.cache/guardedsleep/sound-lab`). It is not shipped. Tool-only dependencies: `hound` (new, WAV reading), `serde_json` and `clap` (already in the lockfile).
- Layers:
  - Core stays sans-IO and gains no dependency.
  - The sound crate depends on core; core never depends on it.
  - Platform debug code is the only caller of the sound bindings.

Privacy: no I/O in the sound crate; files and keys live in the platform.

### 2. Which gate drives collection

| Option                                                                                                                                                                                                                                                                                                        | Pros                                                                                                                                                                        | Cons                                                                                                                                                                                                              |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **A. Shadow gate:** one additive public type in core, `noise::GateObserver`, wraps a private `NoiseGate` with plain `u64` ms and `f64`, and reports `Loud { rms, stretch_start_ms }` / `Quiet`; the sound `Collector` feeds it the same RMS samples, settings (`NoiseGateChanged`) and pauses (`NoisePaused`) | Core runtime, link, events and binding surfaces unchanged; reuses the one gate implementation; gives the true stretch start for the 2 s lead-in; no duplicated safety logic | One new public core type; a second instance can diverge from the real gate if a sample is missed; "noise event sent" is inferred                                                                                  |
| B. New core `LinkEvent::NoiseGate { loud }` emitted in `on_gate_change`                                                                                                                                                                                                                                       | Exact parity with the real gate                                                                                                                                             | Touches the alert-path function, the core API, both binding snapshots and every exhaustive `LinkEvent` match in Kotlin and TypeScript; under the stop rule this counts as a module-boundary and alert-path change |
| C. Re-implement the gate in Kotlin                                                                                                                                                                                                                                                                            | No Rust change                                                                                                                                                              | Duplicates safety logic (AGENTS.md §5.1 calls that a bug)                                                                                                                                                         |
| D. Make `NoiseGate`, `GateParams`, `GateChange`, `MonoMs`, `DurationMs` and their fields `pub`                                                                                                                                                                                                                | No new type                                                                                                                                                                 | Widens the core API by five types and their fields; still no stretch start                                                                                                                                        |

**Recommendation: A.**

- It adds one public type and no behaviour.
- A core test proves that it gives the same transitions as `NoiseGate` for the same inputs.
- Parity:
  - the collector gets no samples while `NoisePaused` is on;
  - it calls `restart_hold` when the pause ends, as the core does.
- Residual divergence (a dropped sample) only shifts a dev report, never an alert.
- The report field "noise event sent" is the shadow gate's loud edge while the link was verified. It is inferred, and the export README says so (D9).
- Logged as D1. Option B stays available for a product version.

**Discarded alternatives:**

- C: duplicates safety logic.
- D: a wider API with less information.
- Using `SetMicEnabled` as the trigger: wrong signal (see Context).

### 3. Audio buffering and the FFI shape

- Audio-thread rules for the sink:
  - a preallocated ring (`ShortArray`) of raw capture PCM;
  - a plain copy with no allocation, no lock shared with the scorer and no I/O;
  - the call wrapped in `try/catch (Throwable)`; the first failure disables the sink.
- The `RunListener.onMicLevel` hook runs after `babyModel.onMicLevel` and only posts to a single background thread at background priority. That thread's queue holds at most 2 finished periods; further ones are dropped.
- Turning "Classify" off releases and clears the ring. "Keep audio" can only be switched on while "Classify" is on (D10).
- Kotlin keeps a ring buffer of raw capture PCM: max hold (`MAX_NOISE_HOLD_MS`) + 2 s lead-in + 30 s, about 4 MB at 48 kHz. It exists only while "Classify noise" is on.
- `CaptureTap` gets one optional sink, called after the RMS measurement and before the probe-tone mix, so the sink sees the same audio the gate measured. Without a sink it does exactly what it does today.
- The 10 Hz RMS samples go to the `Collector` through the sound bindings (cheap scalar calls).
- When the collector reports a finished loud period (quiet, or the 30 s cap), Kotlin copies the period's PCM, starting at the stretch start − 2 s (from `GateObserver`), and makes one FFI call on a background thread. Rust returns:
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
- If no model reaches child recall ≥ 0.98 on test, the winner is the model with the highest child recall, and the report says so (D14). The dev APK is for collecting either way. The test child set must hold at least 100 clips; otherwise the report marks the numbers as indicative.
- After a cap, the snippet and the scores cover the first 30 s. The entry is written at the quiet edge with the duration of the whole loud period. No second period opens before quiet (D13).
- Only the winner (model file plus an optional head JSON) goes into the dev APK.
- Pinned model files (fetched by `scripts/sound-model.sh`, host-tested 2026-12-05):

  | Model    | URL                                                                                                   | SHA-256                                                            |
  | -------- | ----------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
  | ced-tiny | `https://huggingface.co/k2-fsa/sherpa-onnx-ced-tiny-audio-tagging-2024-04-19/resolve/main/model.onnx` | `afe72c1243ec84157d12231e4ea15152a7b438273f6eb06d260fac3e4dd2a4df` |
  | ced-mini | `https://huggingface.co/k2-fsa/sherpa-onnx-ced-mini-audio-tagging-2024-04-19/resolve/main/model.onnx` | `d420f8b05b7850d9b5cdbffd944d5fff6dad5c9942c6be232a3230db42d757b8` |
  | yamnet   | `https://huggingface.co/jafet21/yamnetonnx/resolve/main/yamnet.onnx`                                  | `04e27fca08e7a3aea2630d1a63a51e6b437c803e0ff6e26399f80870ac251dda` |

  The label CSVs sit next to the models and are pinned by the script the same way.

### 5. Android placement

| Part                                                                                                                         | Place                                                                                                                  |
| ---------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `DevSound` entry point (`create(context): DevSound?`)                                                                        | `platform/src/debug` (real), `platform/src/release` (returns `null`)                                                   |
| Store, Keystore cipher (alias `gs_devsound_v1`, AES-256-GCM like `KeystorePairingCipher`), retention, export, collector glue | `platform/src/debug`                                                                                                   |
| Switch persistence                                                                                                           | DataStore file of its own in `platform/src/debug`                                                                      |
| Developer settings section and the notification line                                                                         | `app/src/debug` (real), `app/src/release` (no-op), wired through a small `DevSettings` interface in `ui-contract` (D3) |
| Sound bindings and `libguardedsleep_sound.so`                                                                                | Generated into the debug source set, git-ignored                                                                       |
| Model file                                                                                                                   | `app/src/debug/assets/sound/` (git-ignored), fetched by `scripts/sound-model.sh` with a pinned URL and SHA-256         |

- All of this stays inside the existing modules: a new `debug`/`release` source set in `platform`, no new Gradle module.
- When the engine or the model is missing (CI dev builds, which run without `GS_SOUND`), "Classify noise" is disabled with a note. Builds published by CI hold no sound library or model and can collect nothing; CI build time is unchanged (D4).
- Privacy:
  - Files live in `filesDir/devsound/`, encrypted per file with AES-256-GCM, so `run-as` copies are ciphertext. The key is a non-exportable Keystore key without user authentication, and each file gets a fresh random 96-bit IV. If the key is lost, the store is unreadable: it is deleted, without a crash.
  - `backup_rules.xml` and `data_extraction_rules.xml` already exclude the `file` and `external` domains; a test pins that.
  - Logs never carry scores, file names or entry contents.
  - Decryption for export writes only to the export folder; no temp or cache files.
  - Snippets hold the voices in the room, the child's and adults'. The switch labels say that audio is stored.
  - Export goes to `getExternalFilesDir(null)/sound-export/`.
  - The debug code has no network API; a JVM test greps for one.

### 6. Deletion timing

Retention (30 days, 1 GB) and the 24 h export expiry are checked:

- at process start;
- at monitoring start;
- on each Export;
- after each stored period;
- once an hour while monitoring (a coroutine in the monitoring service scope).

The checks are best effort: a phone that is off, or an app that is never opened, deletes late. An entry is also deleted when its stored-at time lies more than a day in the future, because the clock went back. No WorkManager (D5).

### 7. Release exclusion

`scripts/poc/release-check.sh` lists the release APK (`unzip -Z1`) and fails on any of these entries:

- `lib/*/libguardedsleep_sound.so`;
- `*.onnx`;
- `assets/sound/`.

Class names prove nothing after R8, so the check does not look for them.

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
