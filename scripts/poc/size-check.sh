#!/usr/bin/env bash
# AC-6 (ADR-015): the Rust core may add at most CORE_MAX_BYTES (15 MB) to the debug APK, counted
# as the stripped libguardedsleep_ffi.so for every packaged ABI.
# APK budget (openspec add-quality-gates): the whole debug APK may not exceed APK_MAX_BYTES.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
JNI="$ROOT/apps/android/core-bindings/src/main/jniLibs"
APK="${APK:-$ROOT/apps/android/app/build/outputs/apk/debug/guardedsleep-debug.apk}"
CORE_MAX_BYTES="${CORE_MAX_BYTES:-15728640}"
# Measured 2026-12-24: 38338786 bytes; the limit leaves about 20 %. The dev build with GS_SOUND=1
# (sound library and YAMNet model, job dev-apk-build) measured 61906430 bytes in CI on 2026-12-27;
# its first limit (58000000) came from a smaller local build and failed every CI build of that
# job. Its limit leaves about 20 % too.
apk_default=46000000
[[ "${GS_SOUND:-0}" != "1" ]] || apk_default=74000000
APK_MAX_BYTES="${APK_MAX_BYTES:-$apk_default}"

total=0
for so in "$JNI"/*/libguardedsleep_ffi.so; do
	size=$(stat -c %s "$so")
	echo "$(basename "$(dirname "$so")"): $size bytes"
	total=$((total + size))
done
echo "core total: $total bytes (limit $CORE_MAX_BYTES)"
if [[ $total -gt $CORE_MAX_BYTES ]]; then
	echo "FAIL AC-6 — core adds $total bytes"
	exit 1
fi
echo "PASS AC-6 — core adds $total bytes"

if [[ ! -f "$APK" ]]; then
	# shellcheck source=../lib/require.sh
	source "$ROOT/scripts/lib/require.sh"
	gs_unmet apk-size-check "the debug APK at $APK (run 'just build-android')"
fi
apk=$(stat -c %s "$APK")
echo "debug APK: $apk bytes (limit $APK_MAX_BYTES)"
if [[ $apk -gt $APK_MAX_BYTES ]]; then
	echo "FAIL size budget: the debug APK is $apk bytes"
	exit 1
fi
echo "PASS size budget: the debug APK is $apk bytes"
