# /// script
# requires-python = ">=3.13,<3.14"
# dependencies = ["kaldi-native-fbank", "numpy", "scipy", "onnxruntime"]
# ///
"""Regenerates the golden test data of crates/guardedsleep-sound (spike-sound-classification).

  uv run tools/sound-lab/ref/make_ref.py [--check]

Writes into crates/guardedsleep-sound/tests/data/:
  speech.wav, music.wav, door.wav  short 16 kHz mono 16-bit excerpts of three FSD50K eval clips
                                   (CC0, Freesound; Hugging Face mirror Fhrozen/FSD50k)
  fbank_speech.json                reference Kaldi fbank features of the first 0.5 s of speech.wav
The reference is the CED front end: Hann window, 512-sample frame, n_fft 512, shift 160,
snip_edges=false, no dither, no pre-emphasis, no DC removal, 64 Kaldi-mel bins 0-8000 Hz, power
spectrum, then 10*log10(max(x, 1e-10)). Samples are floats in [-1, 1] (the 32768 scale gives wrong
scores). --check prints the top-1 of CED-tiny and YAMNet (onnxruntime) for the three clips; it needs
the models fetched by scripts/sound-model.sh. The tool-only dependencies are not part of the repo.
"""

import csv
import json
import os
import sys
import urllib.request
from pathlib import Path

import kaldi_native_fbank as knf
import numpy as np
from scipy.io import wavfile
from scipy.signal import resample_poly

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / "crates/guardedsleep-sound/tests/data"
MIRROR = "https://huggingface.co/datasets/Fhrozen/FSD50k/resolve/main/clips/eval/{}.wav"
# name: (FSD50K eval clip id, excerpt samples, samples before the loudest sample or None = loudest window)
CLIPS = {"speech": (153108, 24000, None), "music": (37199, 24000, None), "door": (159729, 15360, 1600)}
MODELS = Path(os.environ.get("GS_SOUND_CACHE", Path.home() / ".cache/guardedsleep/sound-lab")) / "models"


def excerpt(x: np.ndarray, n: int, pre: int | None) -> np.ndarray:
    if len(x) <= n:
        return x
    if pre is not None:
        start = int(np.argmax(np.abs(x))) - pre
    else:  # loudest window of n samples
        energy = np.convolve(x * x, np.ones(n), mode="valid")
        start = int(np.argmax(energy))
    start = max(0, min(start, len(x) - n))
    return x[start : start + n]


def fbank_db(x: np.ndarray) -> np.ndarray:
    o = knf.FbankOptions()
    f = o.frame_opts
    f.samp_freq, f.frame_shift_ms, f.frame_length_ms = 16000, 10, 32
    f.dither, f.preemph_coeff, f.remove_dc_offset = 0, 0, False
    f.window_type, f.round_to_power_of_two, f.snip_edges = "hanning", True, False
    o.mel_opts.num_bins, o.mel_opts.low_freq, o.mel_opts.high_freq = 64, 0, 8000
    o.use_energy, o.use_log_fbank, o.use_power = False, False, True
    fb = knf.OnlineFbank(o)
    fb.accept_waveform(16000, x.tolist())
    fb.input_finished()
    m = np.array([fb.get_frame(i) for i in range(fb.num_frames_ready)])
    return 10 * np.log10(np.maximum(m, 1e-10))


def labels(path: Path) -> list[str]:
    return [r[2] for r in list(csv.reader(open(path)))[1:]]


def check(clips: dict[str, np.ndarray]) -> None:
    import onnxruntime as ort

    ced = ort.InferenceSession(str(MODELS / "ced-tiny/model.onnx"))
    yam = ort.InferenceSession(str(MODELS / "yamnet/yamnet.onnx"))
    ced_l = labels(MODELS / "ced-tiny/class_labels_indices.csv")
    yam_l = labels(MODELS / "yamnet/yamnet_class_map.csv")
    for name, x in clips.items():
        p = ced.run(None, {"feats": fbank_db(x).T[None].astype(np.float32)})[0][0]
        q = yam.run(None, {yam.get_inputs()[0].name: x})[0].mean(0)
        print(name, "ced-tiny:", ced_l[int(p.argmax())], round(float(p.max()), 2),
              "yamnet:", yam_l[int(q.argmax())], round(float(q.max()), 2))


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    clips = {}
    for name, (clip_id, n, pre) in CLIPS.items():
        tmp = OUT / f".{clip_id}.wav"
        urllib.request.urlretrieve(MIRROR.format(clip_id), tmp)
        sr, x = wavfile.read(tmp)
        tmp.unlink()
        x = x.astype(np.float32) / 32768
        x = x.mean(1) if x.ndim > 1 else x
        x = excerpt(resample_poly(x, 16000, sr).astype(np.float32), n, pre)
        pcm = np.round(x * 32768).clip(-32768, 32767).astype(np.int16)
        wavfile.write(OUT / f"{name}.wav", 16000, pcm)
        clips[name] = pcm.astype(np.float32) / 32768  # what the Rust test reads back
    feats = fbank_db(clips["speech"][:8000])
    json.dump(
        {"source": "speech.wav, first 8000 samples", "bins": 64, "frames": len(feats),
         "feats": [[round(float(v), 4) for v in row] for row in feats]},
        open(OUT / "fbank_speech.json", "w"),
        separators=(",", ":"),
    )
    if "--check" in sys.argv:
        check(clips)


main()
