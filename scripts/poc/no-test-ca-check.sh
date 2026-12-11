#!/usr/bin/env bash
# Fails when an APK embeds the test CA of the wss test servers (res/raw/gs_test_ca, embedded by
# `GS_TEST_CA=1`, see scripts/gradle.sh). Only a local phone build (`GS_TEST_CA=1`) may carry it: the
# published dev APK and the release APK must not trust a CA whose key sits on a developer disk.
# Usage: scripts/poc/no-test-ca-check.sh <apk>
set -euo pipefail

APK="${1:?usage: no-test-ca-check.sh <apk>}"
[[ -f "$APK" ]] || {
	echo "no-test-ca-check: $APK not found" >&2
	exit 2
}
# unzip -Z1 lists names only; a grep -q on a pipe under pipefail would fail on SIGPIPE, so capture it.
listing="$(unzip -Z1 "$APK")"
if grep -q '^res/raw/gs_test_ca' <<<"$listing"; then
	echo "FAIL no-test-ca-check — res/raw/gs_test_ca is embedded in $APK" >&2
	exit 1
fi
echo "PASS no-test-ca-check — no test CA in $APK"
