#!/usr/bin/env bash
# Sourced by gate.sh. Unlocks an emulator's PIN keyguard. Kept apart so a test can source it.
#
# The monitor lies over the lock screen, so input sent blindly reaches the app: typed digits move the focus to a
# control, ENTER presses it, and the app opens that screen as soon as the phone is unlocked. Therefore the PIN
# prompt is requested explicitly and nothing is typed unless the system's window has the focus.

# Only an explicit deviceLocked=0 of the current user counts; anything else is treated as locked.
keyguard_unlocked() { # serial
	local trust
	trust=$(adb -s "$1" shell dumpsys trust 2>/dev/null) || return 1
	grep -F '(current)' <<<"${trust//$'\r'/}" | grep -qE 'deviceLocked=0([^0-9]|$)'
}

# The keyguard and its PIN prompt live in SystemUI's NotificationShade window.
keyguard_has_focus() { # serial
	local windows
	windows=$(adb -s "$1" shell dumpsys window 2>/dev/null) || return 1
	grep -q 'mCurrentFocus=.*NotificationShade' <<<"$windows"
}

unlock_with_pin() { # serial pin
	local serial=$1 pin=$2
	for _ in 1 2 3; do
		keyguard_unlocked "$serial" && return 0
		adb -s "$serial" shell input keyevent KEYCODE_WAKEUP || true
		sleep 1
		adb -s "$serial" shell wm dismiss-keyguard || true
		sleep 2
		keyguard_has_focus "$serial" || continue
		adb -s "$serial" shell input text "$pin" || true
		sleep 2
		# Some keyguards unlock on the last digit; an ENTER then would reach the app.
		keyguard_unlocked "$serial" && return 0
		keyguard_has_focus "$serial" || continue
		adb -s "$serial" shell input keyevent KEYCODE_ENTER || true
		sleep 2
	done
	keyguard_unlocked "$serial"
}
