#!/usr/bin/env bash
# ADR-016: test-only surfaces must not ship. Fails if the release APK still contains the debug launch activity, the audio
# injection receiver class or its intent action (manifest or dex), or if the merged manifest requests a permission
# (a <uses-permission> element, not an android:permission protection attribute) that is not in
# scripts/poc/release-permissions.txt (a dependency update must not add one silently). It also fails on a class of a
# tracker package (scripts/poc/release-trackers.txt), android:debuggable=true, and backup that is neither disabled nor
# narrowed by both dataExtractionRules and fullBackupContent. It also fails on a classifier in the listing (spike-sound-classification design §7): lib/*/libguardedsleep_sound.so, *.onnx, assets/sound/.
# The manifest rules read the text of `aapt2 dump xmltree --file AndroidManifest.xml`: RELEASE_CHECK_MANIFEST_TEXT names
# a file with that text (the self-test), otherwise aapt2 comes from RELEASE_CHECK_AAPT2, the Android SDK build-tools,
# PATH or, last, the build image (docker).
# RELEASE_CHECK_LISTING_ONLY=1 runs the listing rules alone (the self-test in scripts/lib/release-check.test.mjs).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
APK="${RELEASE_APK:-$ROOT/apps/android/app/build/outputs/apk/release/guardedsleep-release-unsigned.apk}"
# The devsound classes are debug-only. Descriptors end in ";" so the shared hook interface (DevSoundHook,
# in main) does not match. R8 may rename them, so this is a second line behind the listing rule.
FORBIDDEN=("DebugLaunchActivity" "DebugInjectReceiver" "org.guardedsleep.app.debug.INJECT_AUDIO"
	"Lorg/guardedsleep/app/devsound/DevSound;" "Lorg/guardedsleep/app/devsound/NativeSoundEngine;"
	"Lorg/guardedsleep/app/devsound/DevSoundStore;"
	"Lorg/guardedsleep/app/devsound/PcmPlayer;" "Lorg/guardedsleep/app/devsound/AudioTrackPlayer;")

[[ -f "$APK" ]] || {
	echo "release-check: $APK not found (run :app:assembleRelease)" >&2
	exit 2
}

# Class names prove nothing after R8, so only file names are checked.
listing_found=0
while IFS= read -r entry; do
	case "$entry" in
	lib/*/libguardedsleep_sound.so | *.onnx | assets/sound/*)
		echo "FAIL release-check — classifier file '$entry' in release APK"
		listing_found=1
		;;
	res/raw/gs_test_ca*)
		# The test CA of the wss test servers (scripts/dev-tls-cert.sh) is for the gate's debug APK only.
		echo "FAIL release-check — test CA '$entry' in release APK"
		listing_found=1
		;;
	esac
done < <(unzip -Z1 "$APK")
if [[ "${RELEASE_CHECK_LISTING_ONLY:-}" == "1" ]]; then
	[[ $listing_found -eq 0 ]] && echo "PASS release-check — no classifier files in the listing"
	exit $listing_found
fi

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
unzip -q -o "$APK" 'classes*.dex' AndroidManifest.xml -d "$TMP"
ALLOWED="$ROOT/scripts/poc/release-permissions.txt"

found=$listing_found
for needle in "${FORBIDDEN[@]}"; do
	# Dex stores UTF-8 (MUTF-8); the binary manifest stores UTF-16LE.
	utf16="$(printf '%s' "$needle" | iconv -f UTF-8 -t UTF-16LE | od -An -tx1 | tr -d ' \n')"
	if grep -aqF "$needle" "$TMP"/classes*.dex || od -An -tx1 "$TMP/AndroidManifest.xml" | tr -d ' \n' | grep -q "$utf16"; then
		echo "FAIL release-check — '$needle' present in release APK"
		found=1
	fi
done

# Trackers: dex descriptors start with "L" and use slashes.
while IFS= read -r pkg; do
	[[ -n "$pkg" ]] || continue
	if grep -aqF "L${pkg//./\/}/" "$TMP"/classes*.dex; then
		echo "FAIL release-check — tracker package '$pkg' in release APK"
		found=1
	fi
done < <(grep -vE '^\s*(#|$)' "$ROOT/scripts/poc/release-trackers.txt" | awk '{print $1}')

# aapt2 dump xmltree of the merged manifest; the Android SDK is not needed on the host when the build image is.
manifest_text() {
	if [[ -n "${RELEASE_CHECK_MANIFEST_TEXT:-}" ]]; then
		cat "$RELEASE_CHECK_MANIFEST_TEXT"
		return
	fi
	local aapt2="${RELEASE_CHECK_AAPT2:-}"
	if [[ -z "$aapt2" ]]; then
		local sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
		[[ -n "$sdk" ]] && aapt2="$(find "$sdk"/build-tools -mindepth 2 -maxdepth 2 -name aapt2 2>/dev/null | sort -V | tail -1 || true)"
	fi
	[[ -n "$aapt2" ]] || aapt2="$(command -v aapt2 || true)"
	if [[ -n "$aapt2" ]]; then
		"$aapt2" dump xmltree --file AndroidManifest.xml "$APK"
		return
	fi
	# shellcheck source=../lib/build-image.sh
	source "$ROOT/scripts/lib/build-image.sh"
	gs_ensure_build_image
	docker run --rm -v "$(dirname "$APK"):/in:ro" "$GS_BUILD_IMAGE" bash -c \
		'"$(ls -d "$ANDROID_HOME"/build-tools/*/aapt2 | sort -V | tail -1)" dump xmltree --file AndroidManifest.xml "/in/$0"' "$(basename "$APK")"
}
manifest="$(manifest_text)"
[[ -n "$manifest" ]] || {
	echo "release-check: could not read the merged manifest (aapt2 dump xmltree)" >&2
	exit 2
}

# Requested permissions only: the name attribute of <uses-permission> (and -sdk-23). An android:permission
# attribute on a component guards it and requests nothing.
actual="$(awk '
	$1 == "E:" { inperm = ($2 == "uses-permission" || $2 == "uses-permission-sdk-23") }
	inperm && /:name\(0x[0-9a-f]+\)=/ { match($0, /="[^"]*"/); print substr($0, RSTART + 2, RLENGTH - 3) }
' <<<"$manifest" | sort -u)"
allowed="$(grep -vE '^\s*(#|$)' "$ALLOWED" | sort -u)"
extra="$(comm -23 <(printf '%s\n' "$actual") <(printf '%s\n' "$allowed"))"
if [[ -n "$extra" ]]; then
	echo "FAIL release-check — permissions not in release-permissions.txt:"
	printf '%s\n' "$extra" | sed 's/^/  /'
	found=1
fi

# The release APK carries the one release id; .alpha and .dev would split installs, ratings and the update path (D7).
pkg="$(grep -oE 'package="[^"]*"' <<<"$manifest" | head -1 | sed 's/package="//; s/"$//' || true)"
if [[ "$pkg" != "org.guardedsleep.app" ]]; then
	echo "FAIL release-check — application id is '${pkg:-unknown}', the release APK must be org.guardedsleep.app"
	found=1
fi

attr() { grep -oE ":$1\(0x[0-9a-f]+\)=[^ ]+" <<<"$manifest" | head -1 | sed 's/.*)=//; s/"//g' || true; }
if [[ "$(attr debuggable)" == "true" ]]; then
	echo "FAIL release-check — android:debuggable=true in the release manifest"
	found=1
fi
# Backup: off, or on with both rule files (the rules exclude the pairing data, AGENTS.md section 7 rule 2).
if [[ "$(attr allowBackup)" != "false" && ( -z "$(attr dataExtractionRules)" || -z "$(attr fullBackupContent)" ) ]]; then
	echo "FAIL release-check — backup is allowed without dataExtractionRules and fullBackupContent"
	found=1
fi
[[ $found -eq 0 ]] && echo "PASS release-check — no test-only surfaces or trackers, permissions match the allow-list, not debuggable, backup excluded"
exit $found
