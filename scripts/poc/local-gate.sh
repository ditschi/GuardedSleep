#!/usr/bin/env bash
# Runs the ADR-015 device gate (AC-1 … AC-4) on this machine: two KVM emulators, the signaling
# image and coturn as Docker containers on one shared network namespace, and scripts/poc/gate.sh
# in a runner container in that same namespace (inside the emulator image, so adb matches).
#   scripts/poc/local-gate.sh            # 30 min Doze
#   DOZE_MINUTES=2 scripts/poc/local-gate.sh
#
# Why everything runs in containers: with rootless Docker, `--network host` is rootlesskit's
# namespace, not the host's, so the host cannot reach the emulators' adb ports. All containers share
# /root/.android so the runner's adb key is the one the emulators trust.
# Needs: read/write /dev/kvm, Docker, a debug APK built with the test CA (`GS_TEST_CA=1 just build-android`,
# scripts/gradle.sh; CI does the same) because the apps reach the signaling server over wss.
# KEEP_ENV=1 leaves emulators, signaling and TURN running afterwards and reuses them when present
# (fast loop; scripts/poc/adb.sh talks to them, `docker rm -f gs-gate-baby gs-gate-parent gs-gate-parent-b gs-gate-signaling gs-gate-tls gs-gate-turn` ends it).
# Audio stays enabled in the emulators: AC-2 measures received audio packets.
# Maestro (UI assertions and the AC-12 journey): the mise-pinned install is mounted read-only into the
# runner; without it the gate prints "SKIPPED: gate-ui needs maestro", and under GS_STRICT=1 it fails.
# GATE_ONLY=release runs the R8 release APK (throwaway key, system-CA test trust) through the AC-12 journey only (add-android-release D4),
# GATE_ONLY=ui runs the install and the AC-12 journey only, GATE_ONLY=ambient the install and the AC-14 adaptive start volume phase only, GATE_ONLY=ac1 stops after AC-1.
# Opt-in AC-13 multi-parent phase (three emulators; the default gate never starts the third): GATE_ONLY=multi,
# or GATE_MULTI=1 to run it after the other phases. The third emulator is gs-gate-parent-b (5558/8558); it
# needs about 2 GB more RAM. MULTI_DROP_MINUTES (6), MULTI_ABSENT_MINUTES (30) and MULTI_CONNECTED_MINUTES (30) shape the phase, and
# GATE_MULTI_STEPS=start,drop,… runs single AC-13 steps (combine with KEEP_ENV=1; a subset prints PARTIAL, never the AC-13 pass), see gate.sh.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
# shellcheck source=tools/poc-images.env
source "$ROOT/tools/poc-images.env"
EMU_IMAGE="${EMULATOR_IMAGE:-guardedsleep-android-emulator:local}"
SIG_IMAGE="${SIGNALING_IMAGE:-guardedsleep-signaling:local}"
OUT="${OUT:-$ROOT/target/poc-gate}"
APK="${APK:-$ROOT/apps/android/app/build/outputs/apk/debug/guardedsleep-debug.apk}"
# GATE_ONLY=release (add-android-release D4): the R8 release APK from `just build-android`, re-signed with a
# throwaway key that scripts/poc/release-gate-sign.sh generates and removes inside this run. It embeds no test
# CA, so gate.sh installs the CA as a system CA of the emulators; the debug-APK checks below do not apply.
RELEASE_MODE=0
if [[ "${GATE_ONLY:-}" == release ]]; then
	RELEASE_MODE=1
	"$ROOT/scripts/poc/release-gate-sign.sh" "${RELEASE_UNSIGNED_APK:-$ROOT/apps/android/app/build/outputs/apk/release/guardedsleep-release-unsigned.apk}" "$ROOT/target/release-gate/guardedsleep-release-gate.apk"
	APK="$ROOT/target/release-gate/guardedsleep-release-gate.apk"
fi
# Not 8787: a dev stack (docker/stack) may already own that port, and a stale server answers every hello.
SIGNAL_PORT="${SIGNAL_PORT:-18787}"
# The apps reach the signaling server through a TLS front on this port (wss, like release): an own relay
# is an `r:` mailbox, which is always wss (openspec add-offline-lan, "TLS for the test servers").
TLS_PORT=$((SIGNAL_PORT + 1))
# The emulators' shared ~/.android (adb key, AVD state) lives outside OUT: CI uploads OUT as an artifact,
# and the files the containers write there are unreadable for the runner (EACCES) and must not be published.
ANDROID_HOME_DIR="${GATE_ANDROID_HOME:-$ROOT/target/poc-android-home}"
[[ "${DOZE_MINUTES:-30}" =~ ^[0-9]{1,3}$ ]] || {
	echo "local-gate: DOZE_MINUTES must be an integer (got '${DOZE_MINUTES}')" >&2
	exit 2
}
# The AC-12 pairing code (a pairing secret of the throwaway emulators) lives here for the canary only:
# outside OUT, which CI uploads, and deleted on every exit path after the canary.
SECRET_DIR="${GATE_SECRET_DIR:-$ROOT/target/poc-gate-secret}"
case "$SECRET_DIR" in "$ROOT"/target/*) ;; *)
	echo "local-gate: GATE_SECRET_DIR must be inside $ROOT/target (mounted at /workspace)" >&2
	exit 2
	;;
esac
mkdir -p "$OUT" "$ANDROID_HOME_DIR"
rm -rf "$SECRET_DIR"

# Pinned Maestro from mise (docs: mise.toml). `mise where` prints the install dir of the pinned version.
MAESTRO_HOME="${MAESTRO_HOME:-}"
if [[ -z "$MAESTRO_HOME" ]] && command -v mise >/dev/null 2>&1; then
	MAESTRO_HOME="$(cd "$ROOT" && mise where maestro 2>/dev/null || true)"
fi
if [[ -n "$MAESTRO_HOME" && ! -x "$MAESTRO_HOME/bin/maestro" ]]; then MAESTRO_HOME=""; fi
if [[ -z "$MAESTRO_HOME" && "${GS_STRICT:-0}" == 1 ]]; then
	echo "local-gate: Maestro is not installed and GS_STRICT=1 (mise install maestro)" >&2
	exit 1
fi

[[ -r /dev/kvm && -w /dev/kvm ]] || {
	echo "local-gate: /dev/kvm missing or not accessible (run scripts/check-kvm.sh)" >&2
	exit 1
}
[[ -f "$APK" ]] || {
	echo "local-gate: APK not found: $APK" >&2
	exit 1
}
case "$APK" in "$ROOT"/*) ;; *)
	echo "local-gate: APK must be inside the repository (mounted at /workspace)" >&2
	exit 1
	;;
esac
case "$OUT" in "$ROOT"/*) ;; *)
	echo "local-gate: OUT must be inside the repository (mounted at /workspace)" >&2
	exit 1
	;;
esac
# The apps dial wss to a test CA leaf: a debug APK built without the CA fails every connection.
# Capture the listing: `unzip | grep -q` under pipefail fails on SIGPIPE once grep has matched and
# closed the pipe (a 37 MB APK lists far more than a pipe buffer), which reported a present CA as missing.
if [[ $RELEASE_MODE == 0 ]] && command -v unzip >/dev/null 2>&1; then
	apk_listing="$(unzip -Z1 "$APK")"
	if ! grep -q '^res/raw/gs_test_ca' <<<"$apk_listing"; then
		echo "local-gate: the APK does not embed the test CA; build it with GS_TEST_CA=1 just build-android" >&2
		exit 1
	fi
fi
docker image inspect "$EMU_IMAGE" >/dev/null 2>&1 || docker build -t "$EMU_IMAGE" "$ROOT/docker/android-emulator"
# Always rebuild (cached): a stale server image speaks an older protocol and fails every hello.
docker build -q -t "$SIG_IMAGE" -f "$ROOT/docker/signaling-server/Dockerfile" "$ROOT" >/dev/null

MULTI=0
if [[ "${GATE_ONLY:-}" == multi || "${GATE_MULTI:-0}" == 1 ]]; then MULTI=1; fi
SERIALS=(emulator-5554 emulator-5556)
if [[ $MULTI == 1 ]]; then SERIALS+=(emulator-5558); fi
CONTAINERS=(gs-gate-baby gs-gate-parent gs-gate-parent-b gs-gate-signaling gs-gate-tls gs-gate-turn gs-gate-signaling-conn gs-gate-tls-conn gs-gate-turn-conn gs-gate-maestro)
# The canary scans these too: the signaling server must not log a key, room id or SDP.
save_logs() {
	for c in "${CONTAINERS[@]}"; do docker logs "$c" >"$OUT/$c.log" 2>&1 || true; done
}
drop_secret() { rm -rf "$SECRET_DIR"; }
cleanup() {
	save_logs
	drop_secret
	docker rm -f "${CONTAINERS[@]}" >/dev/null 2>&1 || true
}
keep_cleanup() {
	save_logs
	drop_secret
	docker rm -f gs-gate-maestro >/dev/null 2>&1 || true
}
KEEP_ENV="${KEEP_ENV:-0}"
running() { [[ "$(docker inspect -f '{{.State.Running}}' "$1" 2>/dev/null)" == "true" ]]; }
if [[ "$KEEP_ENV" == "1" ]]; then
	trap keep_cleanup EXIT
else
	trap cleanup EXIT
fi
# GS_RUN_TIMEOUT's kill (TERM) and Ctrl-C must run the EXIT trap too; a bash that dies on the signal
# skips it and leaves the containers behind (an orphaned Maestro container held the heavy slot for hours).
trap 'exit 143' TERM
trap 'exit 130' INT
REUSE=0
if [[ "$KEEP_ENV" == "1" ]] && running gs-gate-baby && running gs-gate-parent && running gs-gate-signaling && running gs-gate-turn; then
	REUSE=1
	# Pick up the current server image if it changed; emulators and TURN stay.
	docker rm -f gs-gate-signaling gs-gate-tls >/dev/null 2>&1 || true
else
	docker rm -f "${CONTAINERS[@]}" >/dev/null 2>&1 || true
fi

start_emulator() {
	local name=$1 port=$2 grpc=$3
	docker run -d --name "$name" --network host --device /dev/kvm --shm-size 2g \
		-v "$ANDROID_HOME_DIR:/root/.android" \
		--entrypoint /opt/android-sdk/emulator/emulator "$EMU_IMAGE" \
		-avd guardedsleep_e2e -port "$port" -grpc "$grpc" -no-window -no-snapshot -no-boot-anim \
		-gpu swiftshader_indirect -accel on -memory 2048 -cores 2 >/dev/null
}
if [[ $REUSE == 0 ]]; then
	start_emulator gs-gate-baby 5554 8554
	start_emulator gs-gate-parent 5556 8556
fi
if [[ $MULTI == 1 ]] && ! running gs-gate-parent-b; then
	docker rm -f gs-gate-parent-b >/dev/null 2>&1 || true
	start_emulator gs-gate-parent-b 5558 8558
fi

docker run -d --name gs-gate-signaling --network host \
	-e NODE_ENV=development -e STUN_DISABLED=1 -e GS_LOG_EVENTS=1 -e PORT="$SIGNAL_PORT" -e SIGNALING_ALLOWED_ORIGINS=http://localhost "$SIG_IMAGE" >/dev/null
sleep 2
running gs-gate-signaling || {
	echo "local-gate: signaling container exited (port $SIGNAL_PORT busy?):" >&2
	docker logs gs-gate-signaling >&2 || true
	exit 1
}
# The TLS front (scripts/dev-tls-front.mjs, Node built-ins only) runs in the same network namespace as
# the emulators and the signaling container: with rootless Docker the host cannot reach either. The test
# CA persists in target/dev-tls (the APK trusts it, see GS_TEST_CA in scripts/gradle.sh); the leaf is new
# per run. Nothing generated is committed. The front listens on loopback only (its default): the apps
# dial wss://localhost through `adb reverse`, which connects to localhost in this namespace, and nothing
# in the gate uses 10.0.2.2:TLS_PORT (only TURN does). Set DEV_TLS_LAN=1 for the front only if that changes.
"$ROOT/scripts/dev-tls-cert.sh" >/dev/null
docker run -d --name gs-gate-tls --network host -v "$ROOT/target/dev-tls:/tls:ro" \
	-v "$ROOT/scripts/dev-tls-front.mjs:/front.mjs:ro" "$NODE_IMAGE" \
	node /front.mjs --listen "$TLS_PORT" --target "$SIGNAL_PORT" --cert /tls/leaf.crt --key /tls/leaf.key >/dev/null
sleep 1
running gs-gate-tls || {
	echo "local-gate: TLS front container exited (port $TLS_PORT busy?):" >&2
	docker logs gs-gate-tls >&2 || true
	exit 1
}
# Connection-model stack (alpha-connection-model task 5.4, gate.sh `conn`): a second signaling server that
# issues 60-second TURN credentials of a REST-secret coturn in the project profile, a relay tap in front of
# it. The core refuses an IPv4 literal as the host of a wss:// mailbox (`invite/address.rs`) and accepts a TURN
# set only from the host of the mailbox that sent it (`ice/relay_ice.rs`), so the apps dial wss://localhost and
# the issued TURN URL is `turn:localhost:<port>?transport=tcp`; both ports are `adb reverse`d (TCP only) to this
# namespace. Ports sit next to the main server's. The secret is per run, never printed; coturn's `--verbose` log is what the checks below read.
CONN_PORT=$((SIGNAL_PORT + 10))
CONN_TLS_PORT=$((SIGNAL_PORT + 11))
CONN_CTL_PORT=$((SIGNAL_PORT + 12))
CONN_TURN_PORT=3479
CONN_SECRET="$(openssl rand -hex 16)"
docker rm -f gs-gate-signaling-conn gs-gate-tls-conn gs-gate-turn-conn >/dev/null 2>&1 || true
GATE_TURN_RELAY_IP_CONN="${GATE_TURN_RELAY_IP:-}"
if [[ -z "$GATE_TURN_RELAY_IP_CONN" ]]; then
	if docker info --format '{{.SecurityOptions}}' 2>/dev/null | grep -q 'name=rootless'; then
		GATE_TURN_RELAY_IP_CONN=10.0.2.100
	else
		GATE_TURN_RELAY_IP_CONN=127.0.0.1
	fi
fi
# The image entrypoint evals its arguments: no shell characters in the values (hex only here).
docker run -d --name gs-gate-turn-conn --network host "$COTURN_IMAGE" \
	-n --log-file=stdout --no-cli --fingerprint --lt-cred-mech --use-auth-secret --static-auth-secret="$CONN_SECRET" \
	--realm=guardedsleep.poc --listening-port="$CONN_TURN_PORT" --listening-ip=0.0.0.0 \
	--relay-ip="$GATE_TURN_RELAY_IP_CONN" --allow-loopback-peers --min-port=49300 --max-port=49400 \
	--user-quota=12 --max-allocate-lifetime=120 --stale-nonce=600 --verbose >/dev/null
docker run -d --name gs-gate-signaling-conn --network host \
	-e NODE_ENV=development -e STUN_DISABLED=1 -e GS_LOG_EVENTS=1 -e PORT="$CONN_PORT" \
	-e PUBLIC_HOST=localhost -e TURN_URLS="turn:localhost:$CONN_TURN_PORT?transport=tcp" -e TURN_SECRET="$CONN_SECRET" -e TURN_TTL_S=60 \
	-e TURN_MAX_LIVE_PER_ADDR=20 -e SIGNALING_ALLOWED_ORIGINS=http://localhost "$SIG_IMAGE" >/dev/null
docker run -d --name gs-gate-tls-conn --network host -v "$ROOT/target/dev-tls:/tls:ro" \
	-v "$ROOT/scripts/poc/relay-tap.mjs:/tap.mjs:ro" "$NODE_IMAGE" \
	node /tap.mjs --listen "$CONN_TLS_PORT" --target "$CONN_PORT" --cert /tls/leaf.crt --key /tls/leaf.key --control "$CONN_CTL_PORT" >/dev/null
sleep 2
for c in gs-gate-turn-conn gs-gate-signaling-conn gs-gate-tls-conn; do
	running "$c" || {
		echo "local-gate: $c exited:" >&2
		docker logs "$c" >&2 || true
		exit 1
	}
done

if [[ $REUSE == 0 ]]; then
# The relay address coturn hands out must be one the emulators can use as a TURN peer. With rootful Docker the
# loopback relay works. Rootless Docker runs `--network host` containers in a slirp4netns namespace whose only
# address besides loopback is 10.0.2.100 (default of rootlesskit's slirp4netns driver), and the emulators' 10.0.2.2
# alias reaches that namespace: loopback relays then never answer an ICE check unless relay_only hides the other
# candidates (add-android-release release gate, 2026-12-10). Override with GATE_TURN_RELAY_IP.
# https://docs.docker.com/engine/security/rootless/#networking-errors
if [[ -z "${GATE_TURN_RELAY_IP:-}" ]]; then
	if docker info --format '{{.SecurityOptions}}' 2>/dev/null | grep -q 'name=rootless'; then
		GATE_TURN_RELAY_IP=10.0.2.100
	else
		GATE_TURN_RELAY_IP=127.0.0.1
	fi
fi
# GATE_TURN_EXTRA is deliberately unquoted: it holds zero or more coturn flags.
# shellcheck disable=SC2086
# Test-only TURN credentials (poc/poc); loopback peers let both relay allocations reach each other.
docker run -d --name gs-gate-turn --network host "$COTURN_IMAGE" \
	-n --log-file=stdout --no-cli --fingerprint --lt-cred-mech --user=poc:poc --realm=guardedsleep.poc \
	--listening-port=3478 --listening-ip=0.0.0.0 --relay-ip="${GATE_TURN_RELAY_IP:-127.0.0.1}" --allow-loopback-peers \
	--min-port=49160 --max-port=49260 ${GATE_TURN_EXTRA:-} >/dev/null
fi

APK_IN="/workspace/${APK#"$ROOT"/}"
OUT_IN="/workspace/${OUT#"$ROOT"/}"
MAESTRO_MOUNT=()
if [[ -n "$MAESTRO_HOME" ]]; then MAESTRO_MOUNT=(-v "$MAESTRO_HOME:/opt/maestro:ro"); fi
# Maestro: no analytics, no update check (AGENTS.md §7.5; the same names as mise.toml [env]); a 1 GB
# heap (gate-ui-journeys design §6). Its debug output stays inside this --rm container.
# Named, so the EXIT trap removes it even when the docker client was killed (--rm alone does not).
docker rm -f gs-gate-maestro >/dev/null 2>&1 || true
docker run --rm --name gs-gate-maestro --network host -v "$ROOT:/workspace" -v "$ANDROID_HOME_DIR:/root/.android" "${MAESTRO_MOUNT[@]}" \
	-e GATE_ONLY -e GATE_MULTI -e MULTI_DROP_MINUTES -e MULTI_ABSENT_MINUTES -e MULTI_CONNECTED_MINUTES -e GATE_MULTI_STEPS -e GATE_UI_JOURNEY -e DOZE_MINUTES -e ALERT_MAX_MS -e HB_INTERVAL_MS -e ALARM_AFTER_MS -e GS_STRICT -e GATE_SECRET_DIR="/workspace/${SECRET_DIR#"$ROOT"/}" \
	-e MAESTRO_CLI_NO_ANALYTICS="${MAESTRO_CLI_NO_ANALYTICS:-1}" \
	-e MAESTRO_CLI_ANALYSIS_NOTIFICATION_DISABLED="${MAESTRO_CLI_ANALYSIS_NOTIFICATION_DISABLED:-true}" \
	-e MAESTRO_DISABLE_UPDATE_CHECK="${MAESTRO_DISABLE_UPDATE_CHECK:-true}" \
	-e MAESTRO_OPTS="${GATE_MAESTRO_OPTS:--Xmx1g}" \
	-e CONN_SIGNAL="wss://localhost:$CONN_TLS_PORT" -e CONN_CTL="http://127.0.0.1:$CONN_CTL_PORT" -e CONN_TURN_PORT="$CONN_TURN_PORT" -e GATE_CONN_LONG -e CONN_LONG_MINUTES \
	-e SIGNAL="wss://localhost:$TLS_PORT" -e SIGNAL_PORT="$SIGNAL_PORT" -e TLS_PORT="$TLS_PORT" -e APK="$APK_IN" -e OUT="$OUT_IN" -e BABY_SERIAL=emulator-5554 -e PARENT_SERIAL=emulator-5556 -e PARENT_B_SERIAL=emulator-5558 -e SERIALS="${SERIALS[*]}" \
	--entrypoint bash "$EMU_IMAGE" -c '
		set -euo pipefail
		[[ -x /opt/maestro/bin/maestro ]] && export PATH="/opt/maestro/bin:$PATH"
		for serial in $SERIALS; do
			timeout 300 adb -s "$serial" wait-for-device
			for _ in $(seq 1 150); do
				[[ "$(adb -s "$serial" shell getprop sys.boot_completed 2>/dev/null | tr -d "\r")" == "1" ]] && break
				sleep 2
			done
			for s in window_animation_scale transition_animation_scale animator_duration_scale; do
				adb -s "$serial" shell settings put global "$s" 0
			done
			# The apps dial wss://localhost:$TLS_PORT: reverse it to the TLS front in this namespace
			# (https://developer.android.com/tools/adb#forwardports). TURN stays on 10.0.2.2.
			adb -s "$serial" reverse "tcp:$TLS_PORT" "tcp:$TLS_PORT"
			# The connection-model stack (CONN_SIGNAL, and its TURN over TCP).
			adb -s "$serial" reverse "tcp:${CONN_SIGNAL##*:}" "tcp:${CONN_SIGNAL##*:}"
			adb -s "$serial" reverse "tcp:$CONN_TURN_PORT" "tcp:$CONN_TURN_PORT"
			echo "local-gate: $serial booted"
		done
		curl -sf http://127.0.0.1:$SIGNAL_PORT/healthz >/dev/null && echo "local-gate: signaling healthy"
		curl -sf --cacert /workspace/target/dev-tls/ca.crt "https://localhost:$TLS_PORT/healthz" >/dev/null && echo "local-gate: TLS front healthy"
		/workspace/scripts/poc/gate.sh
	'

# AC-12 hermetic check: the journey only counts if both devices met on THIS gate's signaling server in
# its time window (a silent fallback to another server would pair nothing here). The relay event log
# (GS_LOG_EVENTS) names roles only, never an address, a room or a key. docker owns the logs, so the
# check lives here and not in gate.sh.
if [[ -f "$OUT/ac12-window.txt" ]]; then
	read -r w_from w_to <"$OUT/ac12-window.txt"
	joined="$(docker logs --since "$w_from" --until "$((w_to + 1))" gs-gate-signaling 2>&1 | grep -c 'joined as' || true)"
	babies="$(docker logs --since "$w_from" --until "$((w_to + 1))" gs-gate-signaling 2>&1 | grep -c 'joined as baby' || true)"
	if [[ "$joined" -ge 2 && "$babies" -ge 1 ]]; then
		echo "PASS AC-12b — $joined members joined on the gate's own signaling server during the UI journey" | tee -a "$OUT/summary.txt" || true # CI: the runner writes summary.txt as root, the host cannot append
	else
		echo "FAIL AC-12b — only $joined member join(s) on the gate's signaling server during the UI journey (did a device use another relay?)" | { tee -a "$OUT/summary.txt" || true; } >&2
		exit 1
	fi
fi

# Connection-model coturn log (gate.sh `conn`): the relayed calls allocated with the server-issued REST
# credentials (username "<expiry>:<id>"), and no attempt ran into the per-user quota (--user-quota=12).
# Ran only when the phase did (the default gate and GATE_ONLY=conn).
if [[ -z "${GATE_ONLY:-}" || "${GATE_ONLY:-}" == conn ]]; then
	docker logs gs-gate-turn-conn >"$OUT/gs-gate-turn-conn.log" 2>&1 || true
	allocs="$(grep -cE 'ALLOCATE processed, success' "$OUT/gs-gate-turn-conn.log" || true)"
	quota="$(grep -ci 'Allocation Quota Reached' "$OUT/gs-gate-turn-conn.log" || true)"
	if [[ "$allocs" -ge 8 && "$quota" -eq 0 ]]; then
		echo "PASS CONN-6 — coturn (REST credentials, quota 12): $allocs successful allocations, no 'Allocation Quota Reached'" | tee -a "$OUT/summary.txt" || true
	else
		echo "FAIL CONN-6 — coturn log: $allocs successful allocations (need at least 8), $quota quota refusals (need 0), see $OUT/gs-gate-turn-conn.log" | { tee -a "$OUT/summary.txt" || true; } >&2
		exit 1
	fi
fi

# Log canary (AGENTS.md section 7.6): the gate paired with known keys; none of them, nothing derived
# from them and no plaintext SDP may be in any log of the run. Runs on the host (the runner container
# above has no Rust toolchain) over everything the gate wrote to OUT.
save_logs
log_dir="${OUT#"$ROOT"/}"
canary_extra=()
if [[ -f "$SECRET_DIR/code" ]]; then canary_extra=(--extra-canary-file "${SECRET_DIR#"$ROOT"/}/code"); fi
"$ROOT/scripts/poc/canary-scan.sh" "${canary_extra[@]}" "$log_dir" || {
	echo "local-gate: LOG CANARY FAILED: a secret or plaintext SDP is in a gate log (names above, files in $log_dir)" >&2
	exit 1
}
drop_secret
