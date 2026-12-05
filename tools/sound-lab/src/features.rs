//! Clip scores of a model for every manifest row, cached on disk (a rerun reads the cache).

use std::path::{Path, PathBuf};
use std::time::Instant;

use guardedsleep_sound::groups::parse_labels;
use guardedsleep_sound::model::{Model, ModelKind};

use crate::audio;
use crate::manifest::Row;

pub struct ModelSpec {
    pub id: &'static str,
    pub kind: ModelKind,
    pub file: &'static str,
    pub labels: &'static str,
}

pub const MODELS: [ModelSpec; 3] = [
    ModelSpec {
        id: "ced-tiny",
        kind: ModelKind::Ced,
        file: "model.onnx",
        labels: "class_labels_indices.csv",
    },
    ModelSpec {
        id: "ced-mini",
        kind: ModelKind::Ced,
        file: "model.onnx",
        labels: "class_labels_indices.csv",
    },
    ModelSpec {
        id: "yamnet",
        kind: ModelKind::Yamnet,
        file: "yamnet.onnx",
        labels: "yamnet_class_map.csv",
    },
];

pub struct Scored {
    pub labels: Vec<String>,
    /// One score vector per manifest row, in manifest order.
    pub x: Vec<Vec<f32>>,
    /// Median inference time per clip in ms (0 when read from the cache).
    pub median_ms: f64,
}

fn dir(root: &Path, id: &str) -> PathBuf {
    root.join("models").join(id)
}

pub fn load(root: &Path, spec: &ModelSpec) -> Result<(Model, Vec<String>), String> {
    let d = dir(root, spec.id);
    let bytes = std::fs::read(d.join(spec.file))
        .map_err(|e| format!("{}: {e} (run scripts/sound-model.sh {})", spec.id, spec.id))?;
    let labels =
        parse_labels(&std::fs::read_to_string(d.join(spec.labels)).map_err(|e| e.to_string())?);
    let model = Model::load(spec.kind, &bytes).map_err(|e| format!("{e:?}"))?;
    Ok((model, labels))
}

fn cache_paths(root: &Path, id: &str) -> (PathBuf, PathBuf) {
    let d = root.join("features");
    (d.join(format!("{id}.bin")), d.join(format!("{id}.paths")))
}

pub fn scored(
    root: &Path,
    data: &Path,
    spec: &ModelSpec,
    rows: &[Row],
    threads: usize,
) -> Result<Scored, String> {
    let (_, labels) = load(root, spec)?;
    let (bin, paths) = cache_paths(root, spec.id);
    let key = rows
        .iter()
        .map(|r| r.path.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let cached = std::fs::read_to_string(&paths).ok().as_deref() == Some(key.as_str());
    let n = labels.len();
    if let (true, Ok(b)) = (cached, std::fs::read(&bin))
        && b.len() == rows.len() * n * 4
    {
        {
            let flat: Vec<f32> = b
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| f32::from_le_bytes(*c))
                .collect();
            let median_ms = std::fs::read_to_string(bin.with_extension("ms"))
                .ok()
                .and_then(|t| t.trim().parse().ok())
                .unwrap_or(f64::NAN);
            return Ok(Scored {
                labels,
                x: flat.chunks(n).map(<[f32]>::to_vec).collect(),
                median_ms,
            });
        }
    }
    let mut out: Vec<Option<(Vec<f32>, f64)>> = vec![None; rows.len()];
    let results: Vec<Vec<(usize, Vec<f32>, f64)>> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                s.spawn(move || -> Result<Vec<(usize, Vec<f32>, f64)>, String> {
                    let (model, _) = load(root, spec)?;
                    let mut v = Vec::new();
                    for (i, r) in rows.iter().enumerate().filter(|(i, _)| i % threads == t) {
                        let w = audio::window(&data.join(&r.path))?;
                        let t0 = Instant::now();
                        let sc = model.scores(&w).map_err(|e| format!("{}: {e:?}", r.path))?;
                        v.push((i, sc, t0.elapsed().as_secs_f64() * 1e3));
                    }
                    Ok(v)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().map_err(|_| "worker panicked".to_string())?)
            .collect::<Result<_, String>>()
    })?;
    for (i, sc, ms) in results.into_iter().flatten() {
        if sc.len() != n {
            return Err(format!("row {i}: {} scores for {n} labels", sc.len()));
        }
        out[i] = Some((sc, ms));
    }
    let mut ms: Vec<f64> = out.iter().flatten().map(|o| o.1).collect();
    ms.sort_by(f64::total_cmp);
    let x: Vec<Vec<f32>> = out
        .into_iter()
        .map(|o| o.map(|p| p.0).unwrap_or_default())
        .collect();
    let flat: Vec<u8> = x.iter().flatten().flat_map(|f| f.to_le_bytes()).collect();
    std::fs::create_dir_all(bin.parent().ok_or("no parent")?).map_err(|e| e.to_string())?;
    std::fs::write(&bin, flat).map_err(|e| e.to_string())?;
    std::fs::write(&paths, key).map_err(|e| e.to_string())?;
    let median_ms = ms.get(ms.len() / 2).copied().unwrap_or(0.0);
    std::fs::write(bin.with_extension("ms"), median_ms.to_string()).map_err(|e| e.to_string())?;
    Ok(Scored {
        labels,
        x,
        median_ms,
    })
}
