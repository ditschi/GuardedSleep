#!/usr/bin/env bash
# spike-sound-classification D27: a GS_SOUND=1 debug APK carries the classifier and nothing more. Fails
# unless the listing has lib/arm64-v8a/libguardedsleep_sound.so, exactly one *.onnx (assets/sound/model.onnx,
# fetched by scripts/sound-model.sh) assets/sound/labels.csv and assets/sound/NOTICE.txt (the YAMNet Apache-2.0 notice), and fails on a head file
# (assets/sound/head.json): no head ships, the results record no head win.
#   scripts/poc/debug-sound-check.sh   (DEBUG_APK overrides apps/android/app/build/outputs/apk/debug/*.apk)
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
APK="${DEBUG_APK:-$ROOT/apps/android/app/build/outputs/apk/debug/guardedsleep-debug.apk}"
[[ -f "$APK" ]] || {
	echo "debug-sound-check: $APK not found (run :app:assembleDebug with GS_SOUND=1)" >&2
	exit 2
}

listing="$(unzip -Z1 "$APK")"
fail=0
require_entry() {
	if ! grep -qxF "$1" <<<"$listing"; then
		echo "FAIL debug-sound-check — '$1' missing from the debug APK"
		fail=1
	fi
}
require_entry lib/arm64-v8a/libguardedsleep_sound.so
require_entry assets/sound/model.onnx
require_entry assets/sound/labels.csv
require_entry assets/sound/NOTICE.txt
onnx=$(grep -c '\.onnx$' <<<"$listing" || true)
if [[ "$onnx" -ne 1 ]]; then
	echo "FAIL debug-sound-check — expected exactly one .onnx, found $onnx"
	fail=1
fi
if grep -qE '(^|/)head\.json$' <<<"$listing"; then
	echo "FAIL debug-sound-check — head.json in the debug APK (no head ships)"
	fail=1
fi
[[ $fail -eq 0 ]] && echo "PASS debug-sound-check — sound library, one model, its labels and notice, no head"
exit $fail
