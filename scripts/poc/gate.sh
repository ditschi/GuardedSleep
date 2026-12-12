#!/usr/bin/env bash
# ADR-015/018 alpha gate, device part (AC-1 … AC-4, AC-10, AC-11 talk-back, AC-12 UI journey, AC-14 adaptive start volume) on two Android emulators.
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
#      GATE_LISTEN is not a variable: the parent starts without listening (the baby is quiet, quiet-link-no-rtp),
#      only the AC-13 phase listens (it counts audio at parent A). The baby launches with inject_fallback false.
#      GATE_ONLY (ac1 | talk | ui | ambient | multi: stop after that phase; ui = install + the AC-12 journey only;
#      ambient = install + the AC-14 adaptive start volume phase only (it pairs the two emulators itself);
#      multi = install + the opt-in AC-13 multi-parent phase only, see below),
#      AC-13 multi-parent (opt-in, three emulators; the default gate and CI never run it): GATE_ONLY=multi,
#      or GATE_MULTI=1 to run it after the other phases. Needs a third emulator (PARENT_B_SERIAL,
#      emulator-5558; local-gate.sh starts it when the phase is requested). MULTI_DROP_MINUTES (6): how long
#      parent B is offline before it escalates; MULTI_ABSENT_MINUTES (30): the measurement window with B
#      absent (bytes and battery of the baby and parent A land in $OUT/multi-measure.txt),
#      MULTI_CONNECTED_MINUTES (30): the AC-13f window with A and B both connected (gated: the baby's
#      app-uid rx+tx <= 4 MB, A's <= 2 MB, no link_lost on A or B); AC-13g then fills the places and
#      checks that a third parent gets the "places full" notice,
#      GATE_MULTI_STEPS (comma list of start,drop,claim,absent,connected,places; unset = all, in this order): run only
#      those AC-13 steps, always in canonical order. `start` always runs (the others need the pairings); `claim` pulls in
#      `drop` (B must have rejoined and stopped listening, else it does not ring). An unknown name exits 2 before any
#      emulator work. A subset ends with `PARTIAL AC-13 (steps: …)` and never with the AC-13 pass line: it is for
#      iterating (with KEEP_ENV=1), not evidence,
#      GATE_SECRET_DIR (where the AC-12 code lives for the canary, see ac12),
#      GATE_UI_JOURNEY (1 = run AC-12 after AC-4, the default; 0 = skip it with a NOTE; CI sets 0 unless
#      dispatched with ui_journey, see gate-ui-journeys design §6a)
#      GATE_ONLY=conn: the connection-model scenarios CONN-1 … CONN-5 only (conn above); GATE_CONN_LONG=0 skips the
#      11-minute relayed call CONN-4 (CONN_LONG_MINUTES, default 11).
#      GATE_ONLY=release: the R8 release APK (APK, signed with a throwaway key by scripts/poc/release-gate-sign.sh)
#      goes through the AC-12 journey on its own package: pairing through the UI, a test alert over the
#      established link, stop (add-android-release D4). The release APK has no debug activity, no GS_POC
#      log, so this mode asserts through Maestro only. AC-2 audio on the release APK stays manual.
# Every mode: no APK embeds the test CA (scripts/poc/gate-apk-check.sh); install_system_ca makes it a system CA of
# every emulator right after the APK install, the trust path of the release APK.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
BABY="${BABY_SERIAL:-emulator-5554}"
PARENT="${PARENT_SERIAL:-emulator-5556}"
PARENT_B="${PARENT_B_SERIAL:-emulator-5558}"
MULTI=0
if [[ "${GATE_ONLY:-}" == multi || "${GATE_MULTI:-0}" == 1 ]]; then MULTI=1; fi
DEVICES=("$BABY" "$PARENT")
if [[ $MULTI == 1 ]]; then DEVICES+=("$PARENT_B"); fi
APK="${APK:-$ROOT/apps/android/app/build/outputs/apk/debug/guardedsleep-debug.apk}"
PKG=org.guardedsleep.app.dev
RELEASE_MODE=0
if [[ "${GATE_ONLY:-}" == release ]]; then
	RELEASE_MODE=1
	PKG=org.guardedsleep.app
fi
DEBUG_LAUNCH=org.guardedsleep.app.debug.DebugLaunchActivity
DEBUG_INJECT=org.guardedsleep.app.debug.DebugInjectReceiver
DEBUG_TALK=org.guardedsleep.app.debug.DebugTalkReceiver
INJECT_ACTION=org.guardedsleep.app.debug.INJECT_AUDIO
TALK_ACTION=org.guardedsleep.app.debug.TALK
AUDIO_STATE_ACTION=org.guardedsleep.app.debug.AUDIO_STATE
FLOWS="$ROOT/apps/android/maestro"
if [[ $RELEASE_MODE == 1 ]]; then
	# The flows name the dev package in `appId`; the release package differs and is the only change.
	FLOWS="$(mktemp -d)"
	for f in "$ROOT"/apps/android/maestro/*.yaml; do
		sed "s/^appId: org\.guardedsleep\.app\.dev\$/appId: $PKG/" "$f" >"$FLOWS/$(basename "$f")"
	done
fi
OUT="${OUT:-$ROOT/target/poc-gate}"
DOZE_MINUTES="${DOZE_MINUTES:-30}"
# Used in shell arithmetic below, which would evaluate an injected expression: integers only.
[[ "$DOZE_MINUTES" =~ ^[0-9]{1,3}$ ]] || {
	echo "gate: DOZE_MINUTES must be an integer (got '$DOZE_MINUTES')" >&2
	exit 2
}
MULTI_DROP_MINUTES="${MULTI_DROP_MINUTES:-6}"
MULTI_ABSENT_MINUTES="${MULTI_ABSENT_MINUTES:-30}"
# AC-13f: how long A and B stay connected with the baby and A asleep (bytes and battery are measured).
MULTI_CONNECTED_MINUTES="${MULTI_CONNECTED_MINUTES:-30}"
for v in MULTI_DROP_MINUTES MULTI_ABSENT_MINUTES MULTI_CONNECTED_MINUTES; do
	[[ "${!v}" =~ ^[0-9]{1,3}$ ]] || {
		echo "gate: $v must be an integer (got '${!v}')" >&2
		exit 2
	}
done
# AC-13 steps in canonical order; GATE_MULTI_STEPS picks a subset (empty = all). `start` is always added and
# `claim` needs `drop` (after the outage B is connected again and no longer listens, so it rings on a cry).
# The others only need A and B connected, which `start` and `drop` both leave.
AC13_ALL_STEPS=(start drop claim absent connected places)
AC13_PLAN=()
ac13_plan() { # "comma list": fills AC13_PLAN in canonical order, returns 1 with a message on an unknown name
	local want=",${1// /}," n s
	AC13_PLAN=()
	if [[ -z "${1// /}" ]]; then
		AC13_PLAN=("${AC13_ALL_STEPS[@]}")
		return 0
	fi
	for n in ${1//,/ }; do
		case " ${AC13_ALL_STEPS[*]} " in
		*" $n "*) ;;
		*)
			echo "gate: unknown GATE_MULTI_STEPS name '$n' (known: ${AC13_ALL_STEPS[*]})" >&2
			return 1
			;;
		esac
	done
	if [[ $want == *,claim,* ]]; then want+="drop,"; fi
	for s in "${AC13_ALL_STEPS[@]}"; do
		if [[ $s == start || $want == *",$s,"* ]]; then AC13_PLAN+=("$s"); fi
	done
}
ac13_plan "${GATE_MULTI_STEPS:-}" || exit 2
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
	if [[ $RELEASE_MODE == 1 ]]; then
		# What the screen showed when the check failed (a selector miss and a missing link look alike in Maestro).
		local d
		for d in "$BABY" "$PARENT"; do
			adb -s "$d" exec-out screencap -p >"$OUT/fail-screen-$d.png" 2>/dev/null || true
			adb -s "$d" shell uiautomator dump /sdcard/fail-ui.xml >/dev/null 2>&1 || true
			adb -s "$d" pull /sdcard/fail-ui.xml "$OUT/fail-ui-$d.xml" >/dev/null 2>&1 || true
		done
	fi
	exit 1
}
# `logcat -d` holds only what the ring still has: the emulator's audio HAL logs several lines per 16 ms and evicts
# everything older than about a minute even with `logcat -G 16M`. A background stream per emulator keeps the
# whole run in logcat-stream-<serial>.txt (release gate only; the debug gate reads the ring as before).
STREAM_PIDS=()
start_log_streams() {
	local s
	for s in "$@"; do
		adb -s "$s" logcat -v threadtime >"$OUT/logcat-stream-$s.txt" 2>&1 &
		STREAM_PIDS+=("$!")
	done
}
stop_log_streams() {
	if [[ ${#STREAM_PIDS[@]} -gt 0 ]]; then kill "${STREAM_PIDS[@]}" 2>/dev/null || true; fi
}
dump_logs() {
	adb -s "$BABY" logcat -d >"$OUT/logcat-baby.txt" 2>&1 || true
	adb -s "$PARENT" logcat -d >"$OUT/logcat-parent.txt" 2>&1 || true
	if [[ $MULTI == 1 ]]; then adb -s "$PARENT_B" logcat -d >"$OUT/logcat-parent-b.txt" 2>&1 || true; fi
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

# A device's clock minus this host's, in ms (accurate to the adb round trip, tens of ms): the log time stamp
# of a marker line the device writes between two host readings. 0 when it cannot be read. Defined above every
# caller: bash reads this script as it runs, and GATE_ONLY=multi reached AC-13 before a later definition.
clock_skew_ms() {
	local s=$1 h0 h1 dev
	h0="$(date +%s%3N)"
	adb -s "$s" shell log -p i -t GS_SKEW ping >/dev/null 2>&1 || true
	h1="$(date +%s%3N)"
	dev="$(adb -s "$s" logcat -d -v epoch -s GS_SKEW:I | tail -1 | sed -nE 's/^ *([0-9]+)\.([0-9]{3}).*/\1\2/p')"
	if [[ -n "$dev" ]]; then echo $((dev - (h0 + h1) / 2)); else echo 0; fi
}
# The DEVICE clock in ms (Android's toybox date has no %N, so: host time plus the measured skew). The
# emulators' clocks differ from the host by about a second on CI, and every caller compares the result with
# a device log time (`t=`), so a host time made CONN-4 miss an alert that came 0.6 s after the injection.
device_now_ms() { echo $(($(date +%s%3N) + $(clock_skew_ms "$1"))); }
# The time of the device's latest GS_POC line: a baseline on that device's own clock for an event that
# follows within a second or two, where the host clock is too far off (AC-13 cry: B's alert carried a
# time before the host's injection time under load).
device_log_ms() { adb -s "$1" logcat -d -s GS_POC:I | grep -oE 't=[0-9]+' | tail -n 1 | cut -d= -f2; }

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
	local serial=$1 flow=$2 rc=0 dev
	shift 2
	maestro --device "$serial" test "$@" --format junit \
		--output "$OUT/maestro-$(basename "$flow" .yaml)-$serial.xml" "$FLOWS/$flow" || rc=$?
	[[ "$rc" == 0 ]] || save_screens "$(basename "$flow" .yaml)"
	# adbd drops the rule of every device that reconnected meanwhile, not only the Maestro device's (AC-1b).
	for dev in "${DEVICES[@]}"; do ensure_reverse "$dev"; done
	return "$rc"
}

# Every emulator's screen and view tree right after a failed flow: Maestro's report names only the missing id,
# not what was on the screen instead (AC-13d: claim_action missing on A, alert screen or not unknown).
save_screens() {
	local tag=$1 dev
	for dev in "${DEVICES[@]}"; do
		adb -s "$dev" exec-out screencap -p >"$OUT/screen-$tag-$dev.png" 2>/dev/null || true
		adb -s "$dev" exec-out uiautomator dump /dev/tty >"$OUT/views-$tag-$dev.xml" 2>/dev/null || true
	done
}

# adbd drops an `adb reverse` rule together with the transport that set it. When an emulator reconnects to adb
# (a busy runner; a Maestro start is the usual moment), the app's wss://localhost:$TLS_PORT is refused from then
# on and its signaling never comes back (#203: the parent re-verified nothing after its Wi-Fi flap). local-gate.sh
# sets the rule once at boot, so set it again after every Maestro run.
ensure_reverse() { # serial
	local ports=("$TLS_PORT") port have
	if [[ -n "${CONN_SIGNAL:-}" ]]; then # the connection-model stack's two ports (local-gate.sh)
		ports+=("${CONN_SIGNAL##*:}" "${CONN_TURN_PORT:-3479}")
	fi
	have="$(adb -s "$1" reverse --list 2>/dev/null)" || have=""
	for port in "${ports[@]}"; do
		grep -q "tcp:$port tcp:$port" <<<"$have" && continue
		log "adb reverse tcp:$port was gone on $1 (adb reconnected); setting it again"
		adb -s "$1" reverse "tcp:$port" "tcp:$port" >/dev/null 2>&1 || true
	done
}

# Whole logcat of both emulators (no tail limit) after a failed Maestro attempt, so the lines before an adb
# drop are in poc-gate-results. Plain text on purpose: the canary scan reads every file in $OUT.
save_full_logcats() {
	local tag=$1 dev
	for dev in "${DEVICES[@]}"; do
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
	# An "isn't responding" dialog over the app hides a correct screen: hide_error_dialogs does not stop one for
	# System UI (local multi gate 2026-12-11, AC-13a: the baby screen was right under it). Answer Wait, try once more.
	if anr_dialog_shown "$serial" "$flow"; then
		log "an ANR dialog covered the app in $flow on $serial; tapping Wait and running it once more"
		maestro_once "$serial" dismiss-system-dialogs.yaml || true
		maestro_run "$serial" "$flow" && return 0
		save_full_logcats "$(basename "$flow" .yaml)-attempt2"
	fi
	return 1
}

# The view tree save_screens took after the failed flow holds the system ANR dialog's Wait button.
anr_dialog_shown() {
	local serial=$1 flow=$2
	grep -q 'android:id/aerr_wait' "$OUT/views-$(basename "$flow" .yaml)-$serial.xml" 2>/dev/null
}

# Starts monitoring as if paired (debug-only activity, DUMP permission: adb shell only).
# The parent does not listen unless a phase needs audio (LAUNCH_LISTEN=true, AC-13): a quiet baby then sends no
# RTP, which AC-2 and AC-3b measure. inject_fallback false: the baby's level comes only from the real record
# buffers (CaptureTap still mixes the injected cry into them), so a stopped capture cannot hide.
LAUNCH_LISTEN=false
launch() { # serial role psk [psk2: the baby's second parent pairing, AC-13] [psk_more: comma list, slots 2-5, AC-13]
	local serial=$1 role=$2 psk=$3 more=()
	if [[ -n "${4:-}" ]]; then more=(--es psk2_b64url "$4"); fi
	if [[ -n "${5:-}" ]]; then more+=(--es psk_more_b64url "$5"); fi
	# LAUNCH_LISTEN=false starts a parent that does not listen: a listening parent has reacted to the event, so
	# the core starts no alert sound for it (AC-14 needs the sound path).
	# LAUNCH_ADAPT=true|false sets the parent's "Adapt start volume to surroundings" (AC-14), before the service starts.
	if [[ -n "${LAUNCH_ADAPT:-}" ]]; then more+=(--es adapt_start_volume "$LAUNCH_ADAPT"); fi
	ensure_reverse "$serial" # a reconnect since the last repair would leave the app without wss://localhost
	adb -s "$serial" shell am start -n "$PKG/$DEBUG_LAUNCH" \
		--es role "$role" --es psk_b64url "$psk" "${more[@]}" --es signal_urls "$SIGNAL" \
		--es turn_url "$TURN_URL" --es turn_user poc --es turn_pass poc --es relay_only true \
		--es auto_listen "$LAUNCH_LISTEN" --es inject_fallback false --es talk_volume high --es heartbeat_interval_ms "$HB_INTERVAL_MS" --es alarm_after_ms "$ALARM_AFTER_MS" --es noise_hold_ms "${NOISE_HOLD_MS:-500}" >/dev/null
}

# First event time (epoch ms) matching a pattern with t > $3, or empty.
event_after() {
	adb -s "$1" logcat -d -s GS_POC:I | grep -E "$2" | grep -oE 't=[0-9]+' | cut -d= -f2 | awk -v t="$3" '$1 > t { print; exit }' || true
}

# The first matching event line with t > $3 (the line itself, not only its time), or empty.
event_line_after() {
	adb -s "$1" logcat -d -s GS_POC:I | grep -E "$2" | awk -v t="$3" '{ if (match($0, /t=[0-9]+/) && substr($0, RSTART + 2, RLENGTH - 2) + 0 > t) { print; exit } }' || true
}

wait_event_after() {
	local serial=$1 pattern=$2 since=$3 timeout_s=$4
	for _ in $(seq 1 "$timeout_s"); do
		[[ -n "$(event_after "$serial" "$pattern" "$since")" ]] && return 0
		sleep 1
	done
	return 1
}

# The checks read one-shot GS_POC lines with `logcat -d`, and the default ring of a busy emulator holds
# well under a minute, so an early line (QL-2.1's send_gate) was gone when its check ran. Sets every buffer
# (`-b all`; a bare -G only touches the default set), reads the size back with `logcat -g` and fails loudly
# when a buffer is still small: a silent `|| true` here made the evictions look like a flaky check.
LOGCAT_RING_BYTES=$((16 * 1024 * 1024))
# Prints the smallest ring size in bytes over all buffers `logcat -g` reports ("main: ring buffer is 16 MiB ...").
logcat_ring_min_bytes() {
	adb -s "$1" logcat -b all -g 2>&1 | awk '
		/ring buffer is/ {
			for (i = 1; i < NF; i++) if ($i == "is") { n = $(i + 1); u = $(i + 2); break }
			if (n ~ /[KkMmGg]i?B?$/) { u = n; sub(/[^0-9.].*$/, "", n); sub(/^[0-9.]+/, "", u) }
			m = 1; if (u ~ /^[Kk]/) m = 1024; else if (u ~ /^[Mm]/) m = 1048576; else if (u ~ /^[Gg]/) m = 1073741824
			b = n * m; if (min == "" || b < min) min = b
		}
		END { if (min != "") printf "%d\n", min }'
}
enlarge_logcat_ring() { # serial
	local have="" attempt
	for attempt in 1 2 3; do
		adb -s "$1" logcat -b all -G 16M >/dev/null 2>&1 || log "NOTE: logcat -G failed on $1 (attempt $attempt)"
		have="$(logcat_ring_min_bytes "$1")"
		if [[ -n "$have" && "$have" -ge "$LOGCAT_RING_BYTES" ]]; then
			log "logcat ring on $1: $(adb -s "$1" logcat -b all -g 2>&1 | tr '\n' ';')"
			return 0
		fi
		sleep 5
	done
	adb -s "$1" logcat -b all -g >&2 || true
	fail logcat-ring "logcat ring on $1 is ${have:-unknown} bytes after three tries, wanted $LOGCAT_RING_BYTES"
}

reset_app() {
	adb -s "$1" shell am force-stop "$PKG"
	# Keep what is about to be cleared: the log canary scans every phase, not only the last one.
	adb -s "$1" logcat -d >>"$OUT/logcat-history-$1.txt" 2>&1 || true
	adb -s "$1" logcat -c
}

restore_power() {
	for s in "${DEVICES[@]}"; do
		adb -s "$s" shell dumpsys deviceidle unforce >/dev/null 2>&1 || true
		adb -s "$s" shell dumpsys battery reset >/dev/null 2>&1 || true
	done
}
# Wi-Fi and mobile data of one emulator: the emulator really loses its network (AC-10, AC-13).
wifi() { # serial on|off
	adb -s "$1" shell svc wifi "$( [[ $2 == on ]] && echo enable || echo disable )" >/dev/null
	adb -s "$1" shell svc data "$( [[ $2 == on ]] && echo enable || echo disable )" >/dev/null 2>&1 || true
}
wifi_all_on() {
	for s in "${DEVICES[@]}"; do wifi "$s" on || true; done
}
trap 'clear_parent_pin; wifi_all_on; restore_power; dump_logs; stop_log_streams; if [[ $RELEASE_MODE == 1 ]]; then rm -rf "$FLOWS"; fi' EXIT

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
# monitor-over-lock-screen 6.1: a PIN on the parent emulator gives a real keyguard. The PIN is cleared by the
# EXIT trap too, so a failed run never leaves a locked emulator behind (a KEEP_ENV reuse would be stuck).
LOCK_PIN=2468
LOCK_NAME=Nursery
PIN_SET=0
clear_parent_pin() {
	[[ $PIN_SET == 1 ]] || return 0
	PIN_SET=0
	adb -s "$PARENT" shell input keyevent KEYCODE_WAKEUP >/dev/null 2>&1 || true
	adb -s "$PARENT" shell locksettings clear --old "$LOCK_PIN" >/dev/null 2>&1 || true
}
lock_and_wake() { # power key off, then wake: the keyguard is up and the app shows over it
	adb -s "$PARENT" shell input keyevent KEYCODE_SLEEP
	sleep 3
	adb -s "$PARENT" shell input keyevent KEYCODE_WAKEUP
	sleep 3
}
unlock_parent() {
	adb -s "$PARENT" shell input keyevent KEYCODE_WAKEUP
	sleep 1
	adb -s "$PARENT" shell input swipe 540 1800 540 600 200
	sleep 1
	adb -s "$PARENT" shell input text "$LOCK_PIN"
	adb -s "$PARENT" shell input keyevent KEYCODE_ENTER
	sleep 2
}
lock_flow() { # phase
	maestro_run "$PARENT" assert-monitor-over-lock-screen.yaml "PHASE=$1" "NAME=$LOCK_NAME"
}
# The real keyguard, the parent after a verified pairing (spec lock-screen-status): the monitor shows over it
# with no unlock and no name, Pause works and More asks for the unlock. The notification tap from another app
# is not asserted here (the emulator keyguard sends it to the bouncer); it stays a hardware check.
ac12_lock_screen() {
	log "AC-12 lock screen: PIN, open Rename, lock and wake"
	adb -s "$PARENT" shell locksettings set-pin "$LOCK_PIN" >/dev/null || return 1
	PIN_SET=1
	# The emulator never ran the setup wizard, so it may show no notification on a secure lock screen at all.
	adb -s "$PARENT" shell settings put secure lock_screen_show_notifications 1 >/dev/null 2>&1 || true
	adb -s "$PARENT" shell settings put secure lock_screen_allow_private_notifications 1 >/dev/null 2>&1 || true
	# The ongoing monitoring notification is silent (low importance); a lock screen set to alerting only hides it.
	adb -s "$PARENT" shell settings put secure lock_screen_show_silent_notifications 1 >/dev/null 2>&1 || true
	lock_flow prepare || return 1
	lock_and_wake
	lock_flow woken || return 1
	unlock_parent
	unlock_parent
	clear_parent_pin
	adb -s "$PARENT" shell am start -n "$PKG/org.guardedsleep.app.MainActivity" >/dev/null
	return 0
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
	# The release APK has no such activity: both emulators then offer host candidates on 10.0.2.15 that cannot
	# connect, and ICE settles on the TURN relay candidates the same way.
	if [[ $RELEASE_MODE == 0 ]]; then
		for s in "$BABY" "$PARENT"; do
			adb -s "$s" shell am start -n "$PKG/$DEBUG_LAUNCH" --es relay_only true >/dev/null
		done
	fi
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
	# A release build writes no GS_POC line: the UI assertions and the test alert below carry the verdict.
	if [[ $RELEASE_MODE == 0 ]]; then
		wait_event "$BABY" 'pairing_verified' 60 || fail AC-12 "baby did not verify pairing"
		wait_event "$PARENT" 'pairing_verified' 60 || fail AC-12 "parent did not verify pairing"
	fi
	maestro_assert "$BABY" assert-verified-baby.yaml || fail AC-12 "baby UI not verified"
	maestro_assert "$PARENT" assert-verified.yaml || fail AC-12 "parent UI not verified"
	maestro_run "$PARENT" journey-test-alert.yaml || fail AC-12 "test alert did not reach the parent screen"
	if [[ $RELEASE_MODE == 0 ]]; then
		ac12_lock_screen || fail AC-12 "the monitor over the lock screen (assert-monitor-over-lock-screen) failed"
	fi
	maestro_run "$PARENT" journey-stop-parent.yaml || fail AC-12 "Stop monitoring did not return to the home screen"
	# The signaling log assertion (two members joined this window) is local-gate.sh's, it owns docker.
	echo "$t_start $(date +%s)" >"$OUT/ac12-window.txt"
	for s in "$BABY" "$PARENT"; do ui_clear "$s"; done
	if [[ $RELEASE_MODE == 1 ]]; then
		pass AC-R1 "R8 release APK ($PKG, throwaway key): two emulators paired through the UI, link established (test alert answered over it), stop"
	else
		pass AC-12 "two emulators paired through the UI (own relay and TURN from Settings, pasted code), test alert and stop"
	fi
}

# Every mode: the APKs trust the system CAs and nothing else (no debug-overrides, no embedded CA), so the test CA
# of the wss test servers becomes a system CA of the emulator. An emulator that already trusts it (a KEEP_ENV
# reuse) is skipped, so the mounts do not stack. Android 14+ reads the system store from the
# conscrypt APEX, so the store is copied to a tmpfs with the test CA added and bind-mounted over the APEX path in
# init's and every zygote's mount namespace; apps started afterwards inherit it. Needs the userdebug image
# (`adb root`). Doc: https://source.android.com/docs/core/ota/apex ; the technique is the one documented for
# HTTP Toolkit, https://httptoolkit.com/docs/guides/android/#installing-system-certificates
install_system_ca() { # serial
	local s=$1 ca="$ROOT/target/dev-tls/ca.crt" hash
	[[ -s "$ca" ]] || fail install "test CA $ca is missing (scripts/dev-tls-cert.sh)"
	hash="$(openssl x509 -inform PEM -subject_hash_old -in "$ca" | head -1)"
	[[ "$hash" =~ ^[0-9a-f]{8}$ ]] || fail install "could not hash the test CA"
	adb -s "$s" root >/dev/null 2>&1 || true
	timeout 120 adb -s "$s" wait-for-device
	if adb -s "$s" shell "[ -e /apex/com.android.conscrypt/cacerts/$hash.0 ]"; then
		log "the test CA is already a system CA on $s"
		ensure_reverse "$s"
		return 0
	fi
	adb -s "$s" push "$ca" "/data/local/tmp/$hash.0" >/dev/null
	adb -s "$s" shell "
		set -e
		rm -rf /data/local/tmp/cacerts && mkdir -p /data/local/tmp/cacerts
		cp /apex/com.android.conscrypt/cacerts/* /data/local/tmp/cacerts/ 2>/dev/null || cp /system/etc/security/cacerts/* /data/local/tmp/cacerts/
		cp /data/local/tmp/$hash.0 /data/local/tmp/cacerts/$hash.0
		mount -t tmpfs tmpfs /system/etc/security/cacerts
		cp /data/local/tmp/cacerts/* /system/etc/security/cacerts/
		chown root:root /system/etc/security/cacerts/*
		chmod 644 /system/etc/security/cacerts/*
		chcon u:object_r:system_file:s0 /system/etc/security/cacerts/*
		if [ -d /apex/com.android.conscrypt/cacerts ]; then
			mount --bind /system/etc/security/cacerts /apex/com.android.conscrypt/cacerts
			for z in \$(pidof zygote zygote64); do
				nsenter --mount=/proc/\$z/ns/mnt -- /bin/mount --bind /system/etc/security/cacerts /apex/com.android.conscrypt/cacerts
			done
		fi
		rm -rf /data/local/tmp/cacerts /data/local/tmp/$hash.0
	" || fail install "could not install the test CA as a system CA on $s (needs the userdebug emulator image)"
	# adbd restarted for root: the reverse rule of local-gate.sh is gone.
	ensure_reverse "$s"
}

# The debug build gets relay-only ICE from DebugLaunchActivity; the release build has no such switch. Both
# emulators are 10.0.2.15, so a host candidate pair would connect each phone to itself and stall ICE: refuse UDP
# to 10.0.2.15 on the emulator (needs the root adbd of install_system_ca), which fails those pairs at once and
# leaves the TURN relay pairs. Nothing in the app changes.
block_host_ice() { # serial
	adb -s "$1" shell "iptables -I OUTPUT -p udp -d 10.0.2.15 -j REJECT" ||
		fail install "could not refuse host-candidate UDP on $1 (iptables)"
}

# --- AC-14: adaptive start volume on a locked parent (adapt-alert-volume-to-surroundings task 11.1) ---
# The parent runs with "Adapt start volume to surroundings" on and RECORD_AUDIO granted (so the service starts
# with the microphone type, design Decision 1), its screen locked. An injected cry raises the alert; the core
# asks the platform to measure the room (GS_POC `ambient_request`), the platform answers (`ambient_answer
# outcome=frames|unavailable|dropped`) and the warning tone (`alert_tone`) and the alert audio (`alert_audio`)
# follow: with an answer at once, without one at the core's 1 500 ms timer. Emulators usually deliver silence
# on the microphone, so the fallback path (tone at the timer, fixed start level) is the expected result.
# Only event names and the outcome kind are logged, never a frame value, the level or the step (guardrail 6).
# Every time below is from the parent's clock, so no clock-skew slack applies; AMBIENT_SLACK_MS covers the
# hop from the core's timer to the tone call on the main thread.
AMBIENT_WINDOW_MS=1500
AMBIENT_SLACK_MS="${AMBIENT_SLACK_MS:-250}"
ac14() {
	local t_alert t_req t_ans t_tone t_audio path outcome p0 p1 delay
	log "AC-14 parent with the adaptive start volume on, screen locked"
	for s in "$BABY" "$PARENT"; do reset_app "$s"; done
	grant_all "$PARENT" # RECORD_AUDIO before the launch: the service picks its type at start
	launch "$BABY" baby "$GATE_PSK"
	LAUNCH_ADAPT=true LAUNCH_LISTEN=false launch "$PARENT" parent "$GATE_PSK"
	wait_event "$BABY" 'pairing_verified' 90 || fail AC-14 "baby did not verify pairing"
	wait_event "$PARENT" 'pairing_verified' 30 || fail AC-14 "parent did not verify pairing"
	adb -s "$PARENT" shell input keyevent KEYCODE_SLEEP
	sleep 3
	adb -s "$BABY" shell am broadcast -a "$INJECT_ACTION" \
		-n "$PKG/$DEBUG_INJECT" --ef rms 0.6 --el duration_ms 30000 >/dev/null
	wait_event "$PARENT" 'alert .*kind=noise' 30 || fail AC-14 "no noise alert on the locked parent"
	wait_event "$PARENT" 'ambient_request' 10 || fail AC-14 "no ambient_request after the alert (setting on, mic granted)"
	wait_event "$PARENT" 'alert_tone' 10 || fail AC-14 "warning tone did not start after the alert"
	wait_event "$PARENT" 'alert_audio' 10 || fail AC-14 "alert audio did not start after the alert"
	t_alert="$(event_time "$PARENT" 'alert .*kind=noise')"
	t_req="$(event_time "$PARENT" 'ambient_request')"
	t_tone="$(event_after "$PARENT" 'alert_tone' $((t_req - 200)))"
	t_audio="$(event_after "$PARENT" 'alert_audio' $((t_req - 200)))"
	t_ans="$(event_after "$PARENT" 'ambient_answer' $((t_req - 200)))"
	[[ -n "$t_tone" && -n "$t_audio" ]] || fail AC-14 "tone or audio start not logged after the request"
	[[ $t_req -ge $((t_alert - 200)) ]] || fail AC-14 "ambient_request came before the alert"
	delay=$((t_tone - t_req))
	[[ $delay -le $((AMBIENT_WINDOW_MS + AMBIENT_SLACK_MS)) ]] || fail AC-14 "warning tone ${delay} ms after the request (limit ${AMBIENT_WINDOW_MS})"
	path="fallback at the timer, no answer"
	if [[ -n "$t_ans" ]]; then
		outcome="$(event_line_after "$PARENT" 'ambient_answer' $((t_req - 200)) | grep -oE 'outcome=[a-z]+' | cut -d= -f2)"
		path="fallback, answer outcome=${outcome} after $((t_ans - t_req)) ms"
		[[ "$outcome" == frames && $((t_ans - t_req)) -le $AMBIENT_WINDOW_MS ]] && path="measured, answered after $((t_ans - t_req)) ms"
	fi
	# The audio plays: the parent keeps receiving the baby's packets after the audio started.
	# The parent logs `stats` every 5 s, and only once an inbound stat exists: with no RTP in the
	# quiet phase that can be after the audio started. Sample from the first line after it, then
	# wait longer than one period for a fresh line.
	for _ in $(seq 1 12); do
		[[ -n "$(event_after "$PARENT" 'stats ' "$t_audio")" ]] && break
		sleep 1
	done
	p0="$(last_value "$PARENT" 'stats ' packets_received)"
	sleep 6
	p1="$(last_value "$PARENT" 'stats ' packets_received)"
	[[ -n "$p0" && -n "$p1" && "$p1" -gt "$p0" ]] || fail AC-14 "no audio packets after the alert audio started ($p0 -> $p1)"
	pass AC-14 "locked parent, adaptive start volume on: ${path}; warning tone ${delay} ms after the request (limit ${AMBIENT_WINDOW_MS}), alert audio started $((t_audio - t_req)) ms after it, packets ${p0} -> ${p1}"
	# Back to a plain parent for the following phases (the force-stop below ends the baby's 30 s noise).
	adb -s "$PARENT" shell input keyevent KEYCODE_WAKEUP
	adb -s "$PARENT" shell wm dismiss-keyguard >/dev/null 2>&1 || true
	LAUNCH_ADAPT=false launch "$PARENT" parent "$GATE_PSK"
	sleep 2
	for s in "$BABY" "$PARENT"; do reset_app "$s"; done
}


# --- Connection model on the gate stack (alpha-connection-model task 5.4) -----------------------------
# A second signaling server (gs-gate-signaling-conn, local-gate.sh) issues short-lived TURN credentials
# (TURN_TTL_S=60) of a coturn in the project profile (gs-gate-turn-conn: REST secret, --user-quota=6,
# --max-allocate-lifetime=120, --stale-nonce=600). The apps reach both as localhost through
# `adb reverse` (local-gate.sh explains why a name and TCP TURN; CONN_SIGNAL); a
# relay tap (scripts/poc/relay-tap.mjs, CONN_CTL) sits in front of the server and can serve the baby's recorded
# signal frames to a restarted parent. The apps take no static TURN here: the credential comes from the server,
# and relay_only makes it the only path, so a connected link IS a relayed one (coturn's log, checked by
# local-gate.sh, shows the REST-user allocations; the emulators share 10.0.2.15, so no direct path exists).
# Evidence of a relayed pair is the REST-user allocation count and the absence of "Allocation Quota Reached"
# in that coturn log, asserted by local-gate.sh after the run.
CONN_SIGNAL="${CONN_SIGNAL:-}"
CONN_CTL="${CONN_CTL:-}"
CONN_LONG_MINUTES="${CONN_LONG_MINUTES:-11}"
launch_conn() { # serial role psk
	adb -s "$1" shell am start -n "$PKG/$DEBUG_LAUNCH" \
		--es role "$2" --es psk_b64url "$3" --es signal_urls "$CONN_SIGNAL" --es relay_only true \
		--es auto_listen false --es inject_fallback false --es talk_volume high --es heartbeat_interval_ms "$HB_INTERVAL_MS" \
		--es alarm_after_ms "$ALARM_AFTER_MS" --es noise_hold_ms "${NOISE_HOLD_MS:-500}" >/dev/null
}
tap() { curl -sf --max-time 5 "$CONN_CTL$1"; }
conn_stream_start() { # GS_POC lines only: the whole logcat of 11 minutes is far too large
	local s
	for s in "$BABY" "$PARENT"; do
		adb -s "$s" logcat -v threadtime 'GS_POC:I' '*:S' >"$OUT/logcat-conn-$s.txt" 2>&1 &
		STREAM_PIDS+=("$!")
	done
}
conn_stream_stop() {
	stop_log_streams
	STREAM_PIDS=()
}
conn_pair() { # label: fresh apps, both launched against the connection-model server, link verified
	local s
	for s in "$BABY" "$PARENT"; do
		ensure_reverse "$s"
		reset_app "$s"
	done
	launch_conn "$BABY" baby "$GATE_PSK"
	launch_conn "$PARENT" parent "$GATE_PSK"
	wait_event "$BABY" 'pairing_verified' 90 || fail "$1" "baby did not verify pairing through the server"
	wait_event "$PARENT" 'pairing_verified' 30 || fail "$1" "parent did not verify pairing through the server"
}
conn() {
	[[ -n "$CONN_SIGNAL" && -n "$CONN_CTL" ]] || fail CONN "CONN_SIGNAL and CONN_CTL are not set (local-gate.sh starts the connection-model stack)"
	local s t0 t1 n ipt
	block_turn() { # the baby cannot open new connections to the TURN port (root adbd, iptables)
		local ipt
		adb -s "$BABY" root >/dev/null 2>&1 || true
		timeout 120 adb -s "$BABY" wait-for-device
		ensure_reverse "$BABY"
		# `adb root` restarted adbd and ended the logcat streams: start them again, or the baby's events are lost.
		conn_stream_stop
		conn_stream_start
		for ipt in iptables ip6tables; do
			adb -s "$BABY" shell "$ipt -I OUTPUT -p tcp -o lo --dport ${CONN_TURN_PORT:-3479} -j REJECT" ||
				fail "$1" "could not block the baby's TURN port ($ipt)"
		done
	}
	unblock_turn() {
		local ipt
		for ipt in iptables ip6tables; do
			adb -s "$BABY" shell "$ipt -D OUTPUT -p tcp -o lo --dport ${CONN_TURN_PORT:-3479} -j REJECT" || true
		done
	}
	for s in "$BABY" "$PARENT"; do grant_all "$s"; done
	conn_stream_start

	log "CONN-1 pairing through the server (server-issued 60 s TURN credential, relay only)"
	conn_pair CONN-1
	pass CONN-1 "both phones verified the pairing through the server with its own TURN credential, relay_only"

	log "CONN-2 network switch during monitoring (parent Wi-Fi off 20 s, then on)"
	t0="$(device_now_ms "$PARENT")"
	wifi "$PARENT" off
	sleep 20
	wifi "$PARENT" on
	t1="$(device_now_ms "$PARENT")"
	# The apps reach the stack over `adb reverse` (loopback), which a Wi-Fi flap does not cut: the link either
	# carries on or re-verifies; what counts is a heartbeat after the flap and no alarm.
	wait_event_after "$PARENT" 'heartbeat_rx|pairing_verified' "$t1" 90 || fail CONN-2 "no heartbeat or re-verification after the network switch"
	[[ -z "$(event_after "$PARENT" 'alert .*kind=link_lost' "$t0")" ]] || fail CONN-2 "link_lost after a 20 s switch"
	pass CONN-2 "the parent kept (or re-verified) its relayed link through the server across a 20 s Wi-Fi flap, no alarm"

	log "CONN-3 a stored stop replayed after a parent restart"
	# A verified link carries the stop over the DataChannel only; the mailbox gets it while the link is unverified
	# and the parent is still in the room. So the baby restarts with its TURN port blocked (no link, mailbox
	# joined), stops, and the tap keeps its sealed frame for the replay to the restarted parent.
	block_turn CONN-3
	adb -s "$BABY" shell am force-stop "$PKG"
	launch_conn "$BABY" baby "$GATE_PSK"
	sleep 30
	tap /record/start >/dev/null || fail CONN-3 "relay tap not reachable"
	maestro_run "$BABY" journey-stop-baby.yaml || fail CONN-3 "Stop monitoring on the baby did not return to Home"
	sleep 3
	n="$(tap /record/stop)" || n=0
	unblock_turn
	[[ "$n" -ge 1 ]] || fail CONN-3 "the baby sealed no signal frame for the mailbox after its stop (recorded $n)"
	adb -s "$PARENT" shell am force-stop "$PKG"
	t0="$(device_now_ms "$PARENT")"
	adb -s "$PARENT" logcat -c
	launch_conn "$PARENT" parent "$GATE_PSK"
	for _ in $(seq 1 30); do
		[[ "$(tap /status | grep -c '"parent":true')" == 1 ]] && break
		sleep 1
	done
	# The restarted parent can still be joining when its connection first shows: try a few times.
	n=0
	for _ in 1 2 3 4 5; do
		n="$(tap /inject)" || n=0
		[[ "$n" -ge 1 ]] && break
		sleep 2
	done
	[[ "$n" -ge 1 ]] || fail CONN-3 "the tap served no stored frame to the restarted parent"
	# The restarted parent never verified, so no alarm is due; escalation shows as its level rising on the
	# missing baby (the cause is peer_absent), and a stored stop must not turn that into `peer_stopped`.
	wait_event_after "$PARENT" 'state t=[0-9]+ state=[a-z_]+ level=[1-9]' "$t0" 60 ||
		fail CONN-3 "the restarted parent did not escalate after the stored stop was served"
	[[ -z "$(event_after "$PARENT" 'state=peer_stopped' "$t0")" ]] || fail CONN-3 "the restarted parent accepted the stored stop (peer_stopped)"
	pass CONN-3 "the baby's stop reached the mailbox; the tap served $n stored frame(s) to the restarted parent, which ignored them and kept escalating (level up, no peer_stopped)"

	if [[ "${GATE_CONN_LONG:-1}" == 1 ]]; then
		log "CONN-4 relayed call on a 60 s credential, ${CONN_LONG_MINUTES} min (coturn --stale-nonce=600)"
		conn_pair CONN-4
		conn_stream_stop
		conn_stream_start
		for m in $(seq 1 "$CONN_LONG_MINUTES"); do
			sleep 60
			grep -q 'kind=link_lost' "$OUT/logcat-conn-$PARENT.txt" && fail CONN-4 "link_lost after about $m min on the relayed call"
		done
		sleep 15
		t0="$(device_now_ms "$PARENT")"
		adb -s "$BABY" shell am broadcast -a "$INJECT_ACTION" -n "$PKG/$DEBUG_INJECT" --ef rms 0.6 --el duration_ms 5000 >/dev/null
		wait_event_after "$PARENT" 'alert .*kind=noise' "$t0" 30 || fail CONN-4 "no noise alert over the relayed link after ${CONN_LONG_MINUTES} min"
		pass CONN-4 "relayed call stayed connected for ${CONN_LONG_MINUTES} min on 60 s credentials, past --stale-nonce=600, and delivered an alert at the end"
	else
		echo "NOTE CONN-4 — long relayed call not run (GATE_CONN_LONG=0)" | tee -a "$OUT/summary.txt"
	fi

	log "CONN-5 repeated failed relayed attempts across a network switch still allocate"
	# The baby cannot reach the TURN port: the parent allocates on every attempt, the pair never forms. Both apps
	# start fresh under the block (a baby restarted alone next to a running parent is a different case).
	block_turn CONN-5
	for s in "$BABY" "$PARENT"; do
		ensure_reverse "$s"
		reset_app "$s"
	done
	t0="$(device_now_ms "$BABY")"
	launch_conn "$BABY" baby "$GATE_PSK"
	launch_conn "$PARENT" parent "$GATE_PSK"
	sleep 70
	wifi "$PARENT" off
	sleep 10
	wifi "$PARENT" on
	sleep 70
	[[ -z "$(event_after "$BABY" 'pairing_verified' "$t0")" ]] || {
		unblock_turn
		fail CONN-5 "the baby verified while its TURN path was blocked (the block did not work)"
	}
	unblock_turn
	wait_event_after "$BABY" 'pairing_verified' "$t0" 120 || fail CONN-5 "no verification after the block was lifted (allocation quota?)"
	pass CONN-5 "about 150 s of failed relayed attempts across a network switch, then connected once the block was lifted; the coturn log is checked for Allocation Quota Reached by local-gate.sh"
	conn_stream_stop
	for s in "$BABY" "$PARENT"; do reset_app "$s"; done
}

log "installing $APK"
for s in "${DEVICES[@]}"; do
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
	# The checks read GS_POC lines with `logcat -d`: the default ring holds well under a minute of a busy
	# emulator, so an early line (QL-2.1's send_gate) was gone when its check ran.
	enlarge_logcat_ring "$s"
	adb -s "$s" shell settings put global stay_on_while_plugged_in 0
	# A system ANR dialog ("Messages isn't responding" on a loaded CI emulator) covered the app in AC-1 (#267);
	# grant_all sets this too, but only from AC-12 on. It does not stop one for System UI: maestro_assert answers that.
	adb -s "$s" shell settings put global hide_error_dialogs 1 >/dev/null 2>&1 || true
	adb -s "$s" shell input keyevent KEYCODE_WAKEUP
	adb -s "$s" shell wm dismiss-keyguard || true
	reset_app "$s"
done

# The test CA is a system CA of every emulator in every mode, before any logcat stream: `adb root` restarts adbd
# and would end a stream started earlier. A failure ends the run at step install, before any scenario.
# spec: dev-toolchain/android-pr-runs-the-gate-on-a-ca-free-apk
# spec: dev-toolchain/system-ca-install-fails
for s in "${DEVICES[@]}"; do install_system_ca "$s"; done

if [[ $RELEASE_MODE == 1 ]]; then
	for s in "${DEVICES[@]}"; do block_host_ice "$s"; done
	start_log_streams "${DEVICES[@]}"
	ac12
	cat "$OUT/summary.txt"
	exit 0
fi

if [[ "${GATE_ONLY:-}" == ui ]]; then
	ac12
	cat "$OUT/summary.txt"
	exit 0
fi

if [[ "${GATE_ONLY:-}" == conn ]]; then
	conn
	cat "$OUT/summary.txt"
	exit 0
fi

if [[ "${GATE_ONLY:-}" == ambient ]]; then
	ac14
	cat "$OUT/summary.txt"
	exit 0
fi

# --- AC-13: multi-parent (opt-in; multi-parent-pairings task 6.1) -------------------------------------
# Baby, parent A and parent B, one pairing per parent device (two different known PSKs; the baby holds
# both). B loses its network for MULTI_DROP_MINUTES and escalates on its own phone, A stays connected;
# B rejoins; one injected cry alerts both parents, A claims "going to the baby" and B shows that the
# other parent is on the way (its tone stops); the log canary then looks for BOTH PSKs. Last, B is
# absent for MULTI_ABSENT_MINUTES with the screens off, and the baby's and A's network bytes and battery
# estimate go to $OUT/multi-measure.txt (the emulator's battery model is an approximation). AC-13f then
# measures A and B both connected for MULTI_CONNECTED_MINUTES against byte bounds, and AC-13g fills the
# places (the baby holds 5 saved pairings) and shows a third parent the places-full notice.
# The claim and the claimed-elsewhere answer are asserted in the UI by id (claim_action, claim_result,
# claim_elsewhere): the platform logs no claim events.
MEASURE="$OUT/multi-measure.txt"
net_bytes() { # serial: "rx tx" of all interfaces but lo (device wide: the apps are the only traffic)
	adb -s "$1" shell cat /proc/net/dev | tr -d '\r' | awk -F'[: ]+' 'NR > 2 && $2 != "lo" { rx += $3; tx += $11 } END { print rx + 0, tx + 0 }'
}
# The package manager's own uid listing: dumpsys package names it appId on this image, so grep for userId= found
# nothing and, under pipefail, ended the multi gate silently after the AC-13 absence window (local gate 2026-12-11).
app_uid() {
	adb -s "$1" shell cmd package list packages -U "$PKG" | tr -d '\r' |
		awk -v p="package:$PKG" '$1 == p { sub(/^uid:/, "", $2); print $2 }' || true
}
uid_table() { # serial: "uid bytes" per uid (untagged netstats buckets, rx + tx), for the top-talker diagnosis
	adb -s "$1" shell dumpsys netstats detail 2>/dev/null | tr -d '\r' | awk '
		/^ *ident=/ { on = 0 }
		/ uid=-?[0-9]+ / && /tag=0x0/ { match($0, / uid=-?[0-9]+ /); uid = substr($0, RSTART + 5, RLENGTH - 6); on = 1; next }
		on && /rb=[0-9]+/ { match($0, /rb=[0-9]+/); b[uid] += substr($0, RSTART + 3, RLENGTH - 3); match($0, /tb=[0-9]+/); b[uid] += substr($0, RSTART + 3, RLENGTH - 3) }
		END { for (u in b) print u, b[u] + 0 }' || true
}
top_talkers() { # serial "start table file": the five uids that moved the most bytes since the start table (uid -1 is the total)
	uid_table "$1" | awk 'NR == FNR { s[$1] = $2; next } $1 >= 0 { d = $2 - s[$1]; if (d > 0) print d, $1 }' "$2" - |
		sort -rn | head -5 | while read -r d u; do
			echo "    uid $u: $d B ($(adb -s "$1" shell cmd package list packages -U --uid "$u" 2>/dev/null | tr -d '\r' | awk '{ sub(/^package:/, "", $1); printf "%s ", $1 }'))"
		done || true
}
uid_bytes() { # serial uid: "rx tx" of the app uid from netstats (untagged buckets), "n/a n/a" if unavailable
	adb -s "$1" shell dumpsys netstats detail 2>/dev/null | tr -d '\r' | awk -v uid="$2" '
		/^ *ident=/ { on = 0 }
		$0 ~ ("uid=" uid " ") && /tag=0x0/ { on = 1; next }
		on && /rb=[0-9]+/ { match($0, /rb=[0-9]+/); rx += substr($0, RSTART + 3, RLENGTH - 3); match($0, /tb=[0-9]+/); tx += substr($0, RSTART + 3, RLENGTH - 3); seen = 1 }
		END { if (seen) print rx + 0, tx + 0; else print "n/a n/a" }'
}
netstats_poll() { adb -s "$1" shell cmd netstats poll >/dev/null 2>&1 || adb -s "$1" shell dumpsys netstats --poll >/dev/null 2>&1 || true; }
measure_start() { # serial: prints the start snapshot "rx tx uidrx uidtx"
	adb -s "$1" shell dumpsys battery unplug >/dev/null || true
	adb -s "$1" shell dumpsys batterystats --reset >/dev/null 2>&1 || true
	netstats_poll "$1"
	uid_table "$1" >"$OUT/uids-start-$1.txt"
	echo "$(net_bytes "$1") $(uid_bytes "$1" "$(app_uid "$1")")"
}
measure_end() { # serial label "start snapshot"
	local serial=$1 label=$2 start=$3 uid rx0 tx0 urx0 utx0 rx1 tx1 urx1 utx1
	read -r rx0 tx0 urx0 utx0 <<<"$start"
	netstats_poll "$serial"
	read -r rx1 tx1 <<<"$(net_bytes "$serial")"
	uid="$(app_uid "$serial")"
	read -r urx1 utx1 <<<"$(uid_bytes "$serial" "$uid")"
	{
		echo "$label ($serial): device rx $((rx1 - rx0)) B, tx $((tx1 - tx0)) B over the window"
		if [[ "$urx1" == "n/a" || "$urx0" == "n/a" ]]; then
			echo "$label: app uid $uid netstats unavailable on this image (device numbers above only)"
		else
			echo "$label: app uid $uid rx $((urx1 - urx0)) B, tx $((utx1 - utx0)) B (netstats buckets, coarse)"
		fi
		echo "$label: top uids by bytes over the window (netstats buckets, coarse):"
		top_talkers "$serial" "$OUT/uids-start-$serial.txt"
		echo "$label: battery (batterystats since the window start, emulator approximation):"
		adb -s "$serial" shell dumpsys batterystats --charged 2>/dev/null | tr -d '\r' |
			grep -E "Capacity:|Estimated power use|Computed drain|Uid u0a$((uid % 10000))|UID $uid|Screen:|Idle:" | head -12 | sed 's/^ */    /' || true
	} >>"$MEASURE"
}
ac13_start() {
	local s n=0
	log "AC-13 baby with five saved parent pairings, parents A and B connected"
	LAUNCH_LISTEN=true # the phase counts audio packets at parent A
	wifi_all_on # a reused KEEP_ENV emulator may still hold B offline from an earlier run
	for s in "${DEVICES[@]}"; do
		ui_clear "$s"
		grant_all "$s"
	done
	# Saved: A, B and three more (C, D, E) that never run, so the baby holds five pairings.
	launch "$BABY" baby "$GATE_PSK" "" "$GATE_PSK_B,$GATE_PSK_C,$GATE_PSK_D,$GATE_PSK_E"
	launch "$PARENT" parent "$GATE_PSK"
	launch "$PARENT_B" parent "$GATE_PSK_B"
	wait_event "$PARENT" 'pairing_verified' 120 || fail AC-13 "parent A did not verify pairing"
	wait_event "$PARENT_B" 'pairing_verified' 120 || fail AC-13 "parent B did not verify pairing"
	for _ in $(seq 1 60); do
		n="$(adb -s "$BABY" logcat -d -s GS_POC:I | grep -c 'pairing_verified' || true)"
		[[ "$n" -ge 2 ]] && break
		sleep 1
	done
	[[ "$n" -ge 2 ]] || fail AC-13 "the baby verified $n of 2 parent pairings"
	maestro_assert "$BABY" assert-verified-baby.yaml || fail AC-13 "baby UI not verified"
	maestro_assert "$PARENT" assert-verified.yaml || fail AC-13 "parent A UI not verified"
	maestro_assert "$PARENT_B" assert-verified.yaml || fail AC-13 "parent B UI not verified"
	pass AC-13a "baby (5 saved pairings), parent A and parent B verified, one pairing per parent"
}
ac13_drop_and_rejoin() {
	local t0 t_lost t_back waited stats0 stats1
	log "AC-13 B offline for ${MULTI_DROP_MINUTES} min (alarm after ${ALARM_AFTER_MS} ms)"
	stats0="$(last_value "$PARENT" 'stats ' packets_received)"
	t0="$(device_now_ms "$PARENT_B")"
	wifi "$PARENT_B" off
	wait_event_after "$PARENT_B" 'alert .*kind=link_lost' "$t0" $(((ALARM_AFTER_MS + 15000) / 1000)) || fail AC-13 "B raised no link_lost when offline"
	t_lost="$(event_after "$PARENT_B" 'alert .*kind=link_lost' "$t0")"
	waited=$(($(device_now_ms "$PARENT_B") - t0))
	[[ $waited -ge $((MULTI_DROP_MINUTES * 60000)) ]] || sleep $(((MULTI_DROP_MINUTES * 60000 - waited) / 1000))
	maestro_assert "$PARENT_B" assert-link-lost.yaml || fail AC-13 "B's connection alarm is not on its screen after ${MULTI_DROP_MINUTES} min"
	if [[ -n "$(event_after "$PARENT" 'alert .*kind=link_lost' "$t0")" ]]; then
		fail AC-13 "parent A raised link_lost with only B offline"
	fi
	stats1="$(last_value "$PARENT" 'stats ' packets_received)"
	[[ -n "$stats0" && -n "$stats1" && "$stats1" -gt "$stats0" ]] || fail AC-13 "parent A stopped receiving audio with B offline (${stats0:-?} -> ${stats1:-?})"
	pass AC-13b "B alarmed $((t_lost - t0)) ms after its network was cut and escalated on its own phone after ${MULTI_DROP_MINUTES} min; A stayed connected ($((stats1 - stats0)) packets)"
	t_back="$(device_now_ms "$PARENT_B")"
	wifi "$PARENT_B" on
	# B was away longer than the 5 min grace, so the hub released its link; a released link opens
	# for 60 s every 10 min (link-supervision "Released link"), hence up to 10 min plus a reconnect.
	wait_event_after "$PARENT_B" 'pairing_verified' "$t_back" 720 || fail AC-13 "B did not rejoin within the next released-link opening"
	wait_event_after "$PARENT_B" 'link_restored' "$t_back" 60 || fail AC-13 "B did not report link_restored"
	pass AC-13c "B rejoined the baby after the outage"
}
ac13_claim() {
	local t_a t_b s
	log "AC-13 one cry alerts both parents, A claims"
	# The claim is offered on the alert screen of a parent that rings (parent-alerts "Claim during an alert").
	# A still listens from ac13_start, and a listening parent has reacted, so it would not ring: turn Listen
	# off. B's listening ended with its outage (auto-listen starts once per run), so a tap would turn it on.
	if [[ "$HAVE_MAESTRO" == 1 ]]; then
		adb -s "$PARENT" shell input keyevent KEYCODE_WAKEUP
		maestro_run "$PARENT" stop-listening.yaml || fail AC-13 "could not turn Listen off on parent A before the cry"
	fi
	# Screens off, as in AC-3: the full-screen alert then opens over the lock screen; with the screen on,
	# Android shows only a heads-up and the app stays on the monitor (local multi gate 2026-12-11).
	for s in "$PARENT" "$PARENT_B"; do adb -s "$s" shell input keyevent KEYCODE_SLEEP; done
	sleep 2
	t_a="$(device_log_ms "$PARENT")"
	t_b="$(device_log_ms "$PARENT_B")"
	# Long enough for Maestro to start on the emulator and tap before the event ends.
	adb -s "$BABY" shell am broadcast -a "$INJECT_ACTION" -n "$PKG/$DEBUG_INJECT" --ef rms 0.6 --el duration_ms 90000 >/dev/null
	wait_event_after "$PARENT" 'alert .*kind=noise' "${t_a:-0}" 30 || fail AC-13 "no noise alert on parent A"
	wait_event_after "$PARENT_B" 'alert .*kind=noise' "${t_b:-0}" 30 || fail AC-13 "no noise alert on parent B"
	if [[ "$HAVE_MAESTRO" == 1 ]]; then
		maestro_run "$PARENT" claim-noise.yaml || fail AC-13 "A could not claim or never saw the answer (claim_action, claim_result)"
		maestro_assert "$PARENT_B" assert-claimed-elsewhere.yaml || fail AC-13 "B did not show the other parent on the way (claim_elsewhere)"
		pass AC-13d "one cry alerted both parents; A claimed and saw the answer, B showed the other parent on the way"
	else
		log "AC-13 claim skipped: no maestro"
	fi
	# Let the injected cry end and the alerts settle before the measurement.
	sleep 100
}
ac13_measure() {
	local s b_start a_start t_begin
	log "AC-13 measurement: B absent for ${MULTI_ABSENT_MINUTES} min, baby and A screens off"
	{
		echo "AC-13 measurement, B absent (network off) for ${MULTI_ABSENT_MINUTES} min, baby and A unplugged and screens off"
		echo "Emulator numbers: bytes are the device's interfaces, battery is the emulator model (an approximation)."
	} >"$MEASURE"
	b_start="$(measure_start "$BABY")"
	a_start="$(measure_start "$PARENT")"
	t_begin="$(device_now_ms "$PARENT")"
	wifi "$PARENT_B" off
	for s in "$BABY" "$PARENT"; do adb -s "$s" shell input keyevent KEYCODE_SLEEP; done
	sleep $((MULTI_ABSENT_MINUTES * 60))
	measure_end "$BABY" baby "$b_start"
	measure_end "$PARENT" parentA "$a_start"
	for s in "$BABY" "$PARENT"; do adb -s "$s" shell dumpsys battery reset >/dev/null 2>&1 || true; done
	wifi "$PARENT_B" on
	if [[ -n "$(event_after "$PARENT" 'alert .*kind=link_lost' "$t_begin")" ]]; then
		fail AC-13 "parent A raised link_lost with B absent"
	fi
	cat "$MEASURE"
	pass AC-13e "${MULTI_ABSENT_MINUTES} min with B absent measured, A never lost the link (numbers in multi-measure.txt)"
}
# AC-13f: A and B both connected for MULTI_CONNECTED_MINUTES, baby and A asleep and unplugged. The bounds
# are the planner's thresholds for two connected parents (baby 4 MB, A 2 MB of the app uid's rx+tx); battery is
# recorded only, the emulator's model is too coarse to gate.
CONNECTED_BABY_MAX_BYTES=4194304
CONNECTED_PARENT_MAX_BYTES=2097152
ac13_connected_measure() {
	local s b_start a_start t_begin first brx btx arx atx
	log "AC-13f measurement: A and B connected for ${MULTI_CONNECTED_MINUTES} min, baby and A screens off"
	{
		echo
		echo "AC-13f measurement, A and B both connected for ${MULTI_CONNECTED_MINUTES} min, baby and A unplugged and screens off"
		echo "Gate: baby app uid rx+tx (device if netstats has no uid numbers) <= ${CONNECTED_BABY_MAX_BYTES} B, parent A <= ${CONNECTED_PARENT_MAX_BYTES} B; battery recorded only."
	} >>"$MEASURE"
	for s in "$PARENT" "$PARENT_B"; do adb -s "$s" shell input keyevent KEYCODE_WAKEUP; done
	b_start="$(measure_start "$BABY")"
	a_start="$(measure_start "$PARENT")"
	t_begin="$(device_now_ms "$PARENT")"
	for s in "$BABY" "$PARENT"; do adb -s "$s" shell input keyevent KEYCODE_SLEEP; done
	sleep $((MULTI_CONNECTED_MINUTES * 60))
	# Only what this phase appended to the file: AC-13e's lines above carry the same labels.
	first=$(($(wc -l <"$MEASURE") + 1))
	measure_end "$BABY" baby "$b_start"
	measure_end "$PARENT" parentA "$a_start"
	for s in "$BABY" "$PARENT"; do adb -s "$s" shell dumpsys battery reset >/dev/null 2>&1 || true; done
	read -r brx btx <<<"$(tail -n +"$first" "$MEASURE" | grep -E '^baby \(' | sed -E 's/.*rx ([0-9]+) B, tx ([0-9]+) B.*/\1 \2/')"
	read -r arx atx <<<"$(tail -n +"$first" "$MEASURE" | grep -E '^parentA \(' | sed -E 's/.*rx ([0-9]+) B, tx ([0-9]+) B.*/\1 \2/')"
	[[ -n "${brx:-}" && -n "${arx:-}" ]] || fail AC-13f "could not read the measured bytes back from $MEASURE"
	# The app's own uid bytes when netstats has them: the emulator images move megabytes of their own (Google
	# Messages RCS, Play services) that no setting of ours changes; the device numbers stay in the file
	# (planner amendment to 9.2 after the local multi gate of 2026-12-11, whose baby sent no RTP in the window).
	local urx utx
	read -r urx utx <<<"$(tail -n +"$first" "$MEASURE" | grep -E '^baby: app uid [0-9]+ rx' | sed -E 's/.*rx ([0-9]+) B, tx ([0-9]+) B.*/\1 \2/')"
	[[ -n "${urx:-}" ]] && { brx=$urx; btx=$utx; }
	read -r urx utx <<<"$(tail -n +"$first" "$MEASURE" | grep -E '^parentA: app uid [0-9]+ rx' | sed -E 's/.*rx ([0-9]+) B, tx ([0-9]+) B.*/\1 \2/')"
	[[ -n "${urx:-}" ]] && { arx=$urx; atx=$utx; }
	cat "$MEASURE"
	if [[ -n "$(event_after "$PARENT" 'alert .*kind=link_lost' "$t_begin")" ]]; then
		fail AC-13f "parent A raised link_lost with A and B connected"
	fi
	if [[ -n "$(event_after "$PARENT_B" 'alert .*kind=link_lost' "$t_begin")" ]]; then
		fail AC-13f "parent B raised link_lost with A and B connected"
	fi
	[[ $((brx + btx)) -le $CONNECTED_BABY_MAX_BYTES ]] ||
		fail AC-13f "the baby moved $((brx + btx)) B (rx $brx, tx $btx) in ${MULTI_CONNECTED_MINUTES} min, bound $CONNECTED_BABY_MAX_BYTES B"
	[[ $((arx + atx)) -le $CONNECTED_PARENT_MAX_BYTES ]] ||
		fail AC-13f "parent A moved $((arx + atx)) B (rx $arx, tx $atx) in ${MULTI_CONNECTED_MINUTES} min, bound $CONNECTED_PARENT_MAX_BYTES B"
	pass AC-13f "${MULTI_CONNECTED_MINUTES} min with A and B connected: baby $((brx + btx)) B (bound $CONNECTED_BABY_MAX_BYTES), parent A $((arx + atx)) B (bound $CONNECTED_PARENT_MAX_BYTES), no link_lost on A or B"
}
# AC-13g: both places are held (A connected, B force-stopped without a goodbye, so B keeps its place for
# the 300 s grace). A third parent (the PSK of saved pairing C, on B's emulator) asks to join in a rejoin
# window that the baby parent opens by tapping baby_let_another_join, and must get the places-full notice
# over a real DataChannel. The platform logs no places_full event, so the UI id is the evidence.
ac13_places_full() {
	local t_stop t_tap
	log "AC-13g third parent asks to join when both places are held"
	if [[ "$HAVE_MAESTRO" != 1 ]]; then
		log "AC-13g skipped: no maestro"
		return 0
	fi
	t_stop="$(device_now_ms "$PARENT")"
	adb -s "$PARENT_B" shell am force-stop "$PKG"
	launch "$PARENT_B" parent "$GATE_PSK_C"
	sleep 5
	adb -s "$BABY" shell input keyevent KEYCODE_WAKEUP
	# The button sits on the unlocked baby screen; since simplify-navigation the baby starts in the locked kiosk,
	# which unlocks on hold (500 ms) and slide up (140 dp). Maestro cannot hold before a swipe, so adb draws it.
	adb -s "$BABY" shell "input motionevent DOWN 540 2100; sleep 1; input motionevent MOVE 540 1900; input motionevent MOVE 540 1600; input motionevent MOVE 540 1400; input motionevent UP 540 1400" ||
		fail AC-13g "could not draw the kiosk unlock gesture on the baby"
	t_tap="$(date +%s%3N)"
	maestro_run "$BABY" open-rejoin-window.yaml || fail AC-13g "the baby's let-another-join button (baby_let_another_join) could not be tapped"
	maestro_assert "$PARENT_B" assert-places-full.yaml || fail AC-13g "parent B did not show the places-full notice (parent_places_full_screen) within 30 s of the tap"
	log "AC-13g places-full notice on screen $(($(date +%s%3N) - t_tap)) ms after the tap (includes Maestro start)"
	if [[ -n "$(event_after "$PARENT" 'alert .*kind=link_lost' "$t_stop")" ]]; then
		fail AC-13g "parent A raised link_lost after parent B was stopped"
	fi
	pass AC-13g "a third parent got the places-full notice with A and B holding the places; A kept the link"
}
ac13() {
	local s step
	for step in "${AC13_PLAN[@]}"; do
		case $step in
		start) ac13_start ;;
		drop) ac13_drop_and_rejoin ;;
		claim) ac13_claim ;;
		absent) ac13_measure ;;
		connected) ac13_connected_measure ;;
		places) ac13_places_full ;;
		*) fail AC-13 "unknown step $step" ;;
		esac
	done
	for s in "${DEVICES[@]}"; do ui_clear "$s"; done
	if [[ ${#AC13_PLAN[@]} -lt ${#AC13_ALL_STEPS[@]} ]]; then
		echo "PARTIAL AC-13 (steps: ${AC13_PLAN[*]}) — not the AC-13 evidence" | tee -a "$OUT/summary.txt"
		return 0
	fi
	pass AC-13 "multi-parent: five saved pairings, B drop and escalation, rejoin, claim, measurements, places full"
}
if [[ "${GATE_ONLY:-}" == multi ]]; then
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

# --- quiet-link-no-rtp 2.1: the baby keeps capturing while its sender is detached (design 0) --------
# The core mutes a quiet baby (sender detached); the room level for the noise gate must keep coming.
# GATE_CAPTURE_SECONDS (default 60) is the window; 0 skips it with a NOTE.
if [[ "${GATE_CAPTURE_SECONDS:-60}" != 0 ]]; then
	set +e
	"$ROOT/scripts/poc/capture-detached.sh" "$BABY" "${GATE_CAPTURE_SECONDS:-60}"
	cap=$?
	set -e
	case $cap in
	0) pass QL-2.1 "the baby's AudioRecord kept running for ${GATE_CAPTURE_SECONDS:-60} s with the sender detached" ;;
	2) log "QL-2.1 NOTE: the sender was not detached in this run, nothing proven" ;;
	1) fail QL-2.1 "the baby's AudioRecord stopped while the sender was detached (build option B)" ;;
	*) fail QL-2.1 "capture-detached.sh failed with exit $cap (a script error, not a verdict)" ;;
	esac
fi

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

# Latest epoch ms (the `t=` of a GS_POC line) matching a pattern, or empty.
last_time() {
	adb -s "$1" logcat -d -s GS_POC:I | grep -E "$2" | tail -1 | grep -oE 't=[0-9]+' | head -1 | cut -d= -f2 || true
}
# Value of FIELD in the first matching GS_POC line with t > $3, or empty.
first_field() { # serial pattern since field
	adb -s "$1" logcat -d -s GS_POC:I | grep -E "$2" | awk -v t="$3" -v f="$4" '
		{ match($0, / t=[0-9]+/); if (substr($0, RSTART + 3, RLENGTH - 3) + 0 > t) { match($0, f "=[0-9]+"); print substr($0, RSTART + length(f) + 1, RLENGTH - length(f) - 1); exit } }' || true
}

# One injected cry: AC-3 (alert on the parent within ALERT_MAX_MS) and AC-3b (quiet-link-no-rtp 5.2, the audio
# path after a quiet phase). label: short (after the capture step) or long (after the Doze phase).
# AC-3b limit: the first audio packet leaves the baby within 250 ms of the gate change (measured on the baby's
# own clock by GS_POC rtp_first_out). The packet at the parent and the playback start are reported without a
# limit, corrected by the clock difference of the two devices. Sets DELTA (inject -> alert).
ac3_inject() {
	local label=$1 prev_inj prev_alert prev_gate t_gate out_ms skew_b skew_p since t_in t_play in_ms play_ms
	prev_inj="$(last_time "$BABY" 'inject t=[0-9]+')"
	prev_alert="$(last_time "$PARENT" 'alert .*kind=noise')"
	prev_gate="$(last_time "$BABY" 'send_gate t=[0-9]+ sending=true')"
	adb -s "$BABY" shell am broadcast -a "$INJECT_ACTION" \
		-n "$PKG/$DEBUG_INJECT" --ef rms 0.6 --el duration_ms 3000 >/dev/null
	wait_event_after "$PARENT" 'alert .*kind=noise' "${prev_alert:-0}" 30 || fail AC-3 "no noise alert on parent ($label)"
	T_INJ="$(event_after "$BABY" 'inject t=[0-9]+' "${prev_inj:-0}")"
	T_ALERT="$(event_after "$PARENT" 'alert .*kind=noise' "${prev_alert:-0}")"
	DELTA=$((T_ALERT - T_INJ))
	log "AC-3 ($label) inject→alert ${DELTA} ms (limit ${ALERT_MAX_MS})"
	[[ $DELTA -le $ALERT_MAX_MS ]] || fail AC-3 "alert took ${DELTA} ms ($label)"

	wait_event_after "$BABY" 'rtp_first_out t=[0-9]+' "${prev_gate:-0}" 15 || fail AC-3b "no audio packet left the baby after the gate opened ($label)"
	t_gate="$(event_after "$BABY" 'send_gate t=[0-9]+ sending=true' "${prev_gate:-0}")"
	[[ -n "$t_gate" ]] || fail AC-3b "no send_gate sending=true on the baby ($label)"
	out_ms="$(first_field "$BABY" 'rtp_first_out t=[0-9]+' "$((t_gate - 1))" after_ms)"
	[[ -n "$out_ms" ]] || fail AC-3b "rtp_first_out has no after_ms ($label)"
	skew_b="$(clock_skew_ms "$BABY")"
	skew_p="$(clock_skew_ms "$PARENT")"
	# Parent log times are on the parent's clock: translate the baby's gate time into it (300 ms slack).
	since=$((t_gate + skew_p - skew_b - 300))
	wait_event_after "$PARENT" 'rtp_first_in t=[0-9]+' "$since" 10 || true
	wait_event_after "$PARENT" 'playback_start t=[0-9]+' "$since" 10 || true
	t_in="$(event_after "$PARENT" 'rtp_first_in t=[0-9]+' "$since")"
	t_play="$(event_after "$PARENT" 'playback_start t=[0-9]+' "$since")"
	in_ms=n/a
	play_ms=n/a
	[[ -z "$t_in" ]] || in_ms=$(((t_in - skew_p) - (t_gate - skew_b)))
	[[ -z "$t_play" ]] || play_ms=$(((t_play - skew_p) - (t_gate - skew_b)))
	log "AC-3b ($label) gate→first packet out ${out_ms} ms (limit 250), →first packet at the parent ${in_ms} ms, →playback start ${play_ms} ms (device clocks corrected, skew baby ${skew_b} ms, parent ${skew_p} ms)"
	if [[ "$label" == long && "$DOZE_MINUTES" -lt 10 ]]; then
		echo "NOTE AC-3b — the long-quiet measurement ran after only ${DOZE_MINUTES} min of quiet (quick run), not the 10 minutes the spec names" | tee -a "$OUT/summary.txt"
	fi
	[[ $out_ms -le 250 ]] || fail AC-3b "the first packet left the baby ${out_ms} ms after the gate change ($label, limit 250)"
	maestro_assert "$PARENT" assert-noise-alert.yaml || fail AC-3 "alert not visible on parent ($label)"
	pass "AC-3b-$label" "gate→first packet out ${out_ms} ms (limit 250), →first packet at the parent ${in_ms} ms, →playback start ${play_ms} ms"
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

# --- AC-3b (short quiet): the audio path opens quickly after the quiet minute of the capture step -----------
# Runs before AC-2 so the quiet phase of AC-2 starts clean: the injected cry ends, the gate closes again.
log "AC-3b short quiet phase: one injected cry"
# The parent's screen goes off first, as in use and as in the long phase: the full-screen alert then opens
# over the lock screen. With the screen on, Android shows it as a heads-up instead and assert-noise-alert
# finds no alert_title (CI run 48279401233).
adb -s "$PARENT" shell input keyevent KEYCODE_SLEEP
sleep 2
ac3_inject short
T_GATE_SHORT="$(last_time "$BABY" 'send_gate t=[0-9]+ sending=true')"
wait_event_after "$BABY" 'send_gate t=[0-9]+ sending=false' "$T_GATE_SHORT" 90 || fail AC-3b "the baby's send gate did not close again after the cry (short)"

# --- AC-2: forced Doze, screen off, unplugged: a quiet baby is alive by heartbeats, sends no RTP ----------------
# quiet-link-no-rtp 5.1: the parent does not listen, so the baby sends no audio at all. Liveness is the
# heartbeats the parent receives (GS_POC heartbeat_rx, one per HB_INTERVAL_MS), not audio packets. The baby's
# outbound RTP counter (rtp_out) and the parent's inbound counter (stats) must stand still, and the record
# buffers (mic_buffers, 100/s) must keep arriving, so the noise gate still hears the room.
sleep 12 # the gate is closed again; let the counters settle and a few of each line arrive
adb -s "$BABY" logcat -d -s GS_POC:I | grep ' send_gate ' | tail -1 | grep -q 'sending=false' || fail AC-2 "the baby is not quiet before Doze (latest send_gate is not sending=false)"
P0="$(last_value "$PARENT" 'stats ' packets_received)"
H0="$(last_value "$PARENT" 'heartbeat_rx ' n)"
R0="$(last_value "$BABY" 'rtp_out ' packets_sent)"
M0="$(last_value "$BABY" 'mic_buffers ' n)"
[[ -n "$H0" && -n "$R0" && -n "$M0" ]] || fail AC-2 "missing counters before Doze (heartbeat_rx '${H0:-}', rtp_out '${R0:-}', mic_buffers '${M0:-}')"
P0="${P0:-0}"
log "AC-2 before Doze: heartbeats $H0, baby RTP packets $R0, parent packets $P0, mic buffers $M0; dozing ${DOZE_MINUTES} min"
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
H1="$(last_value "$PARENT" 'heartbeat_rx ' n)"
R1="$(last_value "$BABY" 'rtp_out ' packets_sent)"
M1="$(last_value "$BABY" 'mic_buffers ' n)"
P1="$(last_value "$PARENT" 'stats ' packets_received)"
P1="${P1:-0}"
HB_T="$(last_time "$PARENT" 'heartbeat_rx ')"
AGE=$(($(device_now_ms "$PARENT") - ${HB_T:-0}))
MIN_HB=$((DOZE_MINUTES * 60 * 1000 * 40 / (HB_INTERVAL_MS * 100))) # one heartbeat per HB_INTERVAL_MS; demand at least 40 %
MIN_BUF=$((DOZE_MINUTES * 60 * 100 / 2))                          # 10 ms record callbacks, 100/s; demand at least 50 %
[[ $MIN_HB -ge 1 ]] || MIN_HB=1
log "AC-2 after: heartbeats +$((${H1:-0} - H0)) (need $MIN_HB), baby RTP +$((${R1:-0} - R0)) (need 0), parent packets +$((P1 - P0)) (need 0), mic buffers +$((${M1:-0} - M0)) (need $MIN_BUF), last heartbeat ${AGE} ms ago"
[[ -n "$H1" && $((H1 - H0)) -ge $MIN_HB ]] || fail AC-2 "too few heartbeats reached the parent during Doze (+$((${H1:-0} - H0)), need $MIN_HB)"
[[ $AGE -lt 30000 ]] || fail AC-2 "the parent's last heartbeat is ${AGE} ms old"
[[ -n "$R1" && $((R1 - R0)) -le 0 ]] || fail AC-2 "the quiet baby sent RTP packets during Doze (+$((${R1:-0} - R0)))"
[[ $((P1 - P0)) -le 0 ]] || fail AC-2 "the parent received audio packets while the baby was quiet (+$((P1 - P0)))"
[[ -n "$M1" && $((M1 - M0)) -ge $MIN_BUF ]] || fail AC-2 "the record buffers stopped coming during Doze (+$((${M1:-0} - M0)), need $MIN_BUF)"
if adb -s "$PARENT" logcat -d -s GS_POC:I | grep -q 'alert .*kind=link_lost'; then
	fail AC-2 "parent raised link_lost during Doze"
fi
pass AC-2 "${DOZE_MINUTES} min forced Doze: baby FGS alive, $((H1 - H0)) heartbeats at the parent, 0 RTP packets sent or received while quiet, $((M1 - M0)) record buffers"

# --- AC-3 + AC-3b (long quiet): injected cry after the Doze phase (devices still in Doze) --------------------
ac3_inject long
pass AC-3 "cry alert visible on parent ${DELTA} ms after injection (in Doze)"

# --- AC-10: Wi-Fi flaps on each side (ADR-017 §12) ----------------------------------------------
restore_power
for s in "$BABY" "$PARENT"; do
	adb -s "$s" shell input keyevent KEYCODE_WAKEUP
done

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

# --- AC-14: adaptive start volume on a locked parent, see ac14 above ---
ac14

# --- AC-12: the UI journey runs last, with pm clear before and after (design §5) ---
if [[ "${GATE_UI_JOURNEY:-1}" == 1 ]]; then
	ac12
else
	# Opt-in on CI until emulators stop dropping off adb on the hosted runner (design §6a).
	echo "NOTE AC-12 — UI journey not run (GATE_UI_JOURNEY=0)" | tee -a "$OUT/summary.txt"
fi

# --- Connection model scenarios (CONN-1 … CONN-5), see conn above ---
conn

# --- AC-13: multi-parent, opt-in (GATE_ONLY=multi or GATE_MULTI=1), runs after the UI journey ---
if [[ $MULTI == 1 ]]; then ac13; fi

log "all device criteria passed"
cat "$OUT/summary.txt"
