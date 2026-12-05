# Tasks

Briefs for the `implementer` sub-agent. Layer rules for every slice: the core stays sans-IO and gains no dependency; only `platform/src/debug` calls the sound bindings; `app` never imports bindings; release source sets hold no-op stubs only; no network API in any debug sound code; no literals in UI code (dev strings are en-only non-critical keys in `locales/en.json`). Tests carry `spec: sound-classification/<slug>` markers. Slices 2–8 do not depend on slice 1: they use a fake scorer, and slice 1 may end as "reported, no winner". If tract fails on a target, stop that part and report it; never substitute another runtime (owner's stop rule). JVM tests never load `libguardedsleep_sound`; Kotlin talks to the engine through a `SoundEngine` interface (collector plus scorer) with a fake in tests. Model-dependent Rust tests run only with `GS_SOUND_LAB=1` and print `SKIPPED: needs sound-lab data` otherwise; the fbank golden test always runs on committed vectors. Run targeted checks per step; run `just lint`/`just spec-check` only at card 10.2 (spec-check enforces every scenario marker once 1.1 is ticked). Run targeted checks per step (`just test-affected`, `scripts/cargo.sh test -p <crate>`); medium recipes through the slots with `GS_RUN_TIMEOUT`.

## 0. Prep (agent-checkable preconditions)

- [x] 0.0 Check `docker image inspect` of the Android build image, `uv --version`, network access to huggingface.co, and `adb devices`; record the results in the handoff (adb devices missing → card 9.1 moves after the merge)

## 0a. Setup (scaffolding, no behaviour)

- [x] 0.1 Add `crates/guardedsleep-sound` (lib, `forbid(unsafe_code)`), `crates/guardedsleep-sound-ffi` (cdylib, UniFFI at the workspace's exact pin) and `tools/sound-lab` (bin) to the workspace; dependencies `tract-onnx` 0.23.11 and `rustfft` (latest stable from crates.io) in the sound crate only; verify `scripts/cargo.sh check -p guardedsleep-sound -p guardedsleep-sound-ffi -p sound-lab` and `just deny` pass, and that `guardedsleep-core`'s graph is unchanged (`cargo tree -p guardedsleep-core` diff empty)
- [x] 0.2 Add the public `noise::GateObserver` (design decision 2, D1) with a core parity test against `NoiseGate` and a stretch-start test; verify `scripts/cargo.sh test -p guardedsleep-core` passes, no existing test changed, and `just api-check` shows no façade diff
- [x] 0.3 `scripts/sound-model.sh <yamnet|ced-tiny|ced-mini>`: download the pinned URL into `apps/android/app/src/debug/assets/sound/` (git-ignored) and `~/.cache/guardedsleep/sound-lab/models`, verify SHA-256, fail on mismatch; verify a second run with a wrong hash fails
- [x] 0.4 `openspec/config.yaml` test paths gain `apps/android/**/src/testDebug`, `apps/android/**/src/testRelease` and `scripts/poc/release-check.sh` (D8); verify `just spec-check` still passes

## 1. Slice: host comparison (feeds "One model ships")

- [x] 1.1 Red: golden tests in `guardedsleep-sound`: the Rust Kaldi fbank of a fixed test wav matches reference features (generated once with `kaldi-native-fbank` via uv into a committed `.npy`/JSON vector, max abs error ≤ 1e-3 dB); CED-tiny and YAMNet top-1 on three labelled FSD50K CC0 clips (speech, music, door) is the labelled class; the resampler maps 48 kHz → 16 kHz and → 32 kHz with a 1 kHz sine's frequency and amplitude kept (±1 %)
- [x] 1.2 Green: front end, resampler (polyphase windowed sinc, no new crate), tract runner with fixed input facts, group mapping by maximum (D2), linear head inference; tests pass
- [x] 1.3 `tools/sound-lab/prep.sh`: fetch FSD50K CC0/CC-BY clips of the group classes from the HF mirror (licence per clip from the Zenodo metadata, at most 400 per class), LibriSpeech speakers split A/B/C, ESC-50 and Donate-a-Cry as test only; write `CREDITS.md` for CC-BY clips into the data folder; verify the manifest has no NC or Sampling+ clip (a test over the manifest)
- [x] 1.4 `sound-lab eval` and `train`: zero-shot and head per model, threshold on validation, metrics on test (child recall, held-back share per non-child group, confusion child→music/TV), JSON plus a Markdown table into `openspec/changes/spike-sound-classification/results/`; verify reruns give identical numbers (fixed seed)
- [x] 1.5 Commit with the tests green and the results table; pick the winner per design §4 (incl. the D14 fallback) and pin it in `scripts/sound-model.sh` as the default

## 2. Slice: loud periods (Long crying gives consecutive segments, Door slam stores nothing, Hallway talk gives a short snippet, Two loud periods give two entries)

- [x] 2.1 Red: Rust tests of `Collector` with scripted RMS at 10 Hz and hold 5 s: periods (start = stretch start − 2 s, end, cap 30 s) exactly as the four scenarios; a gate that fires well after the hold still starts 2 s before the stretch; the exact 30 s cap boundary; after a cap one entry with the full loud duration and no second period before quiet (D13); the hallway case with the last loud sample at 22:00:12.0 (release 2 s later); pauses (`NoisePaused`) feed nothing and restart the hold
- [x] 2.2 Green: `Collector` in the sound crate over the core `NoiseGate`; FFI exposure `collector_new/sample/set_params/pause`; tests pass
- [x] 2.3 Commit with the tests green

## 3. Slice: switches and entries (Fresh install collects nothing, Classify only stores a report entry, Classify with audio stores entry and snippet, Switches survive a restart, Entry holds the allowed fields, Entry never holds identifying data, Snippet format, Switches off run no model)

- [x] 3.1 Red: Kotlin JVM tests in `platform/src/testDebug` over `DevSound` with a fake PCM source, a fake scorer and a fake clock: the scenario counts; the serialised entry's key set equals the allowed list; no key or value contains the PSK-derived room id, peer name or an IP pattern; a 30 s snippet is a 32 kHz mono 16-bit WAV of 1 920 044 bytes; with both switches off the scorer and the ring buffer are never created; a new `DevSettings` over the same DataStore file keeps both switches on (restart); turning Classify off mid-period clears the ring and stores nothing; Keep audio cannot be on while Classify is off (D10); a throwing sink leaves `CaptureTap.onBuffer`'s return value and RMS unchanged and is disabled; more than 2 queued periods are dropped; backup rules still exclude the `file` and `external` domains
- [x] 3.2 Green: `CaptureTap` optional sink (after RMS, before probe mix; `null` keeps today's behaviour; preallocated ring, no allocation or lock, `catch (Throwable)`); `RunListener.onMicLevel` (after `babyModel`) and the baby's `NoiseGateChanged`/`NoisePaused` handling post to an optional `DevSound` hook on a background thread; `DevSound` (debug) with ring buffer, collector, scorer on a background dispatcher, entry writer; release stub returns `null`; tests pass
- [x] 3.3 Commit with the tests green

## 4. Slice: encrypted store (Data expires after 30 days, Cap deletes the oldest first, Copied files are ciphertext, Turning off keeps the data, Delete collected data)

- [x] 4.1 Red: JVM tests with a fake clock and a fake cipher for retention (30 d − 1 ms kept, 30 d deleted), 1 GB cap (scaled by an injected cap in the test), off keeps, delete all; a test with an injected `SecretKey` that a stored file does not contain the plaintext WAV header `RIFF` and decrypts back (the real Keystore and `run-as` check is a human step after the merge); a lost key deletes the unreadable store without a crash; an entry with a stored-at time over a day in the future is deleted; the sweep runs at process start
- [x] 4.2 Green: `DevSoundStore` in `filesDir/devsound/`, AES-256-GCM with a non-exportable Keystore key `gs_devsound_v1` (pattern of `KeystorePairingCipher`, random 96-bit IV per file), sweeps per design §6; tests pass
- [x] 4.3 Commit with the tests green

## 5. Slice: export (Export for adb pull, Export folder expires after 24 h, Nothing is sent over the network)

- [x] 5.1 Red: JVM tests: export writes decrypted WAVs plus one `report.jsonl` to `<externalFiles>/sound-export/`; after 24 h on the fake clock the folder is gone and the store unchanged (also when the sweep first runs at process start); export writes no temp or cache file; a source test fails if any file under `platform/src/debug/**/devsound` imports `java.net`, `okhttp`, `HttpURLConnection` or a socket class
- [x] 5.2 Green; tests pass
- [x] 5.3 Commit with the tests green

## 6. Slice: UI (Reminder line while classifying, Alpha shows no developer settings)

- [x] 6.1 Red: Robolectric/Compose test in `app/src/testDebug`: the developer section (testTags `dev_sound_classify`, `dev_sound_keep_audio`, `dev_sound_export`, `dev_sound_delete`) toggles the switches; "Classify" is disabled with the model-missing note when no model asset exists (D4); `StatusNotifier` adds "Dev: classifying noise" while a switch is on; a test in `app/src/testRelease` (run by `:app:testReleaseUnitTest --tests '*DevSettings*'`, added to `just test-android`) that the release `DevSettings` stub renders nothing
- [x] 6.2 Green: `DevSettings` interface in `ui-contract`, debug implementation in `app/src/debug`, no-op in `app/src/release`; en-only keys in `locales/en.json`; tests pass
- [x] 6.3 Commit with the tests green

## 7. Slice: alerts unchanged (Misclassified cry still alerts on time)

- [x] 7.1 Red: acceptance test over `TestPhones` (`apps/android/test-fixtures`): the same cry script gives `seesNoiseAlert` at the same virtual time with `DevSound` absent, with a `DevSound` whose scorer returns Music 0.99 / Baby cry 0.02, with a hook that throws, and with a scorer that blocks for 10 s
- [x] 7.2 Green (expected to pass once the hook exists; if it is green at 7.1 already, record that the test guards a regression); commit

## 8. Slice: release exclusion (Alpha APK has no model and no sound library, One model ships)

- [x] 8.1 Red: extend `scripts/poc/release-check.sh` with the listing rules of design §7 (`unzip -Z1`) and a self-test that feeds it a copy of the release APK with an injected `lib/arm64-v8a/libguardedsleep_sound.so` and an `assets/x.onnx` (expects failure); a debug-APK check that it holds exactly one `*.onnx` when built with `GS_SOUND=1` and the model fetched, and a head JSON only if `results/` records a head win
- [x] 8.2 Green: with `GS_SOUND=1`, `scripts/core-build.sh` also builds `guardedsleep-sound-ffi` for the Android ABIs into `platform/src/debug/jniLibs` and generates its Kotlin bindings plus the `SoundEngine` adapter into a git-ignored folder that the platform debug source set includes when it exists (D4); without it nothing changes; `just build-android` passes with and without `GS_SOUND=1`
- [x] 8.3 Commit with the tests green

## 9. Phone bench and dev APK

- [ ] 9.1 `sound-lab bench` cross-built for aarch64-linux-android in the build image; `just sound-bench` pushes it with the winner model to every adb device and records latency (p50/p95 per 10 s), peak RSS, device model and Android version into `results/bench.md`; prints SKIPPED without a device
- [x] 9.2 Build the dev APK locally with `GS_SOUND=1` and the model fetched; record its path and size in the handoff block

## 11. Slice: core noise notice (Loud with a trusted link gives a notice, No trusted link gives no notice, Link coming up during noise gives a notice, Probe gives no notice, Noise event sent comes from the core notice)

- [x] 11.1 Red: core `Link` tests for the four notice scenarios (marked `spec: audio-monitoring/<slug>`) and a Kotlin JVM test for the report field; confirm solid red
- [x] 11.2 Core emits `LinkEvent::NoiseAlertSent { rms }` on the baby whenever a non-probe `NoiseAlert` is actually handed to a trusted attempt; ffi and wasm bindings, api snapshots (`just api-snapshot`), web and Android platform handle the new variant (no UI); `DevSound` replaces the `verifiedSince` heuristic with the notice; done: `just test-affected`, `just api-check`

## 12. Strategy measurements (host, `tools/sound-lab`)

- [ ] 12.1 Per-frame scores cached per clip (whole clips, not the first 4 s); frame policies (mean, max, share, consecutive hold-back, re-check) and onset mixtures (child starting late inside long non-child noise, several SNRs) simulated on the cache; results into `results/policy.md`

## 13. Slice: segments and clean resampling (Long crying gives consecutive segments; D47)

- [ ] 13.1 Red: collector test for the six segments of the long-crying example (indexes 0–5, contiguous, only index 0 has the lead-in) and a Kotlin test that each segment gives one entry with `segmentIndex`; the notice window is the segment
- [ ] 13.2 Green: `collector.rs` starts a follow-on segment at the cap instead of `capped_out`; the entry gains `segmentIndex`; the DevSound worker resamples 48k→32k through the Rust `resample` exposed by `guardedsleep-sound-ffi` instead of the Kotlin nearest-sample (D47, owner 2026-12-05); `just api-snapshot` if a façade surface changes

## 14. CI dev APK with the classifier (owner 2026-12-05)

- [x] 14.1 The main-push dev APK (`android-native.yml` → `dev-apk`/`dev-repo`) is built with `GS_SOUND=1` and the model fetched by `scripts/sound-model.sh` (SHA-256 pinned); the APK carries the YAMNet Apache-2.0 notice; the alpha artifact and release builds stay model-free (`release-check.sh`); `docs/ci-gates.md` row updated

## 10. Closing checks

- [x] 10.1 `refactor-scout` diff pass against `origin/main`, accepted findings fixed
- [ ] 10.2 `just spec-check`, `just mutants origin/main` (core and sound crates; PIT on `:platform`), `just lint`, `just test` green; SKIPPED items listed below

<!-- handoff -->

## Handoff

Status: implemented 2026-12-05, draft PR pending review; cards 0–8, 9.2 and 10.1 done; 9.1 after the merge (no adb device on the build machine).

Original plan status: planned. Role review (Critical Reviewer, Security/Privacy, Technical Architect) ran 2026-12-05: 22 findings, all taken into design and tasks (D1 reshaped to `GateObserver`, D4 opt-in build, D9–D12). Readiness probe ran 2026-12-05: 27 findings, taken into design, proposal, tasks and one scenario's WHEN (D13–D17); tonight's order: slices 1 and 2 (Rust) in parallel with 3–6 and 8 (Android), slice 9 after the merge.

Decisions (two-way unless marked):

- D1 [two-way] Which signal drives collection? Chose a shadow `NoiseGate` in the sound crate (core gate types made `pub`, no behaviour change); alternatives: new core `LinkEvent` (touches alert path and binding surfaces), Kotlin re-implementation; why: no change to the alert path or façades, one gate implementation.
- D2 [two-way] Zero-shot group score: chose the maximum of the member class scores; alternative: sum (map wording); why: stays in 0..1, no double counting of correlated classes.
- D3 [two-way] Dev UI wiring: chose a small `DevSettings` interface in `ui-contract` with debug and release implementations in `app`; alternative: debug-only screen reached by a hidden gesture; why: keeps `app` away from bindings and lets release render nothing.
- D4 [two-way] CI dev builds: the sound library, bindings and model are built only with `GS_SOUND=1` (local); without them "Classify noise" is disabled with a note; alternative: always package the library; why: CI time and published dev APKs unchanged, and published builds cannot collect.
- D5 [two-way] Deletion timing: checks at start, per period and hourly while monitoring; alternative: WorkManager; why: no new dependency, deletion latency ≤ 1 h is fine for a dev build.
- D6 [two-way] EfficientAT not compared tonight (needs a torch export); YAMNet, CED-tiny, CED-mini instead.
- D7 [two-way] Donate-a-Cry and ESC-50 are test data only (provenance and NC licence).
- D9 [two-way] "Noise event sent" in the report is the shadow gate's loud edge while the link was verified, not a core signal; the export README says so; alternative: core event (design option B, stop rule).
- D10 [two-way] "Keep audio snippets" is enabled only while "Classify noise" is on; turning Classify off clears the ring buffer; alternative: Keep audio alone stores nothing silently; why: no switch state without effect.
- D11 [two-way] The 24 h export and 30 day expiry are best effort (checked at process start, monitoring start, export, per period, hourly while monitoring); a phone left off deletes late.
- D12 [two-way] The scorer runs on one background-priority thread with a queue of 2; further periods in a burst are dropped (no report entry).
- D8 [two-way] `openspec/config.yaml` test paths gain `src/testDebug`, `src/testRelease` and `release-check.sh` so spec-check sees those tests.
- D13 [two-way] After the 30 s cap the snippet and scores cover the first 30 s; no second period before quiet. Changed by D29: the entry is written at the cap, not at quiet, and its duration ends at the cap.
- D14 [two-way] No model reaches child recall ≥ 0.98 on test: the APK takes the model with the highest child recall, the report says so; alternative: stop the Android slices; why: the APK's job is collecting real data, which the owner needs either way.
- D15 [two-way] "One model ships" scenario reads "built with the sound engine and the model fetched" (D4); values unchanged.
- D16 [two-way] WASM build check of the sound crate deferred (needs getrandom `wasm_js` config); the proposal no longer claims it.
- D17 [two-way] Data fetch is a curl script (`prep.sh`), only listed classes, ≤ 400 clips per class, about 2 GB; Changed by D35/D39: caps 300 per class (dev/train) and 150 (eval/val); a tiny WAV reader replaced `hound`, so no new tool dependency besides `serde_json`.
- D32 [two-way] Rust `Collector` (`guardedsleep-sound`) emits a `Period { start_ms, end_ms, peak_rms, capped }` only when a period ends (quiet or cap), no "started" event; Kotlin cuts `start..end` from its ring; alternative: start and end events; why: one call site, no half-open state in Kotlin.
- D33 [two-way] Edges: quiet exactly at start + 30 s is `capped = false`; a period open across a pause is released 2 s after the pause ends; `peak_rms` is the maximum over the whole snippet window, lead-in included.
- D34 [two-way] Golden data: three CC0 FSD50K clips (speech, music, door; the door clip cropped to 0.96 s); door top-1 accepts Door, Sliding door, Slam or Knock; fbank reference from `kaldi-native-fbank` via uv (`tools/sound-lab/ref/make_ref.py`).
- D35 [two-way] Dependencies: `tract-onnx` and `rustfft` (runtime, sound crate only); `serde_json` dev/tool only; a tiny WAV reader instead of `hound`; tract forces the lock bump `rustix` 1.1.5 → 1.1.6, which reaches `guardedsleep-core` only through its dev tree (insta/tempfile); the core's runtime graph is unchanged.
- D36 [two-way] Model tests pass with `SKIPPED` when the model cache is missing (the model is never committed); `GS_STRICT=1` turning that into a failure is left for when CI fetches models.
- D37 [two-way] `scripts/sound-model.sh` defaults to yamnet and takes `GS_SOUND_MODEL_SHA256` and `GS_SOUND_CACHE` overrides; `model_version` is `<byte length>-<fnv1a64>` of the model file.
- D38 [two-way] Evaluation input: the first 4 s of every clip at 16 kHz, zero-padded to 64 000 samples; a clip counts only if all its labels fall in one group; FSD50K clips fetched by HTTP range (352 844 B) from the Hugging Face mirror.
- D39 [two-way] Data caps 300 clips per class for dev/train and 150 for eval/val, in FNV hash order (D17 said 400); `CREDITS.md` is generated into the cache folder, not committed; a unit test rejects NC and Sampling+ clips in the manifest.
- D40 [two-way] Head: logistic one-vs-rest on the 527 clip scores, Adam, λ chosen on validation; threshold = 2 % quantile of the validation child scores. Result: no head ships; heads hold back 5–15 % at the validation cutoff and stay below zero-shot even at the oracle cutoff (validation child set n = 76 is too small).
- D41 [two-way] Winner yamnet zero-shot (child recall 98.0 %, 48.8 % of non-child loud periods would be held back, child → music/TV 0.1 %); CED-tiny holds back more (65.1 %) at 97.4 % recall, so it misses the ≥ 98 % bar; reconsider with device data.
- D42 [two-way] `guardedsleep-sound-ffi` has no `api.txt` snapshot (the snapshot script covers ffi/wasm only; the library is debug-only); it renames its dependency to `sound`, because its own lib name (the .so name) equals the wrapped crate's and `cargo test --doc` ignores `doctest = false`.
- D43 [two-way] Code health: `src/testDebug` and `src/testRelease` count as Android test code, `guardedsleep-sound/tests/*` as Rust test code; one reasoned `primitive_obsession` suppression in `guardedsleep-sound-ffi` (UniFFI needs plain numbers).
- D44 [two-way] Refactor-scout (10.1) accepted: the core thread only records ring positions when a period ends, and the worker cuts and resamples it; a period whose start the ring has overwritten by then is dropped whole (`droppedPeriods`), never scored in part; `onPcm` accepts rates 1..48 000 only; the status collector runs only for the parent or with a dev hook (release baby path as on main); the release check gained dex needles as type descriptors (`Lorg/guardedsleep/app/devsound/DevSound;`, `NativeSoundEngine;`, `DevSoundStore;`, so `DevSoundHook` in main does not trip them) and a test that any file under `assets/sound` fails; `AesGcmCipher` moved to `platform/src/testDebug` (the app-level alert test uses an identity cipher). Not taken: a shared catch-all helper (three call sites, same policy stated in each), extra export-expiry triggers (D11 best effort holds).
- D45 [two-way] The Docker images copy only `crates/`, so the workspace member `tools/sound-lab` was missing there and the image builds and the gate failed in CI (PR 143); chose one `COPY tools/sound-lab` per Rust stage plus the server `.dockerignore` allowlist; alternatives: move it to `crates/sound-lab` (puts the host harness under the strict code-health profile, which only the owner can relax), or a separate workspace (second lockfile, no workspace clippy); why: smallest change, no gate policy touched.
- D46 [two-way] Mutation testing (10.2) found three survivors in the core's `GateObserver` and gaps in the collector, resampler and FFI façade; tests added (core zero survivors), and they exposed a phase bug in `resample` for ratios with `down % up != 1` (44.1k→16k, 8k→12k); fixed (`frac = p / up`). The scorer's 32k→16k path was never affected. Remaining sound-crate survivors (frontend, model, head; blackman shift is equivalent) are report-only.
- D47 [two-way, reconsider] Snippets: `DevSound` reduces the capture rate (usually 48 kHz) to 32 kHz in Kotlin by nearest-sample picks, without an anti-alias filter, so stored snippets carry some aliasing and jitter above about 8 kHz; kept for tonight (the model reads 0–8 kHz after the 32k→16k step); better: expose the Rust `resample` through the sound façade and call it in the worker.
- D48 [two-way] The core emits the notice from one helper (`send_noise_alert`) on the result of `send_app`, which now returns whether it pushed `SendData`; the missed-event replay and probes never emit it. In `DevSound` a period says `noiseEventSent` iff a notice time lies in [stretch start, period end] (the stretch start, not the 2 s lead-in, because the gate cannot fire earlier); notice times are kept 120 s. `onLinkVerified` and the relay's `linkState` are removed (nothing else used them); the baby model and the web client ignore the variant; alternative: `Option<f64>` return from a new `LinkOutput` type (more churn).
- D49 [two-way] CI dev APK: a new main-only job `dev-apk-build` (after the gate) builds with `GS_SOUND=1` and the model from `scripts/sound-model.sh`; `dev-apk` re-signs its artifact `guardedsleep-dev-sound-apk` instead of the gate's. The gate artifact is the debug APK (alpha is only the release flavor name), and `GS_SOUND=1` there would change what the emulator gate tests (classifier CPU load on the baby path under Doze) on every PR; building in `dev-apk` would run a build in the job that holds the signing key. Cost: one extra build per main push (about the gate's build time, run in parallel with nothing, the gate runs first). The licence notice is `tools/sound-notice/NOTICE.txt` (credit plus the committed Apache-2.0 text, simpler than a curl without a pinned hash), copied to `assets/sound/NOTICE.txt` by `sound-model.sh` and required by `debug-sound-check.sh`; the model cache (`actions/cache`) is only a download shortcut, the script re-verifies the SHA.

Human steps after the merge: connect the Pixel and the old phone (adb authorised) for card 9.1; `just install-android`; turn the switches on; check ciphertext with `adb shell run-as`; `adb pull` the export; decide the product follow-up.

- D18 [two-way] `GateObserver` is not exposed through the binding, so `SoundEngine` carries the gate (`gateSample(nowMs, rms)` returns `Loud(rms, stretchStartMs) | Quiet | None`); the Kotlin test fake ports the core rule (loud when the stretch lasted at least the hold with loud cover at least hold/2, quiet 2 s after the last loud sample); alternative: wait for an ffi export (stop rule, ffi is frozen); why: the collector can be driven and tested now, the Rust-backed engine swaps in by class name.
- D19 [two-way] The ring holds capture-rate mono samples (capacity for 50 s at 48 kHz, allocated only while Classify is on) and the snippet is resampled to 32 kHz when it is cut (nearest sample, no filter; the engine may resample better); alternative: a 32 kHz ring resampled on the audio thread; why: no arithmetic beyond a copy on the audio thread.
- D20 [two-way] Entry `startMs` is the wall time of the stretch start (not of the snippet start 2 s earlier), `durationMs` runs from the stretch start to the quiet edge; the snippet runs from stretch start - 2 s to the quiet edge, clipped to 30 s.
- D21 [two-way] (Changed by D29: a pause no longer drops the open period.) A pause (`NoisePaused`) drops an open period and feeds the gate nothing; the hold restarts on resume; the ring keeps filling (the audio thread does not know about pauses).
- D22 [two-way] Turning Classify off also turns Keep audio off (cascade); alternative: keep the flag but ignore it; why: the switch state always matches the effect.
- D23 [two-way] Store files are named `<storedAtMs>-<seq>.rep|.snd`, so retention, future-date and cap checks need no decryption; a file that fails its tag (lost key or torn write) is deleted with its pair, which for a lost key empties the store; a Keystore error that is not a bad tag keeps the data.
- D24 [two-way] The initial gate values reach the collector from the baby run's `LinkConfig` (`LinkController.announceToDevSound`), later changes from `NoiseGateChanged`; the collector sweeps at process start (init) and at every baby monitoring start.
- D25 [two-way] The export folder carries a `README.txt` with the D9 note; its time stamp lives in the DevSound DataStore file, a folder without a stamp is deleted at the next sweep.
- D26 [two-way] The reminder line is the notification's sub text (`setSubText`), so the monitoring text and channel stay unchanged; `MonitorService` re-notifies when the hook's `reminder` flow changes and sweeps hourly (baby, dev builds only). `PlatformServices.devSound` defaults to null. The `:app` release unit-test variant is enabled in `app/build.gradle.kts` (AGP 9 builds none by default) and its test registers `ComponentActivity` itself, because the release variant has no `ui-test-manifest`.
- D27 [two-way] 8.1 is done for the release listing rules and their self-test (`scripts/lib/release-check.test.mjs`, run by `just test` through `node --test scripts/lib/*.test.mjs`). The debug-APK check was written with 8.2 (D31).
- D28 [two-way] 7.1/7.2 live in `apps/android/app/src/testDebug/.../devsound/DevSoundNeverDelaysAlertTest.kt` (the debug collector is only visible there; `:test-fixtures` depends on `:platform`). `TestPhones.create` and `Acceptance.pairedAndConnected` take an optional `babyDevSound` hook for the baby. The blocking scorer waits until the test ends instead of 10 s, because a bounded block would only prove the worker queue, not the absence of a wait. The test was green at first run: it guards a regression. Red was shown by removing the try/catch in `RunListener.devSound`, which made the throwing hook fail the run. The harness does not wire `pcmSink` into media; the test feeds it by hand.
- D29 [two-way] Engine reshape: the gate rule lives only in the Rust `SoundCollector`. `SoundEngine` is `setParams(GateParams)`, `pause(paused, at)`, `sample(at, rms): SoundPeriod?`, `score(pcm, len): SoundResult`; Kotlin cuts `start..end` from its ring when a period is reported. The fake replays scripted periods (no Kotlin gate copy). Consequences: a capped period is written at the 30 s cap (D13 changes: its `durationMs` is `end - (start + 2 s)`, so 28 s for a snippet of 30 s); a pause is forwarded to Rust and no longer drops the open period (D21); `modelId` and `modelVersion` come in `SoundResult`; `noiseEventSent` is a heuristic (the link was verified no later than the stretch start plus the hold), because Rust does not report whether the alert fired (D9).
- D30 [two-way] Kotlin ties to the gate through `GateParams(threshold, holdMs)` and `ElapsedMs` instead of loose numbers. The link side calls the hook only through `DevSoundRelay` (`platform/.../link`), which wraps every call in try/catch and is a no-op without a hook; `LinkController` only constructs it, so its size and complexity are back at the old level.
- D31 [two-way] 8.2 wiring: `GS_SOUND=1` (Gradle property or environment, forwarded into the build container by `scripts/gradle.sh`) adds `platform/src/sound/kotlin` (`NativeSoundEngine`), the generated UniFFI Kotlin and the per-ABI `libguardedsleep_sound.so` to the DEBUG source set only; the JNA aar joins `debugImplementation`. `SoundEngineLoader` finds `NativeSoundEngine` by name and needs the `sound/model.onnx` asset; if the class, the library or the asset is absent the engine is unavailable and Classify stays off with "model missing" (D4). `scripts/sound-model.sh` also writes `assets/sound/model-kind.txt` (`yamnet` or `ced`), which picks the preprocessing; no head ships, so no `head.json`. `scripts/poc/debug-sound-check.sh` (D27, self-test `scripts/lib/debug-sound-check.test.mjs`) runs in `just build-android` when `GS_SOUND=1`: the library for arm64-v8a, exactly one `*.onnx`, `labels.csv`, no head file. JVM tests never load the library.
