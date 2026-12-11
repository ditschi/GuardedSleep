#!/usr/bin/env bash
# The emulator gate must test an APK that trusts the test CA only through the emulators' system store
# (scripts/poc/gate.sh install_system_ca), like the published APKs. An APK that embeds the CA
# (res/raw/gs_test_ca, built with GS_TEST_CA=1, see scripts/gradle.sh) hides a broken system-CA path.
# Under GS_STRICT=1 (CI) an embedded CA fails; locally it passes with a NOTE, so a phone test build still runs.
# Usage: scripts/poc/gate-apk-check.sh <apk>
set -euo pipefail

APK="${1:?usage: gate-apk-check.sh <apk>}"
[[ -f "$APK" ]] || {
	echo "gate-apk-check: $APK not found" >&2
	exit 2
}
# unzip -Z1 lists names only; a grep -q on a pipe under pipefail would fail on SIGPIPE once grep has
# matched and closed the pipe (a 37 MB APK lists far more than a pipe buffer), so capture the listing.
listing="$(unzip -Z1 "$APK")"
if grep -q '^res/raw/gs_test_ca' <<<"$listing"; then
	if [[ "${GS_STRICT:-}" == 1 ]]; then
		echo "FAIL gate-apk-check — res/raw/gs_test_ca is embedded in $APK; build without GS_TEST_CA" >&2
		exit 1
	fi
	echo "NOTE: $APK embeds the test CA (GS_TEST_CA=1); this run does not prove the system-CA path." >&2
	exit 0
fi
echo "PASS gate-apk-check — no test CA in $APK"
