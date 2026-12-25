#!/usr/bin/env bash
# Size budget of the WASM core in the built web client (openspec add-quality-gates, "Fuzzing and size
# budgets"): fails when the .wasm files in apps/web/dist exceed WASM_MAX_BYTES together. Run after the
# web build (`just build-web`). SKIPPED without a built client, FAILED with GS_STRICT=1.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
DIST="${DIST:-$ROOT/apps/web/dist}"
# Measured 2026-12-24: 1159694 bytes; the limit leaves about 20 %.
WASM_MAX_BYTES="${WASM_MAX_BYTES:-1400000}"

# shellcheck source=require.sh
source "$ROOT/scripts/lib/require.sh"

total=0
found=0
if [ -d "$DIST" ]; then
	while IFS= read -r -d '' file; do
		size=$(stat -c %s "$file")
		echo "${file#"$DIST"/}: $size bytes"
		total=$((total + size))
		found=$((found + 1))
	done < <(find "$DIST" -type f -name '*.wasm' -print0)
fi
[ "$found" -gt 0 ] || gs_unmet web-size-check "a built web client with a .wasm file in $DIST (run 'just build-web')"

echo "wasm total: $total bytes (limit $WASM_MAX_BYTES)"
if [ "$total" -gt "$WASM_MAX_BYTES" ]; then
	echo "FAIL size budget: the web client's WASM is $total bytes"
	exit 1
fi
echo "PASS size budget: the web client's WASM is $total bytes"
