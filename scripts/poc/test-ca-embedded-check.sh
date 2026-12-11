#!/usr/bin/env bash
# Fails when GS_TEST_CA is set but the debug APK lacks res/raw/gs_test_ca: the local phone opt-in
# (`GS_TEST_CA=1 just build-android` for a real phone against `just dev`) would then silently not trust
# the test server. Catching it in the build step names the cause (scripts/gradle.sh forwards GS_TEST_CA;
# app/build.gradle.kts embeds it). The emulator gate does not use it: its APK embeds no CA
# (scripts/poc/gate-apk-check.sh). Counterpart of no-test-ca-check.sh. Without GS_TEST_CA this check passes and does nothing.
# Usage: scripts/poc/test-ca-embedded-check.sh [apk]
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
APK="${1:-$ROOT/apps/android/app/build/outputs/apk/debug/guardedsleep-debug.apk}"
if [[ -z "${GS_TEST_CA:-}" ]]; then
	echo "SKIP test-ca-embedded-check — GS_TEST_CA is not set"
	exit 0
fi
[[ -f "$APK" ]] || {
	echo "test-ca-embedded-check: $APK not found" >&2
	exit 2
}
# unzip -Z1 lists names only; a grep -q on a pipe under pipefail would fail on SIGPIPE, so capture it.
listing="$(unzip -Z1 "$APK")"
if ! grep -q '^res/raw/gs_test_ca' <<<"$listing"; then
	echo "FAIL test-ca-embedded-check — GS_TEST_CA is set but $APK has no res/raw/gs_test_ca" >&2
	echo "  res/raw entries: $(grep '^res/raw/' <<<"$listing" | head -5 | tr '\n' ' ')" >&2
	exit 1
fi
echo "PASS test-ca-embedded-check — the test CA is embedded in $APK"
