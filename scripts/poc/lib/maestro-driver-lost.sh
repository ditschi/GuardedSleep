#!/usr/bin/env bash
# Sourced by gate.sh. Decides from a Maestro junit report whether Maestro lost its device driver (infrastructure),
# as opposed to a failed assertion (an app failure, never retried). Kept apart so a test can source it.
#   "Unknown error"                          CI runs 19b7d692, 7e282d82: the driver was force-stopped 1 s in.
#   "Device server died" / DeviceServerDied  runs 47203854616 and 49057880491 (CONN-3 stop-baby): the gRPC stream
#   Exception / "StatusRuntimeException:     to the driver broke before the first step (Orchestra.initJsEngine, 0.2 s).
#   UNAVAILABLE"
# An element that is not found reports "Element not found" or "Assertion is false" and matches none of these.
maestro_report_lost_driver() { # report.xml
	grep -qE "Unknown error|Device server died|DeviceServerDiedException|StatusRuntimeException: UNAVAILABLE" "$1" 2>/dev/null
}
