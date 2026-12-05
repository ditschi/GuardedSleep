#!/usr/bin/env bash
# Fetches the evaluation data of spike-sound-classification into the sound-lab cache and builds
# manifest.tsv plus CREDITS.md. Nothing is committed. Idempotent: existing files are kept.
#   tools/sound-lab/prep.sh
# Sources (design section 4):
#   FSD50K (HF mirror Fhrozen/FSD50k): only CC0 and CC-BY clips of the listed classes, capped per class
#     and split (see manifest.rs); each clip is fetched as an HTTP range, the lab uses the first 4 s.
#   ESC-50 (GitHub, CC-BY-NC, test only), Donate-a-Cry (GitHub, ODbL, test only),
#   LibriSpeech dev-clean (openslr 12, CC-BY, speakers split A/B/C by a stable rule).
# GS_SOUND_CACHE overrides the root (default ~/.cache/guardedsleep/sound-lab).
# Needs: curl, unzip, jq, ffmpeg, tar and host cargo (rustup); GS_PREP_JOBS sets the fetch parallelism.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
CACHE="${GS_SOUND_CACHE:-$HOME/.cache/guardedsleep/sound-lab}"
DATA="$CACHE/data"
JOBS="${GS_PREP_JOBS:-8}"
FSD=https://huggingface.co/datasets/Fhrozen/FSD50k/resolve/main

for tool in curl unzip jq ffmpeg tar cargo; do
	command -v "$tool" >/dev/null || {
		echo "prep: $tool is missing (host tools and rustup are required)" >&2
		exit 1
	}
done
mkdir -p "$DATA/meta" "$DATA/fsd/dev" "$DATA/fsd/eval" "$DATA/tmp"
LAB=(cargo run --quiet --release -p sound-lab --manifest-path "$ROOT/Cargo.toml" --)

get() { # get <url> <dest>: keeps a non-empty file, else downloads
	[ -s "$2" ] && return 0
	curl --fail --location --silent --show-error --retry 3 --max-time 900 -o "$2.part" "$1"
	mv -f "$2.part" "$2"
}

# 1. FSD50K metadata, then the pick list from the manifest code.
get "$FSD/labels/dev.csv" "$DATA/meta/dev.csv"
get "$FSD/labels/eval.csv" "$DATA/meta/eval.csv"
get "$FSD/metadata/dev_clips_info_FSD50K.json" "$DATA/meta/dev_clips_info_FSD50K.json"
get "$FSD/metadata/eval_clips_info_FSD50K.json" "$DATA/meta/eval_clips_info_FSD50K.json"
GS_SOUND_CACHE="$CACHE" "${LAB[@]}" manifest-list
RANGE="$(cat "$DATA/fsd-range-bytes")"

fetch_clip() { # fetch_clip <dev|eval>/<id>
	local out="$DATA/fsd/$1.wav"
	[ -s "$out" ] && return 0
	# A failed range request leaves no file; the manifest build drops clips that are missing.
	curl --fail --location --silent --retry 3 --max-time 120 -r "0-$((RANGE - 1))" \
		-o "$out.part" "$FSD/clips/$1.wav" || {
		rm -f "$out.part"
		return 0
	}
	mv "$out.part" "$out"
}
export -f fetch_clip
export DATA FSD RANGE
xargs -P "$JOBS" -I{} bash -c 'fetch_clip {}' <"$DATA/fsd-fetch.txt"

# 2. ESC-50: category -> group folder (the other categories are ignored).
if [ ! -d "$DATA/esc50" ]; then
	get https://github.com/karolpiczak/ESC-50/archive/refs/heads/master.zip "$DATA/tmp/esc50.zip"
	unzip -q -o "$DATA/tmp/esc50.zip" 'ESC-50-master/audio/*' 'ESC-50-master/meta/esc50.csv' -d "$DATA/tmp"
	mkdir -p "$DATA/esc50"/{baby_child,door_knock,other}
	tail -n +2 "$DATA/tmp/ESC-50-master/meta/esc50.csv" | while IFS=, read -r file _ _ cat _; do
		case "$cat" in
		crying_baby) g=baby_child ;;
		door_wood_knock | door_wood_creaks | footsteps) g=door_knock ;;
		dog | cat | coughing | sneezing | breathing | rain | wind | engine | keyboard_typing | water_drops) g=other ;;
		*) g= ;;
		esac
		[ -n "$g" ] && cp "$DATA/tmp/ESC-50-master/audio/$file" "$DATA/esc50/$g/$file"
	done
fi

# 3. Donate-a-Cry: every clip is an infant cry (all reasons), test only.
if [ ! -d "$DATA/donate-a-cry" ]; then
	get https://github.com/gveres/donateacry-corpus/archive/refs/heads/master.zip "$DATA/tmp/dac.zip"
	unzip -q -o "$DATA/tmp/dac.zip" -d "$DATA/tmp/dac"
	mkdir -p "$DATA/donate-a-cry"
	find "$DATA/tmp/dac" -name '*.wav' | sort | while read -r f; do
		cp "$f" "$DATA/donate-a-cry/$(basename "$f")"
	done
fi

# 4. LibriSpeech dev-clean: speaker rank mod 3 -> A (train), B (val), C (test); 8 utterances each.
if [ ! -d "$DATA/libri" ]; then
	get https://www.openslr.org/resources/12/dev-clean.tar.gz "$DATA/tmp/dev-clean.tar.gz"
	tar -xzf "$DATA/tmp/dev-clean.tar.gz" -C "$DATA/tmp"
	mkdir -p "$DATA/libri"/{A,B,C}
	n=0
	for spk in $(find "$DATA/tmp/LibriSpeech/dev-clean" -mindepth 1 -maxdepth 1 -printf "%f\n" | sort -n); do
		dir=$(printf 'ABC' | cut -c$((n % 3 + 1)))
		n=$((n + 1))
		find "$DATA/tmp/LibriSpeech/dev-clean/$spk" -name '*.flac' | sort | head -n 8 | while read -r f; do
			ffmpeg -nostdin -loglevel error -y -i "$f" -ac 1 -ar 16000 -sample_fmt s16 \
				"$DATA/libri/$dir/$(basename "${f%.flac}").wav"
		done
	done
fi

GS_SOUND_CACHE="$CACHE" "${LAB[@]}" manifest-build
rm -rf "$DATA/tmp"
echo "prep: done, manifest in $DATA/manifest.tsv"
