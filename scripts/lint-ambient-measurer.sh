#!/usr/bin/env bash
# The ambient measurer (adapt-alert-volume-to-surroundings, "The measurer holds nothing") stays
# small and silent: no log, file or MediaRecorder in its two files, ten values and a fixed window,
# and no Android component (activity, service, receiver, provider) refers to it.
# AMBIENT_LINT_ROOT lets a test lint a temporary tree.
set -euo pipefail
root="${AMBIENT_LINT_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}"
media="$root/apps/android/platform/src/main/kotlin/org/guardedsleep/app/media"
files=("$media/AmbientMeasurer.kt" "$media/AudioRecordAmbientCapture.kt")
status=0
fail() { echo "lint-ambient-measurer: $1" >&2; status=1; }

for f in "${files[@]}"; do
  [ -f "$f" ] || { fail "missing ${f#"$root"/}"; continue; }
  # Comments are prose; the check is about code.
  code=$(grep -vE '^\s*(//|\*|/\*)' "$f" || true)
  if grep -qE '\b(Log|PocLog|Timber)\.|println\(|\bFile(Output|Input)?(Stream|Writer)?\(|openFileOutput|MediaRecorder\(|SharedPreferences|rememberSaveable|SavedStateHandle' <<<"$code"; then
    fail "${f#"$root"/}: a log, file, preference, saved-state or MediaRecorder use"
  fi
done
grep -q 'const val FRAMES = 10' "${files[0]}" || fail "the measurer must hold exactly ten frames (FRAMES = 10)"
grep -qE 'DoubleArray\(FRAMES\)' "${files[0]}" || fail "the measurer's only store is DoubleArray(FRAMES)"

# Only the platform wiring may name the measurer; a component class must not.
while IFS= read -r -d '' f; do
  case "$f" in "$media"/Ambient*|"$media"/AudioRecordAmbientCapture.kt) continue ;; esac
  if grep -qE '\b(AmbientMeasurer|AudioRecordAmbientCapture)\b' "$f" &&
    grep -qE ':\s*(\w+\.)*(Activity|ComponentActivity|AppCompatActivity|Service|LifecycleService|BroadcastReceiver|ContentProvider)\b' "$f"; then
    fail "${f#"$root"/}: a component class refers to the measurer"
  fi
done < <(find "$root/apps/android" -path '*/src/main/*' -name '*.kt' -print0)

# The band of a test alert is memory only (spec "Band cleared with the sheet"): no saved state
# may carry it, in any source file.
while IFS= read -r -d '' f; do
  if grep -E 'rememberSaveable|SavedStateHandle|putString|putInt|SharedPreferences|edit\(' "$f" |
    grep -qE 'StartVolume|testStartVolume'; then
    fail "${f#"$root"/}: the test start volume reaches saved state"
  fi
done < <(find "$root/apps/android" -path '*/src/main/*' -name '*.kt' -print0)

# Web: the measurer is the single getUserMedia site of the adapt-volume feature, and it neither
# records nor stores (spec web-client "web-keeps-nothing").
web="$root/apps/web/src/lib/platform/ambient-measurer.ts"
if [ -f "$web" ]; then
  code=$(grep -vE '^\s*(//|\*|/\*)' "$web" || true)
  if grep -qE 'MediaRecorder|ScriptProcessor|AudioWorklet|localStorage|sessionStorage|indexedDB|caches\.|console\.' <<<"$code"; then
    fail "apps/web ambient-measurer.ts: a recorder, worklet, storage or log use"
  fi
  if [ "$(grep -cE '[.]getUserMedia\(' <<<"$code")" -ne 1 ]; then
    fail "apps/web ambient-measurer.ts: exactly one getUserMedia call is allowed"
  fi
else
  fail "missing apps/web/src/lib/platform/ambient-measurer.ts"
fi

exit "$status"
