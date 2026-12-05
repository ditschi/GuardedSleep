//! Top-1 sanity of the model runner on three labelled FSD50K CC0 clips (speech, music, door). The
//! models come from the sound-lab cache (`scripts/sound-model.sh <id>`); without them a test prints
//! `SKIPPED: needs sound-lab data` and passes.

mod common;

use guardedsleep_sound::model::{Model, ModelKind};

/// The clip, and the class names that count as its label (FSD50K label, or its AudioSet children).
const CLIPS: [(&str, &[&str]); 3] = [
    (
        "speech.wav",
        &[
            "Speech",
            "Male speech, man speaking",
            "Female speech, woman speaking",
        ],
    ),
    ("music.wav", &["Music"]),
    ("door.wav", &["Door", "Sliding door", "Slam", "Knock"]),
];

fn top1_on_the_labelled_clips(dir: &str, file: &str, labels_csv: &str, kind: ModelKind) {
    let (Some(model_path), Some(labels_path)) = (
        common::cached(&format!("{dir}/{file}")),
        common::cached(&format!("{dir}/{labels_csv}")),
    ) else {
        return;
    };
    let names = common::labels(&labels_path);
    let model = Model::load(kind, &std::fs::read(model_path).unwrap()).expect("load model");
    for (clip, accepted) in CLIPS {
        let scores = model
            .scores(&common::read_wav(&common::data(clip)))
            .expect("run model");
        assert_eq!(scores.len(), names.len(), "{clip}: one score per class");
        let top = scores
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| names[i].as_str())
            .unwrap();
        assert!(accepted.contains(&top), "{clip}: top-1 is {top:?}");
    }
}

#[test]
fn ced_tiny_top1_is_the_labelled_class() {
    top1_on_the_labelled_clips(
        "ced-tiny",
        "model.onnx",
        "class_labels_indices.csv",
        ModelKind::Ced,
    );
}

#[test]
fn yamnet_top1_is_the_labelled_class() {
    top1_on_the_labelled_clips(
        "yamnet",
        "yamnet.onnx",
        "yamnet_class_map.csv",
        ModelKind::Yamnet,
    );
}
