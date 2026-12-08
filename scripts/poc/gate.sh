#!/usr/bin/env bash
# ADR-015/018 alpha gate, device part (AC-1 … AC-4, AC-10, AC-11 talk-back, AC-12 UI journey) on two Android emulators.
#
# Prerequisites (see scripts/poc/README.md; the CI workflow android-native.yml sets these up):
#   - two booted emulators (BABY_SERIAL, PARENT_SERIAL), debug APK at APK
#   - signaling server on host :8787 behind a TLS front on :8788 (wss://localhost:8788 via adb reverse), TURN (coturn) on host :3478 with user poc/poc
#     (two emulators cannot reach each other's 10.0.2.15 directly; media relays via the host)
#   - maestro on PATH (UI assertions and the AC-12 journey; mise pins it, local-gate.sh mounts it). Without
#     it only the log-based assertions run and the summary says "SKIPPED: gate-ui needs maestro"; under
#     GS_STRICT=1 (CI) a missing Maestro fails the gate.
#
# Env: DOZE_MINUTES (30), ALERT_MAX_MS (5000), HB_INTERVAL_MS (5000), ALARM_AFTER_MS (60000),
#      GATE_ONLY (ac1 | talk | ui | lan: stop after that phase; ui = install + the AC-12 journey only,
#      lan = install + the AC-13 offline LAN phase only),
#      GATE_SECRET_DIR (where the AC-12 code lives for the canary, see ac12),
#      GATE_UI_JOURNEY (1 = run AC-12 after AC-4, the default; 0 = skip it with a NOTE; CI sets 0 unless
#      dispatched with ui_journey, see gate-ui-journeys design §6a)
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
BABY="${BABY_SERIAL:-emulator-5554}"
PARENT="${PARENT_SERIAL:-emulator-5556}"
APK="${APK:-$ROOT/apps/android/app/build/outputs/apk/debug/guardedsleep-debug.apk}"
PKG=org.guardedsleep.app.dev
DEBUG_LAUNCH=org.guardedsleep.app.debug.DebugLaunchActivity
DEBUG_INJECT=org.guardedsleep.app.debug.DebugInjectReceiver
DEBUG_TALK=org.guardedsleep.app.debug.DebugTalkReceiver
INJECT_ACTION=org.guardedsleep.app.alpha.debug.INJECT_AUDIO
TALK_ACTION=org.guardedsleep.app.alpha.debug.TALK
AUDIO_STATE_ACTION=org.guardedsleep.app.alpha.debug.AUDIO_STATE
FLOWS="$ROOT/apps/android/maestro"
OUT="${OUT:-$ROOT/target/poc-gate}"
DOZE_MINUTES="${DOZE_MINUTES:-30}"
# Used in shell arithmetic below, which would evaluate an injected expression: integers only.
[[ "$DOZE_MINUTES" =~ ^[0-9]{1,3}$ ]] || {
	echo "gate: DOZE_MINUTES must be an integer (got '$DOZE_MINUTES')" >&2
	exit 2
}
ALERT_MAX_MS="${ALERT_MAX_MS:-5000}"
HB_INTERVAL_MS="${HB_INTERVAL_MS:-5000}"
ALARM_AFTER_MS="${ALARM_AFTER_MS:-60000}"
# The test servers speak TLS like release, so the mailbox is an `r:` entry (openspec add-offline-lan,
# "TLS for the test servers"): the TLS front listens on SIGNAL_PORT+1 and local-gate.sh runs
# `adb reverse` for it, so `localhost` (in the test certificate) reaches the host on both emulators.
TLS_PORT="${TLS_PORT:-$((${SIGNAL_PORT:-8787} + 1))}"
SIGNAL="${SIGNAL:-wss://localhost:$TLS_PORT}"
TURN_URL="${TURN_URL:-turn:10.0.2.2:3478}"

mkdir -p "$OUT"
: >"$OUT/summary.txt"
rm -f "$OUT"/logcat-history-*.txt

# Known test keys, so the log canary (scripts/poc/canary-scan.sh) can look for them in every log.
# shellcheck source=lib/canary.env
source "$ROOT/scripts/poc/lib/canary.env"
log() { echo "[gate] $*"; }
pass() { echo "PASS $1 — $2" | tee -a "$OUT/summary.txt"; }
# Quarantined checks (AGENTS.md §5.4, docs/ci-gates.md): check -> tracking issue. A quarantined check still
# runs; its failure is reported as QUARANTINED with the issue, fail returns 0 and the caller skips the rest.
declare -A QUARANTINE=()
fail() {
	if [[ -n "${QUARANTINE[$1]:-}" ]]; then
		echo "QUARANTINED $1 — $2 (does not fail the gate: ${QUARANTINE[$1]})" | tee -a "$OUT/summary.txt"
		dump_logs
		return 0
	fi
	echo "FAIL $1 — $2" | tee -a "$OUT/summary.txt"
	dump_logs
	exit 1
}
dump_logs() {
	adb -s "$BABY" logcat -d >"$OUT/logcat-baby.txt" 2>&1 || true
	adb -s "$PARENT" logcat -d >"$OUT/logcat-parent.txt" 2>&1 || true
}

# Epoch ms of the first GS_POC line matching a pattern, or empty.
event_time() {
	adb -s "$1" logcat -d -s GS_POC:I | grep -E "$2" | head -1 | grep -oE 't=[0-9]+' | head -1 | cut -d= -f2 || true
}

last_value() {
	adb -s "$1" logcat -d -s GS_POC:I | grep -E "$2" | tail -1 | grep -oE "$3=[0-9]+" | cut -d= -f2 || true
}

wait_event() {
	local serial=$1 pattern=$2 timeout_s=$3
	for _ in $(seq 1 "$timeout_s"); do
		[[ -n "$(event_time "$serial" "$pattern")" ]] && return 0
		sleep 1
	done
	return 1
}

# The HOST clock (Android's toybox date has no %N). The emulators' clocks can differ from it by
# about a second, so never compare it with a device log time; use device log times for that (AC-11).
device_now_ms() { date +%s%3N; }

# Strict runs (CI) fail without Maestro, local runs print SKIPPED and go on with the log assertions.
if command -v maestro >/dev/null; then
	HAVE_MAESTRO=1
elif [[ "${GS_STRICT:-0}" == 1 ]]; then
	echo "FAIL gate-ui — maestro is not on PATH and GS_STRICT=1 (mise install maestro; local-gate.sh mounts it)" | tee -a "$OUT/summary.txt"
	exit 1
else
	HAVE_MAESTRO=0
	echo "SKIPPED: gate-ui needs maestro (mise install maestro); AC-12 and the UI assertions do not run" | tee -a "$OUT/summary.txt"
fi

# maestro_run serial flow [KEY=VALUE...]: junit report next to the other gate output. Values go to the
# flow as -e; the flows never log them. --debug-output is deliberately not used (it would land in OUT).
maestro_run() {
	local serial=$1 flow=$2
	shift 2
	local envs=() kv t0
	for kv in "$@"; do envs+=(-e "$kv"); done
	t0="$(date +%s)"
	maestro_once "$serial" "$flow" "${envs[@]}" && return 0
	# A flow that dies within seconds never got to test the app: the first Maestro start on a fresh runner
	# installs its driver on the device and can lose that race. Run it once more (the flows are idempotent).
	[[ $(($(date +%s) - t0)) -lt 15 ]] || return 1
	log "maestro $flow on $serial died within seconds; running it once more"
	sleep 10
	maestro_once "$serial" "$flow" "${envs[@]}"
}
maestro_once() { # serial flow [-e KEY=VALUE...]
	local serial=$1 flow=$2 rc=0
	shift 2
	maestro --device "$serial" test "$@" --format junit \
		--output "$OUT/maestro-$(basename "$flow" .yaml)-$serial.xml" "$FLOWS/$flow" || rc=$?
	ensure_reverse "$serial"
	return "$rc"
}

# adbd drops an `adb reverse` rule together with the transport that set it. When an emulator reconnects to adb
# (a busy runner; a Maestro start is the usual moment), the app's wss://localhost:$TLS_PORT is refused from then
# on and its signaling never comes back (#203: the parent re-verified nothing after its Wi-Fi flap). local-gate.sh
# sets the rule once at boot, so set it again after every Maestro run.
ensure_reverse() { # serial
	adb -s "$1" reverse --list 2>/dev/null | grep -q "tcp:$TLS_PORT tcp:$TLS_PORT" && return 0
	log "adb reverse tcp:$TLS_PORT was gone on $1 (adb reconnected); setting it again"
	adb -s "$1" reverse "tcp:$TLS_PORT" "tcp:$TLS_PORT" >/dev/null 2>&1 || true
}

# Whole logcat of both emulators (no tail limit) after a failed Maestro attempt, so the lines before an adb
# drop are in poc-gate-results. Plain text on purpose: the canary scan reads every file in $OUT.
save_full_logcats() {
	local tag=$1 dev
	for dev in "$BABY" "$PARENT"; do
		adb -s "$dev" logcat -d >"$OUT/logcat-full-$tag-$dev.txt" 2>&1 || true
	done
}

# The flow's report says Maestro lost its driver or the adb transport, not that an assertion failed: "Unknown error"
# (CI run 19b7d692 and 7e282d82: the driver was force-stopped 1 s in, the 10 s wait never ran) or "Device server died"
# (run 47203854616: the driver's gRPC stream broke while the just-booted emulator applied DeviceConfig updates).
maestro_lost_driver() {
	local serial=$1 flow=$2
	grep -qE "Unknown error|Device server died" "$OUT/maestro-$(basename "$flow" .yaml)-$serial.xml" 2>/dev/null
}

maestro_assert() {
	local serial=$1 flow=$2
	if [[ "$HAVE_MAESTRO" != 1 ]]; then
		log "maestro not installed — skipping UI assertion $flow"
		return 0
	fi
	maestro_run "$serial" "$flow" && return 0
	save_full_logcats "$(basename "$flow" .yaml)-attempt1"
	# A lost driver says nothing about the screen, so run the flow once more. A real failed assertion reports
	# "Assertion is false", fails here at once and never retries.
	if maestro_lost_driver "$serial" "$flow"; then
		log "maestro lost its driver in $flow; running it once more"
		sleep 10
		maestro_run "$serial" "$flow" && return 0
		save_full_logcats "$(basename "$flow" .yaml)-attempt2"
		# A fresh emulator can lose the driver twice in a row while it settles: a last try after a pause.
		maestro_lost_driver "$serial" "$flow" || return 1
		log "maestro lost its driver in $flow again; last try after a pause"
		sleep 30
		maestro_run "$serial" "$flow" && return 0
		save_full_logcats "$(basename "$flow" .yaml)-attempt3"
		return 1
	fi
	return 1
}

# Starts monitoring as if paired (debug-only activity, DUMP permission: adb shell only). An optional
# fourth argument replaces the mailbox list (AC-13: the LAN entry, with or without the relay).
launch() {
	local serial=$1 role=$2 psk=$3 urls="${4:-$SIGNAL}"
	adb -s "$serial" shell am start -n "$PKG/$DEBUG_LAUNCH" \
		--es role "$role" --es psk_b64url "$psk" --es signal_urls "$urls" \
		--es turn_url "$TURN_URL" --es turn_user poc --es turn_pass poc --es relay_only true \
		--es auto_listen true --es talk_volume high --es heartbeat_interval_ms "$HB_INTERVAL_MS" --es alarm_after_ms "$ALARM_AFTER_MS" --es noise_hold_ms "${NOISE_HOLD_MS:-500}" >/dev/null
}

# First event time (epoch ms) matching a pattern with t > $3, or empty.
event_after() {
	adb -s "$1" logcat -d -s GS_POC:I | grep -E "$2" | grep -oE 't=[0-9]+' | cut -d= -f2 | awk -v t="$3" '$1 > t { print; exit }' || true
}

wait_event_after() {
	local serial=$1 pattern=$2 since=$3 timeout_s=$4
	for _ in $(seq 1 "$timeout_s"); do
		[[ -n "$(event_after "$serial" "$pattern" "$since")" ]] && return 0
		sleep 1
	done
	return 1
}

# AC-13's a host port reaches the baby emulator's own LAN listener (see ac13); idempotent.
LAN_HOST_PORT=18890 # not SIGNAL_PORT (18787), its TLS front (18788) or the TURN ports
lan_unredir() { adb -s "$BABY" emu redir del "tcp:$LAN_HOST_PORT" >/dev/null 2>&1 || true; }

reset_app() {
	adb -s "$1" shell am force-stop "$PKG"
	# Keep what is about to be cleared: the log canary scans every phase, not only the last one.
	adb -s "$1" logcat -d >>"$OUT/logcat-history-$1.txt" 2>&1 || true
	adb -s "$1" logcat -c
}

restore_power() {
	lan_unredir
	for s in "$BABY" "$PARENT"; do
		adb -s "$s" shell dumpsys deviceidle unforce >/dev/null 2>&1 || true
		adb -s "$s" shell dumpsys battery reset >/dev/null 2>&1 || true
	done
}
trap 'restore_power; dump_logs' EXIT

# --- AC-12: UI journey on two emulators (gate-ui-journeys) ---------------------------------------
# Both devices go through onboarding in the real UI, take the gate's own relay and TURN from Settings ->
# Advanced, the baby shows its code as text, the parent pastes it, then a test alert and a stop. The
# code is a pairing secret of throwaway emulators: it is read from the baby's screen into a shell
# variable (uiautomator over adb, no dump file), reaches the parent flow as a Maestro env value and
# the host log canary through a mode-0600 file in $GATE_SECRET_DIR, which is NOT under $OUT (CI uploads
# OUT) and which local-gate.sh deletes after the canary. Nothing here prints the code or runs under xtrace.
SECRET_DIR="${GATE_SECRET_DIR:-$ROOT/target/poc-gate-secret}"
grant_all() { # serial: what the journey's system dialogs would ask for, so none of them appears
	local s=$1 perm
	for perm in RECORD_AUDIO POST_NOTIFICATIONS CAMERA; do
		adb -s "$s" shell pm grant "$PKG" "android.permission.$perm" >/dev/null 2>&1 || true
	done
	adb -s "$s" shell appops set "$PKG" USE_FULL_SCREEN_INTENT allow >/dev/null 2>&1 || true
	adb -s "$s" shell dumpsys deviceidle whitelist "+$PKG" >/dev/null 2>&1 || true
	# Two emulators plus Maestro starve each other: an "isn't responding" dialog would cover the app. This
	# is the platform's switch for test devices (dismiss-system-dialogs.yaml answers one that still appears).
	adb -s "$s" shell settings put global hide_error_dialogs 1 >/dev/null 2>&1 || true
	adb -s "$s" shell input keyevent KEYCODE_WAKEUP
	adb -s "$s" shell wm dismiss-keyguard >/dev/null 2>&1 || true
}
ui_clear() { # serial: a clean app, so no saved pairing leaks into the next phase
	adb -s "$1" shell am force-stop "$PKG"
	adb -s "$1" logcat -d >>"$OUT/logcat-history-$1.txt" 2>&1 || true
	adb -s "$1" shell pm clear "$PKG" >/dev/null
	adb -s "$1" logcat -c
}
# Prints the invite shown on the baby's screen (the node tagged baby_pair_code_text), nothing else.
read_baby_code() {
	local xml node
	xml="$(adb -s "$BABY" exec-out uiautomator dump /dev/tty 2>/dev/null)" || return 1
	node="$(printf '%s' "$xml" | grep -o '<node[^>]*resource-id="baby_pair_code_text"[^>]*>' | head -1)"
	# uiautomator quotes the attribute with ' when the text contains " (an invite is JSON), else with ".
	local text
	text="$(printf '%s' "$node" | sed -n "s/.* text='\([^']*\)' resource-id=.*/\1/p")"
	[[ -n "$text" ]] || text="$(printf '%s' "$node" | sed -n 's/.* text="\([^"]*\)" resource-id=.*/\1/p')"
	printf '%s' "$text" | sed 's/&quot;/"/g; s/&lt;/</g; s/&gt;/>/g; s/&apos;/'"'"'/g; s/&amp;/\&/g'
}
# journey-setup starts from a cleared app, so it can simply run again: a fresh Maestro driver start on a busy
# host sometimes dies in the first seconds (device offline for a moment), which says nothing about the app.
maestro_setup() { # serial role_tag
	maestro_run "$1" journey-setup.yaml ROLE_TAG="$2" "RELAY=$SIGNAL" "TURN=$TURN_URL" TURN_USER=poc TURN_PASS=poc && return 0
	# This flow carries no pairing material (relay URL, the gate's TURN test user), so its error lines may be shown.
	grep -hE "ERROR|Exception" /root/.maestro/tests/*/maestro.log 2>/dev/null | tail -4 | cut -c1-260 || true
	# A busy runner can drop an emulator off adb for a moment ("device offline"); wait for it and run the
	# flow once more, it starts from a cleared app.
	log "journey-setup failed on $1; waiting for the device and retrying once"
	timeout 180 adb -s "$1" wait-for-device || true
	sleep 20
	maestro_run "$1" journey-setup.yaml ROLE_TAG="$2" "RELAY=$SIGNAL" "TURN=$TURN_URL" TURN_USER=poc TURN_PASS=poc
}
ac12() {
	[[ "$HAVE_MAESTRO" == 1 ]] || {
		log "AC-12 skipped: no maestro"
		return 0
	}
	local t_start code
	t_start="$(date +%s)"
	log "AC-12 UI journey: onboarding, own relay and TURN, pairing by pasted code"
	for s in "$BABY" "$PARENT"; do
		ui_clear "$s"
		grant_all "$s"
	done
	maestro_setup "$BABY" role_baby || fail AC-12 "baby onboarding or Settings failed"
	maestro_setup "$PARENT" role_parent || fail AC-12 "parent onboarding or Settings failed"
	# Owner exception (gate-ui-journeys design §2): both emulators are 10.0.2.15, so ICE only connects through
	# the gate's TURN, which the journey set in Settings. The UI has no relay-only switch; this debug-only
	# extra of DebugLaunchActivity sets that one network knob in the running app process (no URL, TURN,
	# key or pairing), nothing else of the journey bypasses the UI.
	for s in "$BABY" "$PARENT"; do
		adb -s "$s" shell am start -n "$PKG/$DEBUG_LAUNCH" --es relay_only true >/dev/null
	done
	maestro_run "$BABY" journey-baby-code.yaml || fail AC-12 "baby did not show its code as text"
	code="$(read_baby_code)" || code=""
	[[ "$code" == \{* ]] || fail AC-12 "the baby's code could not be read from the screen"
	# For the host log canary only; deleted by local-gate.sh after the scan.
	(umask 077 && mkdir -p "$SECRET_DIR" && printf '%s' "$code" >"$SECRET_DIR/code")
	# Owned by the repository's owner (rootful Docker runs this as root), or the host cannot read or delete it.
	chown -R "$(stat -c '%u:%g' "$ROOT")" "$SECRET_DIR" 2>/dev/null || true
	maestro_run "$PARENT" journey-parent-pair.yaml "CODE=$code" || {
		code=""
		fail AC-12 "the parent could not paste the code or never showed the monitor"
	}
	code=""
	wait_event "$BABY" 'pairing_verified' 60 || fail AC-12 "baby did not verify pairing"
	wait_event "$PARENT" 'pairing_verified' 60 || fail AC-12 "parent did not verify pairing"
	maestro_assert "$BABY" assert-verified-baby.yaml || fail AC-12 "baby UI not verified"
	maestro_assert "$PARENT" assert-verified.yaml || fail AC-12 "parent UI not verified"
	maestro_run "$PARENT" journey-test-alert.yaml || fail AC-12 "test alert did not reach the parent screen"
	maestro_run "$PARENT" journey-stop-parent.yaml || fail AC-12 "Stop monitoring did not return to the home screen"
	# The signaling log assertion (two members joined this window) is local-gate.sh's, it owns docker.
	echo "$t_start $(date +%s)" >"$OUT/ac12-window.txt"
	for s in "$BABY" "$PARENT"; do ui_clear "$s"; done
	pass AC-12 "two emulators paired through the UI (own relay and TURN from Settings, pasted code), test alert and stop"
}

log "installing $APK"
for s in "$BABY" "$PARENT"; do
	# A reused emulator (KEEP_ENV=1) may hold a build signed with another debug key.
	adb -s "$s" uninstall "$PKG" >/dev/null 2>&1 || true
	# A just-booted emulator under load can drop the package service for a moment (Broken pipe): retry.
	for attempt in 1 2 3 4; do
		adb -s "$s" install -r -g "$APK" >/dev/null && break
		[[ $attempt -lt 4 ]] || fail install "adb install failed on $s four times"
		sleep 15
	done
	# Android 14+: full-screen intents need explicit consent; the test device grants it via appops.
	adb -s "$s" shell appops set "$PKG" USE_FULL_SCREEN_INTENT allow || true
	adb -s "$s" shell settings put global stay_on_while_plugged_in 0
	adb -s "$s" shell input keyevent KEYCODE_WAKEUP
	adb -s "$s" shell wm dismiss-keyguard || true
	reset_app "$s"
done

if [[ "${GATE_ONLY:-}" == ui ]]; then
	ac12
	cat "$OUT/summary.txt"
	exit 0
fi

# --- AC-13: offline LAN (add-offline-lan 4.1) ---------------------------------------------------------
# Both emulators share the host network namespace and each has its own slirp NAT (both 10.0.2.15), so
# no direct emulator-to-emulator path exists. `adb emu redir` maps host 127.0.0.1:$LAN_HOST_PORT to the baby's
# listener (guest port 8787); the parent dials it as ws://10.0.2.2:<port> (RFC 1918, so the guarded
# connection factory accepts it) and the baby sees that peer as 10.0.2.2 (slirp's gateway, also RFC 1918).
# Media still relays through the gate's TURN (host candidates of two 10.0.2.15 cannot meet); it stands in
# for the LAN wire. No app code logs the listener, so "the listener is bound" is proven from outside: the
# redir keeps a socket open only if the guest accepts it (a refused redir closes at once).
# Not here (covered elsewhere, add-offline-lan tasks 4.1): browser parent with mDNS candidates (multicast
# does not cross slirp; the bridge refuses loopback targets), DHCP change, Android-to-Android pairing by UI.
lan_listener_up() { # host-side probe through the redir: the baby listener accepts the socket and holds it
	local rc=0
	timeout 2 bash -c "exec 3<>/dev/tcp/127.0.0.1/$LAN_HOST_PORT; sleep 4" 2>/dev/null || rc=$?
	[[ $rc -eq 124 ]] # still open at the timeout; a refused or reset socket ends sooner
}
ac13_start() { # urls: both units from a clean app on the LAN entry (and the relay if the list names it)
	local urls=$1
	reset_app "$BABY"
	reset_app "$PARENT"
	launch "$BABY" baby "$PSK" "$urls"
	wait_event "$BABY" 'session_start' 30 || fail AC-13 "the baby session did not start"
	local up=0
	for _ in $(seq 1 20); do
		lan_listener_up && up=1 && break
		sleep 1
	done
	[[ $up == 1 ]] || fail AC-13 "the baby's LAN listener is not reachable through the redir (listener not bound)"
	launch "$PARENT" parent "$PSK" "$urls"
	wait_event "$BABY" 'pairing_verified' 90 || fail AC-13 "baby did not verify pairing over the LAN entry"
	wait_event "$PARENT" 'pairing_verified' 30 || fail AC-13 "parent did not verify pairing over the LAN entry"
}
ac13_cry() { # since: a noise alert reaches the parent after this time
	local since=$1
	adb -s "$BABY" shell am broadcast -a "$INJECT_ACTION" \
		-n "$PKG/$DEBUG_INJECT" --ef rms 0.6 --el duration_ms 3000 >/dev/null
	wait_event_after "$PARENT" 'alert .*kind=noise' "$since" 30
}
ac13() {
	local lan="ws://10.0.2.2:$LAN_HOST_PORT" t0 t_elapsed
	log "AC-13 offline LAN: redirecting host :$LAN_HOST_PORT to the baby listener"
	local redir
	redir="$(adb -s "$BABY" emu redir add "tcp:$LAN_HOST_PORT:8787" 2>&1)" || redir="KO adb failed"
	[[ "$redir" != *KO* ]] || fail AC-13 "adb emu redir add failed: $redir"
	for s in "$BABY" "$PARENT"; do
		adb -s "$s" shell input keyevent KEYCODE_WAKEUP
	done

	log "AC-13a no internet mailbox: the LAN entry alone"
	ac13_start "$lan"
	t0="$(device_now_ms "$PARENT")"
	ac13_cry "$((t0 - 1000))" || fail AC-13 "no noise alert on the parent over the LAN entry alone"
	pass AC-13a "paired over ws://10.0.2.2 only (no relay mailbox), the baby's LAN listener bound, a cry reached the parent"

	log "AC-13b uplink lost: the signaling server goes away for both units"
	ac13_start "$SIGNAL,$lan"
	for s in "$BABY" "$PARENT"; do
		adb -s "$s" reverse --remove "tcp:$TLS_PORT" >/dev/null || fail AC-13 "could not remove the relay reverse on $s"
	done
	t0="$(device_now_ms "$PARENT")"
	sleep 180
	if [[ -n "$(event_after "$PARENT" 'alert .*kind=link_lost' "$t0")" ]]; then
		for s in "$BABY" "$PARENT"; do ensure_reverse "$s"; done
		fail AC-13 "link_lost within 3 min of losing the uplink although the LAN path was up"
	fi
	t_elapsed="$(($(device_now_ms "$PARENT") - t0))"
	ac13_cry "$t0" || {
		for s in "$BABY" "$PARENT"; do ensure_reverse "$s"; done
		fail AC-13 "no noise alert on the parent after the uplink was lost"
	}
	for s in "$BABY" "$PARENT"; do ensure_reverse "$s"; done
	pass AC-13b "uplink lost for ${t_elapsed} ms: no link_lost (alarm at ${ALARM_AFTER_MS} ms), a cry still reached the parent"

	lan_unredir
	reset_app "$BABY"
	reset_app "$PARENT"
}

# GATE_ONLY=lan runs the install and the offline LAN phase only.
if [[ "${GATE_ONLY:-}" == lan ]]; then
	PSK="$GATE_PSK"
	ac13
	cat "$OUT/summary.txt"
	exit 0
fi

# --- AC-1: pairing through the core; a different PSK never meets the peer (v3: PSK-derived rooms) ---
PSK="$GATE_PSK"
log "AC-1a different PSKs derive different rooms"
launch "$BABY" baby "$PSK"
launch "$PARENT" parent "$GATE_PSK_OTHER"
sleep 60
if adb -s "$BABY" logcat -d -s GS_POC:I | grep -q 'pairing_verified' || adb -s "$PARENT" logcat -d -s GS_POC:I | grep -q 'pairing_verified'; then
	fail AC-1 "devices with different PSKs verified"
fi
wait_event "$PARENT" 'state .*cause=peer_absent' 60 || fail AC-1 "parent did not report cause peer_absent"
maestro_assert "$PARENT" assert-peer-absent.yaml || fail AC-1 "peer_absent not visible in parent UI"
reset_app "$BABY"
reset_app "$PARENT"

log "AC-1b matching PSK"
launch "$BABY" baby "$PSK"
launch "$PARENT" parent "$PSK"
wait_event "$BABY" 'pairing_verified' 90 || fail AC-1 "baby did not verify pairing"
wait_event "$PARENT" 'pairing_verified' 30 || fail AC-1 "parent did not verify pairing"
maestro_assert "$BABY" assert-verified-baby.yaml || fail AC-1 "baby UI not verified"
maestro_assert "$PARENT" assert-verified.yaml || fail AC-1 "parent UI not verified"
pass AC-1 "pairing verified with shared PSK; different PSKs never meet (parent reports peer_absent)"

# GATE_ONLY=ac1 stops after the pairing scenario and its UI assertions (fast loop for the flows).
if [[ "${GATE_ONLY:-}" == ac1 ]]; then
	cat "$OUT/summary.txt"
	exit 0
fi

# --- AC-11: talk-back (add-talk-back task 5.1) ------------------------------------------------------
# The baby unit plays at its highest talk level (`talk_volume high`, see `launch`). The parent holds
# the talk for 5 s; the baby's talk receiver counts RTP packets (GS_POC `talk_rtp`, ~1 Hz) and logs the
# lease (`talk_playback`) and the alarm stream (`alarm_volume`). The emulators have no acoustic path
# from the speaker back to the microphone, so "no noise alert" proves the noise pause and the
# acknowledgement, not the room; the injected cry of AC-3 is the only sound source.
audio_state() { # serial tag: asks the debug receiver to log the device's audio facts
	adb -s "$1" shell am broadcast -a "$AUDIO_STATE_ACTION" -n "$PKG/$DEBUG_TALK" --es tag "$2" >/dev/null
	sleep 1
}
audio_line() { # serial tag: that log line without the time stamp
	adb -s "$1" logcat -d -s GS_POC:I | grep -E "audio_state t=[0-9]+ tag=$2( |$)" | tail -1 | sed -E 's/^.*audio_state t=[0-9]+ tag=[A-Za-z0-9_]+ ?//'
}
talk_press() { # pressed (true|false)
	adb -s "$PARENT" shell am broadcast -a "$TALK_ACTION" -n "$PKG/$DEBUG_TALK" --ez pressed "$1" >/dev/null
}

ac11() {
	# The emulators' clocks and this host's differ by up to a few hundred ms: event windows get slack.
	local SKEW_MS=1000
	log "AC-11 talk-back: a 5 s talk at the highest level"
	audio_state "$PARENT" before
	audio_state "$BABY" before
	# Press and release are timed by the parent's own log (`talk_button`), so parent-side windows use
	# the parent clock; baby-side windows get SKEW_MS of slack for the clock difference between the units.
	local PREV
	PREV="$(adb -s "$PARENT" logcat -d -s GS_POC:I | { grep -E 'talk_button t=[0-9]+ pressed=' || true; } | tail -1 | grep -oE 't=[0-9]+' | cut -d= -f2 || true)"
	talk_press true
	wait_event_after "$PARENT" 'talk_button t=[0-9]+ pressed=true' "${PREV:-0}" 10 || fail AC-11 "the press did not reach the parent"
	T_PRESS="$(event_after "$PARENT" 'talk_button t=[0-9]+ pressed=true' "${PREV:-0}")"
	wait_event_after "$PARENT" 'talk t=[0-9]+ state=talking' "$((T_PRESS - SKEW_MS))" 20 || fail AC-11 "parent never reached 'talking' (denied, no answer or no microphone)"
	wait_event_after "$BABY" 'talk_playback t=[0-9]+ enabled=true' "$((T_PRESS - SKEW_MS))" 10 || fail AC-11 "baby did not open the playback lease"
	T_ON="$(event_after "$BABY" 'talk_playback t=[0-9]+ enabled=true' "$((T_PRESS - SKEW_MS))")"
	T_GRANTED="$(event_after "$PARENT" 'talk t=[0-9]+ state=talking' "$((T_PRESS - SKEW_MS))")"
	sleep 5
	talk_press false
	wait_event_after "$PARENT" 'talk_button t=[0-9]+ pressed=false' "$T_PRESS" 10 || fail AC-11 "the release did not reach the parent"
	T_RELEASE="$(event_after "$PARENT" 'talk_button t=[0-9]+ pressed=false' "$T_PRESS")"
	wait_event_after "$PARENT" 'talk t=[0-9]+ state=ended' "$((T_RELEASE - 1))" 10 || fail AC-11 "parent did not report the end of the talk"
	wait_event_after "$BABY" 'talk_playback t=[0-9]+ enabled=false' "$((T_RELEASE - SKEW_MS))" 10 || fail AC-11 "baby did not close the playback lease"
	T_OFF="$(event_after "$BABY" 'talk_playback t=[0-9]+ enabled=false' "$((T_RELEASE - SKEW_MS))")"
	# The noise window runs to 5 s after the talk; the last packet counts need a few polls after the grace.
	sleep 9
	audio_state "$PARENT" after
	audio_state "$BABY" after

	HELD=$((T_RELEASE - T_GRANTED))
	LEASE=$((T_OFF - T_ON))
	log "AC-11 held ${HELD} ms after the grant, lease ${LEASE} ms (grant→lease $((T_ON - T_GRANTED)) ms)"
	[[ $LEASE -le 30000 ]] || fail AC-11 "the playback lease lasted ${LEASE} ms (limit 30000)"

	# RTP only inside the grant: packet growth of the baby's talk receiver between two polls is a
	# violation when both polls lie before the lease opened or after its grace ended (1.5 s).
	SERIES="$(adb -s "$BABY" logcat -d -s GS_POC:I | grep 'talk_rtp ' | sed -E 's/.*t=([0-9]+) packets=([0-9]+).*/\1 \2/')"
	read -r OUTSIDE INSIDE < <(echo "$SERIES" | awk -v on="$T_ON" -v off="$T_OFF" -v lo=$((T_PRESS - 8000)) -v hi=$((T_RELEASE + 9000)) '
		$1 < lo || $1 > hi { next }
		{ if (have && $2 > pp) { if ($1 <= on || pt >= off + 1500) bad += $2 - pp; else ins += $2 - pp }
		  pp = $2; pt = $1; have = 1 }
		END { printf "%d %d\n", bad + 0, ins + 0 }')
	log "AC-11 talk RTP packets: ${INSIDE} inside the grant, ${OUTSIDE} outside"
	[[ $OUTSIDE -eq 0 ]] || fail AC-11 "talk RTP reached the baby outside the grant (${OUTSIDE} packets)"
	[[ $INSIDE -ge 10 ]] || fail AC-11 "almost no talk RTP inside the grant (${INSIDE} packets)"

	# The baby's own warning for talk audio without a grant must stay quiet (the poll that raises it
	# is what the packet counts above are read from).
	if [[ -n "$(event_after "$BABY" 'security_warning t=[0-9]+ key=talk_audio_outside_grant' 0)" ]]; then
		fail AC-11 "the baby raised talk_audio_outside_grant"
	fi

	# The parent's talk sender sends nothing outside a talk: its packet counter (GS_POC talk_out, every
	# 5 s) grows only between the press and the release plus a short tail, and the line is inactive.
	OUT_SERIES="$(adb -s "$PARENT" logcat -d -s GS_POC:I | grep 'talk_out ' | sed -E 's/.*t=([0-9]+) .*packets_sent=([0-9]+).*/\1 \2/')"
	SENT_OUTSIDE="$(echo "$OUT_SERIES" | awk -v lo="$T_PRESS" -v hi="$T_RELEASE" '
		{ if (have && $2 > pp && ($1 <= lo || pt >= hi + 2000)) bad += $2 - pp; pp = $2; pt = $1; have = 1 }
		END { print bad + 0 }')"
	log "AC-11 parent talk sender: ${SENT_OUTSIDE} packets sent outside a talk"
	[[ $SENT_OUTSIDE -eq 0 ]] || fail AC-11 "the parent sent talk RTP outside a talk (${SENT_OUTSIDE} packets)"
	if adb -s "$PARENT" logcat -d -s GS_POC:I | grep 'talk_out ' | grep -q 'active=true' ; then
		log "AC-11 note: the talk line was active at a poll (inside the talk window)"
	fi

	# No recording outside a talk: the parent's AudioRecord starts after the press and has stopped
	# after the release (logcat with epoch time stamps, ms).
	REC="$(adb -s "$PARENT" logcat -d -v epoch | grep 'doAudioRecordStateCallback' | sed -E 's/^ *([0-9]+)\.([0-9]{3}).*(START|STOP).*/\1\2 \3/')"
	REC_EARLY="$(echo "$REC" | awk -v t="$T_PRESS" '$2 == "START" && $1 < t - 500 { n++ } END { print n + 0 }')"
	REC_LATE="$(echo "$REC" | awk -v t="$T_RELEASE" '$2 == "STOP" && $1 >= t - 500 { n++ } END { print n + 0 }')"
	REC_OPEN="$(echo "$REC" | awk '{ s = $2 } END { print s }')"
	log "AC-11 parent AudioRecord: ${REC_EARLY} start(s) before the press, ${REC_LATE} stop(s) after the release, last event ${REC_OPEN:-none}"
	[[ $REC_EARLY -eq 0 ]] || fail AC-11 "the parent's AudioRecord started before the press"
	[[ $REC_LATE -ge 1 && "$REC_OPEN" == STOP ]] || fail AC-11 "the parent's AudioRecord was not stopped after the talk"

	# No noise alert on the parent from the press to 5 s after the release.
	T_NOISE="$(event_after "$PARENT" 'alert .*kind=noise' "$T_PRESS")"
	if [[ -n "$T_NOISE" && $T_NOISE -le $((T_RELEASE + 5000)) ]]; then
		fail AC-11 "a noise alert reached the parent during or within 5 s after the talk"
	fi

	# The alarm stream: every change (`phase=set`; older builds logged `phase=raised`) has its restore,
	# and the index is the one from before the talk. The talk volume may lower the stream as well as
	# raise it (alpha-field-test-feedback design §4).
	RAISED="$(adb -s "$BABY" logcat -d -s GS_POC:I | grep -E 'alarm_volume .*phase=(raised|set) ' | grep -oE 't=[0-9]+' | cut -d= -f2 | awk -v t="$((T_PRESS - SKEW_MS))" '$1 > t' | wc -l || true)"
	RESTORED_BAD="$(adb -s "$BABY" logcat -d -s GS_POC:I | { grep 'alarm_volume .*phase=restored' || true; } | awk -v t="$((T_PRESS - SKEW_MS))" '{ match($0, /t=[0-9]+/); if (substr($0, RSTART + 2, RLENGTH - 2) > t) { match($0, /previous=[0-9-]+/); p = substr($0, RSTART + 9, RLENGTH - 9); match($0, /now=[0-9-]+/); n = substr($0, RSTART + 4, RLENGTH - 4); if (p != n) bad++ } } END { print bad + 0 }')"
	RESTORED="$(adb -s "$BABY" logcat -d -s GS_POC:I | grep 'alarm_volume .*phase=restored' | grep -oE 't=[0-9]+' | cut -d= -f2 | awk -v t="$((T_PRESS - SKEW_MS))" '$1 > t' | wc -l || true)"
	log "AC-11 alarm stream: ${RAISED} change(s), ${RESTORED} restore(s), ${RESTORED_BAD} restored to another index"
	[[ $RAISED -eq $RESTORED && $RESTORED_BAD -eq 0 ]] || fail AC-11 "the alarm stream was not restored after the talk"
	B_BEFORE="$(audio_line "$BABY" before)"
	B_AFTER="$(audio_line "$BABY" after)"
	log "AC-11 baby audio before: ${B_BEFORE}; after: ${B_AFTER}"
	[[ -n "$B_BEFORE" && "$B_BEFORE" == "$B_AFTER" ]] || fail AC-11 "the baby's audio state changed over the talk"

	# The parent's alert output and level are unchanged (audio mode, alarm index, speaker route).
	P_BEFORE="$(audio_line "$PARENT" before)"
	P_AFTER="$(audio_line "$PARENT" after)"
	log "AC-11 parent audio before: ${P_BEFORE}; after: ${P_AFTER}"
	[[ -n "$P_BEFORE" && "$P_BEFORE" == "$P_AFTER" ]] || fail AC-11 "the parent's alert output or level changed over the talk"
	pass AC-11 "talk of ${HELD} ms: ${INSIDE} RTP packets inside the grant and none outside, no noise alert within 5 s, alarm stream restored, parent audio unchanged"
}

# GATE_ONLY=talk runs the pairing and the talk-back scenario only (fast loop for KEEP_ENV=1).
if [[ "${GATE_ONLY:-}" == talk ]]; then
	sleep 12
	ac11
	cat "$OUT/summary.txt"
	exit 0
fi

# --- AC-2: 30 min forced Doze, screen off, unplugged -----------------------------------------
sleep 12 # let a few stats samples arrive
P0="$(last_value "$PARENT" 'stats ' packets_received)"
[[ -n "$P0" && "$P0" -gt 0 ]] || fail AC-2 "no audio packets before Doze (listen on?)"
log "AC-2 packets before Doze: $P0; dozing ${DOZE_MINUTES} min"
for s in "$BABY" "$PARENT"; do
	adb -s "$s" shell input keyevent KEYCODE_SLEEP
	adb -s "$s" shell dumpsys battery unplug
	adb -s "$s" shell dumpsys deviceidle force-idle >/dev/null
done
sleep $((DOZE_MINUTES * 60))
for s in "$BABY" "$PARENT"; do
	state="$(adb -s "$s" shell dumpsys deviceidle get deep | tr -d '\r')"
	log "$s deep idle state after wait: $state"
	[[ "$state" == "IDLE" ]] || fail AC-2 "$s left Doze during the test ($state)"
done
adb -s "$BABY" shell dumpsys activity services "$PKG" | grep -q 'MonitorService' || fail AC-2 "baby foreground service gone"
adb -s "$BABY" shell dumpsys activity services "$PKG" | grep -q 'isForeground=true' || fail AC-2 "baby service not foreground"
P1="$(last_value "$PARENT" 'stats ' packets_received)"
STATS_T="$(adb -s "$PARENT" logcat -d -s GS_POC:I | grep 'stats ' | tail -1 | grep -oE 't=[0-9]+' | cut -d= -f2)"
AGE=$(($(device_now_ms "$PARENT") - STATS_T))
MIN_GAIN=$((DOZE_MINUTES * 60 * 20)) # Opus sends 50 pkt/s; demand at least 40 %
log "AC-2 packets after: $P1 (gain $((P1 - P0)), need $MIN_GAIN), last stats ${AGE} ms ago"
[[ $((P1 - P0)) -ge $MIN_GAIN ]] || fail AC-2 "audio did not keep flowing during Doze"
[[ $AGE -lt 30000 ]] || fail AC-2 "parent stopped reporting stats"
if adb -s "$PARENT" logcat -d -s GS_POC:I | grep -q 'alert .*kind=link_lost'; then
	fail AC-2 "parent raised link_lost during Doze"
fi
pass AC-2 "${DOZE_MINUTES} min forced Doze: baby FGS alive, parent received $((P1 - P0)) audio packets"

# --- AC-3: injected cry → parent alert within ALERT_MAX_MS (devices still in Doze) -----------
adb -s "$BABY" shell am broadcast -a "$INJECT_ACTION" \
	-n "$PKG/$DEBUG_INJECT" --ef rms 0.6 --el duration_ms 3000 >/dev/null
wait_event "$PARENT" 'alert .*kind=noise' 30 || fail AC-3 "no noise alert on parent"
T_INJ="$(event_time "$BABY" '^.*inject ')"
T_ALERT="$(event_time "$PARENT" 'alert .*kind=noise')"
DELTA=$((T_ALERT - T_INJ))
log "AC-3 inject→alert ${DELTA} ms (limit ${ALERT_MAX_MS})"
[[ $DELTA -le $ALERT_MAX_MS ]] || fail AC-3 "alert took ${DELTA} ms"
maestro_assert "$PARENT" assert-noise-alert.yaml || fail AC-3 "alert not visible on parent"
pass AC-3 "cry alert visible on parent ${DELTA} ms after injection (in Doze)"

# --- AC-10: Wi-Fi flaps on each side (ADR-017 §12) ----------------------------------------------
restore_power
for s in "$BABY" "$PARENT"; do
	adb -s "$s" shell input keyevent KEYCODE_WAKEUP
done
wifi() { # serial on|off — mobile data too, so the emulator really loses its network
	adb -s "$1" shell svc wifi "$( [[ $2 == on ]] && echo enable || echo disable )" >/dev/null
	adb -s "$1" shell svc data "$( [[ $2 == on ]] && echo enable || echo disable )" >/dev/null 2>&1 || true
}
trap 'wifi "$BABY" on; wifi "$PARENT" on; restore_power; dump_logs' EXIT

ac10_side() {
	local side=$1 serial=$2 label=$3
	local t0 t_lost
	log "AC-10 $label: 20 s outage"
	t0="$(device_now_ms "$serial")"
	wifi "$serial" off
	sleep 20
	wifi "$serial" on
	wait_event_after "$PARENT" 'pairing_verified' "$t0" 60 || { fail AC-10 "$label: no re-verification after 20 s outage"; return 0; }
	if [[ -n "$(event_after "$PARENT" 'alert .*kind=link_lost' "$t0")" ]]; then
		fail AC-10 "$label: link_lost after a 20 s outage"
		return 0
	fi
	log "AC-10 $label: 90 s outage"
	t0="$(device_now_ms "$serial")"
	wifi "$serial" off
	wait_event_after "$PARENT" 'alert .*kind=link_lost' "$t0" $(((ALARM_AFTER_MS + 15000) / 1000)) || {
		wifi "$serial" on
		fail AC-10 "$label: no link_lost during a 90 s outage"
		return 0
	}
	t_lost="$(event_after "$PARENT" 'alert .*kind=link_lost' "$t0")"
	[[ $((t_lost - t0)) -le $((ALARM_AFTER_MS + 2000)) ]] || {
		wifi "$serial" on
		fail AC-10 "$label: link_lost after $((t_lost - t0)) ms (limit $((ALARM_AFTER_MS + 2000)))"
		return 0
	}
	local elapsed=$(($(device_now_ms "$serial") - t0))
	[[ $elapsed -ge 90000 ]] || sleep $(((90000 - elapsed) / 1000))
	wifi "$serial" on
	wait_event_after "$PARENT" 'pairing_verified' "$t_lost" 90 || { fail AC-10 "$label: no re-verification after the 90 s outage"; return 0; }
	wait_event_after "$PARENT" 'link_restored' "$t_lost" 30 || { fail AC-10 "$label: parent did not report link_restored"; return 0; }
	# The restored card stays until the parent taps OK (redesign-calm-ui task 8.3), so it is still there.
	maestro_assert "$PARENT" assert-restored.yaml || { fail AC-10 "$label: restored card not shown on parent"; return 0; }
	pass "AC-10$side" "$label: 20 s outage silent and recovered; 90 s outage alarmed in $((t_lost - t0)) ms, recovered and the restored card shown"
}
ac10_side a "$BABY" "baby Wi-Fi flap"
ac10_side b "$PARENT" "parent Wi-Fi flap"

# --- AC-11: talk-back, see ac11 above ---
ac11

# --- AC-4: killing the baby process raises "connection lost" ---------------------------------
# spec: link-supervision/os-kills-the-baby-process (link_lost within ALARM_AFTER_MS + 2 s, below the
# 75 s bound; level 3 at 180 s is proven in the core by "Long outage")
T_KILL="$(device_now_ms "$BABY")"
adb -s "$BABY" shell am force-stop "$PKG"
wait_event_after "$PARENT" 'alert .*kind=link_lost' "$T_KILL" $(((ALARM_AFTER_MS + 15000) / 1000)) || fail AC-4 "no link_lost alert"
T_LOST="$(event_after "$PARENT" 'alert .*kind=link_lost' "$T_KILL")"
LIMIT=$((ALARM_AFTER_MS + 2000))
log "AC-4 kill→link_lost $((T_LOST - T_KILL)) ms (limit ${LIMIT})"
[[ $((T_LOST - T_KILL)) -le $LIMIT ]] || fail AC-4 "link_lost after $((T_LOST - T_KILL)) ms"
maestro_assert "$PARENT" assert-link-lost.yaml || fail AC-4 "link_lost not visible on parent"
pass AC-4 "parent alarmed $((T_LOST - T_KILL)) ms after the baby process was killed"

# --- AC-13: offline LAN, after the kill test (each of its phases starts from a clean app) ---
ac13

# --- AC-12: the UI journey runs last, with pm clear before and after (design §5) ---
if [[ "${GATE_UI_JOURNEY:-1}" == 1 ]]; then
	ac12
else
	# Opt-in on CI until emulators stop dropping off adb on the hosted runner (design §6a).
	echo "NOTE AC-12 — UI journey not run (GATE_UI_JOURNEY=0)" | tee -a "$OUT/summary.txt"
fi

log "all device criteria passed"
cat "$OUT/summary.txt"
