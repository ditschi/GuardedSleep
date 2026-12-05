#!/usr/bin/env bash
# Fetches one pinned sound-classification model (spike-sound-classification) and its label list into
# the sound-lab cache and into the debug app's assets, verifying SHA-256. Fails on a mismatch.
#   scripts/sound-model.sh [yamnet|ced-tiny|ced-mini]   (default: yamnet, the comparison winner)
# The assets folder holds exactly one model: a fetch replaces any other one.
# GS_SOUND_MODEL_SHA256 overrides the pinned model hash (the self-test uses it to prove a wrong
# hash fails). GS_SOUND_CACHE overrides the cache root (default ~/.cache/guardedsleep/sound-lab).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

HF=https://huggingface.co
# The default is the winner of the host comparison (openspec/changes/spike-sound-classification/results).
MODEL="${1:-yamnet}"
case "$MODEL" in
yamnet)
	MODEL_URL=$HF/jafet21/yamnetonnx/resolve/main/yamnet.onnx
	MODEL_SHA=04e27fca08e7a3aea2630d1a63a51e6b437c803e0ff6e26399f80870ac251dda
	LABELS_URL=$HF/jafet21/yamnetonnx/resolve/main/yamnet_class_map.csv
	LABELS_SHA=cdf24d193e196d9e95912a2667051ae203e92a2ba09449218ccb40ef787c6df2
	;;
ced-tiny | ced-mini)
	REPO=sherpa-onnx-${MODEL}-audio-tagging-2024-04-19
	MODEL_URL=$HF/k2-fsa/$REPO/resolve/main/model.onnx
	LABELS_URL=$HF/k2-fsa/$REPO/resolve/main/class_labels_indices.csv
	LABELS_SHA=cdd1049833c4b86127c2773ac0d14a2754b6a6d0d1798002ed5c66e699708429
	if [ "$MODEL" = ced-tiny ]; then
		MODEL_SHA=afe72c1243ec84157d12231e4ea15152a7b438273f6eb06d260fac3e4dd2a4df
	else
		MODEL_SHA=d420f8b05b7850d9b5cdbffd944d5fff6dad5c9942c6be232a3230db42d757b8
	fi
	;;
*)
	echo "usage: scripts/sound-model.sh <yamnet|ced-tiny|ced-mini>" >&2
	exit 2
	;;
esac
MODEL_SHA="${GS_SOUND_MODEL_SHA256:-$MODEL_SHA}"

ID=$MODEL
CACHE="${GS_SOUND_CACHE:-$HOME/.cache/guardedsleep/sound-lab}/models/$ID"
ASSETS="$ROOT/apps/android/app/src/debug/assets/sound"
mkdir -p "$CACHE" "$ASSETS"

# fetch <url> <sha256> <destination>: keeps a cached file whose hash matches, else downloads.
fetch() {
	local url=$1 sha=$2 dest=$3 tmp
	if [ -f "$dest" ] && [ "$(sha256sum "$dest" | cut -d' ' -f1)" = "$sha" ]; then
		return 0
	fi
	tmp="$(mktemp "$dest.XXXXXX")"
	trap 'rm -f "$tmp"' RETURN
	curl --fail --location --silent --show-error --max-time 600 -o "$tmp" "$url"
	local got
	got="$(sha256sum "$tmp" | cut -d' ' -f1)"
	if [ "$got" != "$sha" ]; then
		echo "sound-model: SHA-256 mismatch for $url: expected $sha, got $got" >&2
		return 1
	fi
	mv "$tmp" "$dest"
}

MODEL_FILE=$(basename "$MODEL_URL")
LABELS_FILE=$(basename "$LABELS_URL")
fetch "$MODEL_URL" "$MODEL_SHA" "$CACHE/$MODEL_FILE"
fetch "$LABELS_URL" "$LABELS_SHA" "$CACHE/$LABELS_FILE"

rm -f "$ASSETS"/*.onnx "$ASSETS"/labels.csv "$ASSETS"/model-kind.txt "$ASSETS"/head.json "$ASSETS"/NOTICE.txt
cp "$CACHE/$MODEL_FILE" "$ASSETS/model.onnx"
cp "$CACHE/$LABELS_FILE" "$ASSETS/labels.csv"
# The Apache-2.0 notice travels with the model into the APK (tools/sound-notice/NOTICE.txt credits YAMNet).
cp "$ROOT/tools/sound-notice/NOTICE.txt" "$ASSETS/NOTICE.txt"
# NativeSoundEngine picks the preprocessing from this: "ced" or "yamnet".
case "$MODEL" in
ced-*) echo ced >"$ASSETS/model-kind.txt" ;;
*) echo yamnet >"$ASSETS/model-kind.txt" ;;
esac
echo "sound-model: $ID ready in $ASSETS (model.onnx, labels.csv, model-kind.txt, NOTICE.txt)"
