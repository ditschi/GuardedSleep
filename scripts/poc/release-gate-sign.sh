#!/usr/bin/env bash
# Signs the R8 release APK with a throwaway key for the emulator gate (GATE_ONLY=release, add-android-release D4):
#   scripts/poc/release-gate-sign.sh [unsigned-apk] [signed-apk]
# The key pair is generated here, in a temporary directory outside the repository, and removed on every exit
# path; nothing of it is written to the repository or printed (AGENTS.md section 7.7). The signed APK is the
# unsigned release APK byte for byte apart from alignment and signature, so the gate tests what the release
# job builds. This key is NOT the release key: the gate APK is for the throwaway emulators only, never published.
# Tools: apksigner, zipalign and keytool from PATH, RELEASE_GATE_TOOLS (a directory) or the SDK in ANDROID_HOME
# when its zipalign is executable for this user (CI: the runner's SDK from setup-android, like the release job);
# otherwise the build image runs this script itself (RELEASE_GATE_IN_IMAGE=1 marks that run). The image's SDK
# is not executable for a rootful Docker uid, so the image path serves rootless local runs.
# Doc: https://developer.android.com/tools/apksigner
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
IN="${1:-$ROOT/apps/android/app/build/outputs/apk/release/guardedsleep-release-unsigned.apk}"
OUT_APK="${2:-$ROOT/target/release-gate/guardedsleep-release-gate.apk}"

# Selection: only the R8 release artifact, never the debug APK (debuggable, test CA, debug activities).
case "$(basename "$IN")" in
*-release-unsigned.apk) ;;
*)
	echo "release-gate-sign: '$IN' is not a *-release-unsigned.apk; the release gate takes the R8 release build only" >&2
	exit 2
	;;
esac
[[ -f "$IN" ]] || {
	echo "release-gate-sign: $IN not found (just build-android)" >&2
	exit 2
}
case "$(basename "$OUT_APK")" in
*-release-gate.apk) ;;
*)
	echo "release-gate-sign: the output must be named *-release-gate.apk so it cannot be taken for a release file" >&2
	exit 2
	;;
esac

if [[ -z "${RELEASE_GATE_TOOLS:-}" && -z "${RELEASE_GATE_IN_IMAGE:-}" && -n "${ANDROID_HOME:-}" ]] && command -v keytool >/dev/null 2>&1; then
	host_bt="$(find "$ANDROID_HOME/build-tools" -mindepth 1 -maxdepth 1 2>/dev/null | sort -V | tail -1 || true)"
	if [[ -n "$host_bt" && -x "$host_bt/zipalign" && -x "$host_bt/apksigner" ]]; then
		RELEASE_GATE_TOOLS="$host_bt"
	fi
fi

if [[ -z "${RELEASE_GATE_TOOLS:-}" && -z "${RELEASE_GATE_IN_IMAGE:-}" ]] && ! command -v apksigner >/dev/null 2>&1; then
	# shellcheck source=../lib/build-image.sh
	source "$ROOT/scripts/lib/build-image.sh"
	gs_ensure_build_image
	case "$IN" in "$ROOT"/*) ;; *)
		echo "release-gate-sign: with the build image the APK paths must be inside $ROOT" >&2
		exit 2
		;;
	esac
	case "$OUT_APK" in "$ROOT"/*) ;; *)
		echo "release-gate-sign: with the build image the APK paths must be inside $ROOT" >&2
		exit 2
		;;
	esac
	mkdir -p "$(dirname "$OUT_APK")"
	exec docker run --rm "${GS_DOCKER_USER_ARGS[@]}" -e RELEASE_GATE_IN_IMAGE=1 -v "$ROOT":/workspace -w /workspace \
		"$GS_BUILD_IMAGE" bash scripts/poc/release-gate-sign.sh "/workspace/${IN#"$ROOT"/}" "/workspace/${OUT_APK#"$ROOT"/}"
fi

if [[ -n "${RELEASE_GATE_TOOLS:-}" ]]; then
	PATH="$RELEASE_GATE_TOOLS:$PATH"
elif ! command -v apksigner >/dev/null 2>&1; then
	PATH="$(find "${ANDROID_HOME:-/opt/android-sdk}/build-tools" -mindepth 1 -maxdepth 1 | sort -V | tail -1):$PATH"
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
case "$work" in "$ROOT"/*)
	echo "release-gate-sign: the throwaway key directory must be outside the repository" >&2
	exit 2
	;;
esac
# A random password per run; it never leaves this process (a file, not an argument, so it is not in `ps`).
(umask 077 && head -c 24 /dev/urandom | base64 | tr -d '/+=\n' >"$work/pw")
keytool -genkeypair -keystore "$work/gate.p12" -storetype PKCS12 -storepass:file "$work/pw" -keypass:file "$work/pw" \
	-alias gate -keyalg EC -groupname secp256r1 -validity 2 -dname "CN=GuardedSleep release gate (throwaway)" >/dev/null 2>&1
mkdir -p "$(dirname "$OUT_APK")"
# zipalign before signing: alignment breaks signatures (same order as the release job).
zipalign -P 16 -f 4 "$IN" "$work/aligned.apk"
apksigner sign --ks "$work/gate.p12" --ks-type PKCS12 --ks-key-alias gate --ks-pass "file:$work/pw" \
	--out "$OUT_APK" "$work/aligned.apk"
apksigner verify "$OUT_APK"
echo "release-gate-sign: signed $(basename "$OUT_APK") with a throwaway key (removed)"
