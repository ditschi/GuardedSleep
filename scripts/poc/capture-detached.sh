#!/usr/bin/env bash
# quiet-link-no-rtp task 2.1 (design §0): does libwebrtc's audio record keep running while the baby's
# sender is detached (RtpSender.setTrack(null, false))? The noise gate reads the room level from that
# record callback, so a stopped record means no noise alert in a quiet room.
#
# Run it while a baby device is connected and muted (the quiet phase of a gate run):
#   scripts/poc/capture-detached.sh <baby-adb-serial> [seconds]      (default 60)
# It needs the GS_POC line `send_gate sending=false` (the platform logs it when it detaches the sender),
# waits the window, then reads logcat. Two things must hold: the baby's AudioRecord did not STOP during the
# window, and the record buffers kept arriving: the baby logs the running count of record callbacks as
# `GS_POC mic_buffers n=<count>` every 5 s, and the count must grow by at least half of the 10 ms callback
# rate (100/s) over the window while `send_gate sending=false` is still the latest send_gate line. The
# readings are up to 5 s stale at each end, so use a window of at least 10 s (the default is 60).
# Exit 0 = capture kept running (option A holds), 1 = it stopped or the buffers stopped coming (build
# option B), 2 = not applicable (no emulator or device, the sender was never detached or was reopened
# during the window, so nothing was proven).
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
start_ms="$(date +%s%3N)"
sleep "$WINDOW"
end_ms="$(date +%s%3N)"

# libwebrtc logs doAudioRecordStateCallback START/STOP with the epoch time stamp (as the gate's AC-11 check).
events="$(adb -s "$SERIAL" logcat -d -v epoch | grep 'doAudioRecordStateCallback' |
	sed -E 's/^ *([0-9]+)\.([0-9]{3}).*(START|STOP).*/\1\2 \3/' || true)"
stops="$(echo "$events" | awk -v a="$start_ms" -v b="$end_ms" '$2 == "STOP" && $1 >= a && $1 <= b { n++ } END { print n + 0 }')"
last="$(echo "$events" | awk -v b="$end_ms" '$1 <= b { s = $2 } END { print s }')"
echo "capture-detached: ${WINDOW} s with the sender detached on $SERIAL: ${stops} AudioRecord stop(s), last event ${last:-none}"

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
if [[ "$stops" -eq 0 && "$last" == START && "$gain" -ge "$need" ]]; then
	echo "PASS capture-detached — the record kept running and delivered ${gain} buffers while the sender was detached (option A)"
else
	echo "FAIL capture-detached — the record stopped or delivered too few buffers while detached: build option B (own AudioRecord for the gate)"
	exit 1
fi
