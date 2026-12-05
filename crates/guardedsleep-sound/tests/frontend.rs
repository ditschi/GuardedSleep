//! The Rust log-mel front end against reference features of `kaldi-native-fbank`
//! (`tools/sound-lab/ref/make_ref.py`).

mod common;

use guardedsleep_sound::frontend::{MEL_BINS, log_mel};

#[test]
fn log_mel_matches_the_kaldi_reference() {
    let reference: serde_json::Value =
        serde_json::from_slice(&std::fs::read(common::data("fbank_speech.json")).unwrap()).unwrap();
    let want: Vec<Vec<f64>> = serde_json::from_value(reference["feats"].clone()).unwrap();
    let samples = common::read_wav(&common::data("speech.wav"));

    let got = log_mel(&samples[..8_000]);

    assert_eq!(MEL_BINS, 64);
    assert_eq!(got.len(), want.len(), "frame count");
    let mut max_err = 0.0f64;
    for (g, w) in got.iter().zip(&want) {
        assert_eq!(g.len(), w.len(), "bins per frame");
        for (a, b) in g.iter().zip(w) {
            max_err = max_err.max((f64::from(*a) - b).abs());
        }
    }
    assert!(max_err <= 1e-3, "max abs error {max_err} dB");
}
