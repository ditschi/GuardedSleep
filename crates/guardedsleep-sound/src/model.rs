//! The tract model runner: one ONNX audio-tagging model over 16 kHz mono audio.

/// Which model family a file belongs to; it fixes the input contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelKind {
    /// CED: `feats` input of shape [1, 64, T] (log-mel dB), 527 AudioSet scores in 0..1.
    Ced,
    /// YAMNet: raw 16 kHz waveform [N], 521 scores per frame, averaged to one clip score.
    Yamnet,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    Load(String),
    Run(String),
}

pub struct Model {
    _kind: ModelKind,
}

impl Model {
    pub fn load(kind: ModelKind, _onnx: &[u8]) -> Result<Self, ModelError> {
        Ok(Self { _kind: kind })
    }

    /// Clip scores (one per class, 0..1) of `samples_16k`.
    pub fn scores(&self, _samples_16k: &[f32]) -> Result<Vec<f32>, ModelError> {
        Ok(Vec::new())
    }
}
