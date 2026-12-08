#!/usr/bin/env bash
# quiet-link-no-rtp task 2.1 (design §0): does libwebrtc's audio record keep running while the baby's
# sender is detached (RtpSender.setTrack(null, false))? The noise gate reads the room level from that
# record callback, so a stopped record means no noise alert in a quiet room.
#
# Run it while a baby device is connected and muted (the quiet phase of a gate run):
#   scripts/poc/capture-detached.sh <baby-adb-serial> [seconds]      (default 60)
# It needs the GS_POC line `send_gate sending=false` (the platform logs it when it detaches the sender),
# waits the window, then reads logcat: the baby's AudioRecord must not have STOPped during the window.
# Exit 0 = capture kept running (option A holds), 1 = it stopped (build option B), 2 = not applicable
# (no emulator or device, or the sender was never detached, so nothing was proven).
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

start_ms="$(date +%s%3N)"
sleep "$WINDOW"
end_ms="$(date +%s%3N)"

# libwebrtc logs doAudioRecordStateCallback START/STOP with the epoch time stamp (as the gate's AC-11 check).
events="$(adb -s "$SERIAL" logcat -d -v epoch | grep 'doAudioRecordStateCallback' |
	sed -E 's/^ *([0-9]+)\.([0-9]{3}).*(START|STOP).*/\1\2 \3/' || true)"
stops="$(echo "$events" | awk -v a="$start_ms" -v b="$end_ms" '$2 == "STOP" && $1 >= a && $1 <= b { n++ } END { print n + 0 }')"
last="$(echo "$events" | awk -v b="$end_ms" '$1 <= b { s = $2 } END { print s }')"
echo "capture-detached: ${WINDOW} s with the sender detached on $SERIAL: ${stops} AudioRecord stop(s), last event ${last:-none}"
if [[ "$stops" -eq 0 && "$last" == START ]]; then
	echo "PASS capture-detached — the record kept running while the sender was detached (option A)"
else
	echo "FAIL capture-detached — the record stopped while detached: build option B (own AudioRecord for the gate)"
	exit 1
fi
