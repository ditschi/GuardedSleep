//! The tract model runner: one ONNX audio-tagging model over 16 kHz mono audio.

use std::collections::HashMap;
use std::sync::Mutex;

use tract_onnx::prelude::*;

use crate::frontend::{self, MEL_BINS};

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

type Plan = TypedRunnableModel;

pub struct Model {
    kind: ModelKind,
    proto: InferenceModel,
    /// Optimised plans by input length; the app feeds fixed-length windows, so this stays tiny.
    plans: Mutex<HashMap<usize, std::sync::Arc<Plan>>>,
}

fn load_err(e: impl std::fmt::Display) -> ModelError {
    ModelError::Load(e.to_string())
}

fn run_err(e: impl std::fmt::Display) -> ModelError {
    ModelError::Run(e.to_string())
}

impl Model {
    pub fn load(kind: ModelKind, onnx: &[u8]) -> Result<Self, ModelError> {
        let proto = tract_onnx::onnx()
            .model_for_read(&mut &onnx[..])
            .map_err(load_err)?;
        Ok(Self {
            kind,
            proto,
            plans: Mutex::new(HashMap::new()),
        })
    }

    fn plan(&self, len: usize) -> Result<std::sync::Arc<Plan>, ModelError> {
        let mut plans = self.plans.lock().map_err(run_err)?;
        if let Some(p) = plans.get(&len) {
            return Ok(p.clone());
        }
        let shape: TVec<usize> = match self.kind {
            ModelKind::Ced => tvec![1, MEL_BINS, len],
            ModelKind::Yamnet => tvec![len],
        };
        let plan = self
            .proto
            .clone()
            .with_input_fact(0, f32::fact(shape).into())
            .map_err(load_err)?
            .into_optimized()
            .map_err(load_err)?
            .into_runnable()
            .map_err(load_err)?;
        plans.insert(len, plan.clone());
        Ok(plan)
    }

    /// Clip scores (one per class, 0..1) of `samples_16k`: for YAMNet the mean of
    /// [`Self::frame_scores`].
    pub fn scores(&self, samples_16k: &[f32]) -> Result<Vec<f32>, ModelError> {
        let frames = self.frame_scores(samples_16k)?;
        let n = frames.len() as f32;
        let classes = frames.first().map_or(0, Vec::len);
        Ok((0..classes)
            .map(|c| frames.iter().map(|f| f[c]).sum::<f32>() / n)
            .collect())
    }

    /// One score vector per model frame. YAMNet gives one per 0.96 s frame at a 0.48 s hop; CED
    /// scores the whole clip at once, so it gives a single frame.
    pub fn frame_scores(&self, samples_16k: &[f32]) -> Result<Vec<Vec<f32>>, ModelError> {
        let (len, input) = self.input(samples_16k)?;
        if len == 0 {
            return Err(ModelError::Run("empty audio".into()));
        }
        let out = self.plan(len)?.run(tvec!(input.into())).map_err(run_err)?;
        let view = out[0].to_plain_array_view::<f32>().map_err(run_err)?;
        let flat: Vec<f32> = view.iter().copied().collect();
        let classes = match self.kind {
            ModelKind::Ced => flat.len(),
            ModelKind::Yamnet => *view.shape().last().unwrap_or(&0),
        };
        if classes == 0 || flat.is_empty() {
            return Err(ModelError::Run("model returned no scores".into()));
        }
        Ok(flat.chunks(classes).map(<[f32]>::to_vec).collect())
    }

    /// The plan's input length and the input tensor for `samples_16k`.
    fn input(&self, samples_16k: &[f32]) -> Result<(usize, Tensor), ModelError> {
        Ok(match self.kind {
            ModelKind::Ced => {
                let feats = frontend::log_mel(samples_16k);
                let t = feats.len();
                let mut data = vec![0.0f32; MEL_BINS * t];
                for (f, row) in feats.iter().enumerate() {
                    for (b, v) in row.iter().enumerate() {
                        data[b * t + f] = *v;
                    }
                }
                let tensor = tract_ndarray::Array3::from_shape_vec((1, MEL_BINS, t), data)
                    .map_err(run_err)?
                    .into_tensor();
                (t, tensor)
            }
            ModelKind::Yamnet => (
                samples_16k.len(),
                tract_ndarray::Array1::from_vec(samples_16k.to_vec()).into_tensor(),
            ),
        })
    }
}
