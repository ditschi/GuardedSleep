#!/usr/bin/env bash
# quiet-link-no-rtp task 2.1 (design §0): does libwebrtc's audio record keep running while the baby's
# sender is detached (RtpSender.setTrack(null, false))? The noise gate reads the room level from that
# record callback, so a stopped record means no noise alert in a quiet room.
#
# Run it while a baby device is connected and muted (the quiet phase of a gate run):
#   scripts/poc/capture-detached.sh <baby-adb-serial> [seconds]      (default 60)
# It needs the GS_POC line `send_gate sending=false` (the platform logs it when it detaches the sender),
# waits the window, then reads logcat. The record buffers must keep arriving: the baby logs the running
# count of capture buffers as `GS_POC mic_buffers n=<count>` every 5 s, and the count must grow by at least
# half of the 10 ms buffer rate (100/s) over the window while `send_gate sending=false` is still the latest
# send_gate line. The source does not matter: libwebrtc's record stops while the sender is detached, and the
# own gate recorder (option B, `GateCaptureHandover`) takes over. The readings are up to 5 s stale at each
# end, so use a window of at least 10 s (the default is 60).
# Exit 0 = buffers kept arriving, 1 = the buffers stopped coming (the noise gate is blind while quiet),
# 2 = not applicable (no emulator or device, the sender was never detached or was reopened during the
# window, so nothing was proven).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
# shellcheck source=../lib/require.sh
source "$ROOT/scripts/lib/require.sh"
require capture-detached adb

SERIAL="${1:?usage: capture-detached.sh <baby-adb-serial> [seconds]}"
WINDOW="${2:-60}"

detached="$(adb -s "$SERIAL" logcat -d -s GS_POC:I | grep -c 'send_gate .*sending=false' || true)"
if [[ "$detached" -eq 0 ]]; then
	echo "capture-detached: the sender was never detached on $SERIAL (no send_gate sending=false); nothing proven" >&2
	exit 2
fi

# Latest GS_POC value of a field: last_field <event> <field> -> number, empty when no such line.
last_field() {
	adb -s "$SERIAL" logcat -d -s GS_POC:I | grep -E " $1 t=" | tail -1 | grep -oE "$2=[0-9]+" | cut -d= -f2 || true
}

buffers0="$(last_field mic_buffers n)"
sleep "$WINDOW"

# The sender must still have been detached at the end (the latest send_gate line), or the window proves nothing.
if ! adb -s "$SERIAL" logcat -d -s GS_POC:I | grep ' send_gate ' | tail -1 | grep -q 'sending=false'; then
	echo "capture-detached: the sender was attached again during the window on $SERIAL; nothing proven" >&2
	exit 2
fi
buffers1="$(last_field mic_buffers n)"
need=$((WINDOW * 100 / 2))
if [[ -z "$buffers0" || -z "$buffers1" ]]; then
	echo "FAIL capture-detached — no GS_POC mic_buffers line on $SERIAL (before: ${buffers0:-none}, after: ${buffers1:-none})"
	exit 1
fi
gain=$((buffers1 - buffers0))
echo "capture-detached: ${gain} record buffers in ${WINDOW} s (need at least ${need}, 100/s expected)"
if [[ "$gain" -ge "$need" ]]; then
	echo "PASS capture-detached — ${gain} capture buffers arrived while the sender was detached"
else
	echo "FAIL capture-detached — too few capture buffers while detached: the noise gate gets no level in a quiet room"
	exit 1
fi
