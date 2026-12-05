//! Training of the linear head: one-vs-rest logistic regression over the clip scores, class
//! weighted, Adam, fixed iterations and zero initial weights (so reruns are identical). The output
//! has the standardisation folded in, in the JSON format of `guardedsleep_sound::head`.

use crate::manifest::GROUPS;

const ITERATIONS: usize = 300;
const LEARNING_RATE: f64 = 0.02;
pub const LAMBDAS: [f64; 3] = [1e-4, 1e-3, 1e-2];

pub struct Trained {
    pub weights: Vec<Vec<f32>>,
    pub bias: Vec<f32>,
    pub lambda: f64,
}

fn sigmoid(z: f64) -> f64 {
    1.0 / (1.0 + (-z).exp())
}

struct Scaler {
    mean: Vec<f64>,
    std: Vec<f64>,
}

fn scaler(x: &[&[f32]]) -> Scaler {
    let d = x.first().map_or(0, |r| r.len());
    let n = x.len().max(1) as f64;
    let mean: Vec<f64> = (0..d)
        .map(|j| x.iter().map(|r| f64::from(r[j])).sum::<f64>() / n)
        .collect();
    let std = (0..d)
        .map(|j| {
            (x.iter()
                .map(|r| (f64::from(r[j]) - mean[j]).powi(2))
                .sum::<f64>()
                / n)
                .sqrt()
                .max(1e-3)
        })
        .collect();
    Scaler { mean, std }
}

/// Trains one output; returns `(w, b)` on standardised inputs.
fn fit(z: &[Vec<f64>], y: &[bool], lambda: f64) -> (Vec<f64>, f64) {
    let (n, d) = (z.len(), z.first().map_or(0, Vec::len));
    let pos = y.iter().filter(|v| **v).count().max(1) as f64;
    let neg = (n as f64 - pos).max(1.0);
    let (wp, wn) = (n as f64 / (2.0 * pos), n as f64 / (2.0 * neg));
    let (mut w, mut b) = (vec![0.0; d], 0.0);
    let (mut mw, mut vw, mut mb, mut vb) = (vec![0.0; d], vec![0.0; d], 0.0, 0.0);
    for t in 1..=ITERATIONS {
        let (mut gw, mut gb) = (vec![0.0; d], 0.0);
        for (zi, yi) in z.iter().zip(y) {
            let p = sigmoid(b + w.iter().zip(zi).map(|(a, c)| a * c).sum::<f64>());
            let e = (p - f64::from(u8::from(*yi))) * if *yi { wp } else { wn } / n as f64;
            for (g, c) in gw.iter_mut().zip(zi) {
                *g += e * c;
            }
            gb += e;
        }
        let (b1, b2) = (0.9f64, 0.999f64);
        let (c1, c2) = (1.0 - b1.powi(t as i32), 1.0 - b2.powi(t as i32));
        for j in 0..d {
            let g = gw[j] + lambda * w[j];
            mw[j] = b1 * mw[j] + (1.0 - b1) * g;
            vw[j] = b2 * vw[j] + (1.0 - b2) * g * g;
            w[j] -= LEARNING_RATE * (mw[j] / c1) / ((vw[j] / c2).sqrt() + 1e-8);
        }
        mb = b1 * mb + (1.0 - b1) * gb;
        vb = b2 * vb + (1.0 - b2) * gb * gb;
        b -= LEARNING_RATE * (mb / c1) / ((vb / c2).sqrt() + 1e-8);
    }
    (w, b)
}

/// The five group scores of a head on one input row.
pub(crate) fn apply(w: &[Vec<f32>], b: &[f32], x: &[f32]) -> Vec<f64> {
    w.iter()
        .zip(b)
        .map(|(row, bias)| {
            sigmoid(
                f64::from(*bias)
                    + row
                        .iter()
                        .zip(x)
                        .map(|(a, c)| f64::from(*a) * f64::from(*c))
                        .sum::<f64>(),
            )
        })
        .collect()
}

/// Class-weighted log loss of a head on rows, averaged over outputs.
fn loss(w: &[Vec<f32>], b: &[f32], x: &[&[f32]], g: &[usize]) -> f64 {
    let mut total = 0.0;
    for k in 0..GROUPS.len() {
        let pos = g.iter().filter(|v| **v == k).count().max(1) as f64;
        let neg = (g.len() as f64 - pos).max(1.0);
        let mut l = 0.0;
        for (xi, gi) in x.iter().zip(g) {
            let p = apply(&w[k..=k], &b[k..=k], xi)[0].clamp(1e-9, 1.0 - 1e-9);
            l += if *gi == k {
                -p.ln() / pos
            } else {
                -(1.0 - p).ln() / neg
            };
        }
        total += l / 2.0;
    }
    total / GROUPS.len() as f64
}

/// Trains on `train`, picks the L2 strength on `val` by weighted log loss.
pub fn train(train_x: &[&[f32]], train_g: &[usize], val_x: &[&[f32]], val_g: &[usize]) -> Trained {
    let sc = scaler(train_x);
    let z: Vec<Vec<f64>> = train_x
        .iter()
        .map(|r| {
            r.iter()
                .enumerate()
                .map(|(j, v)| (f64::from(*v) - sc.mean[j]) / sc.std[j])
                .collect()
        })
        .collect();
    let mut best: Option<(f64, Trained)> = None;
    for lambda in LAMBDAS {
        let (mut weights, mut bias) = (Vec::new(), Vec::new());
        for k in 0..GROUPS.len() {
            let y: Vec<bool> = train_g.iter().map(|g| *g == k).collect();
            let (w, b) = fit(&z, &y, lambda);
            // Fold the standardisation in: w.(x - mean)/std + b = (w/std).x + (b - sum w*mean/std).
            let folded: Vec<f32> = w.iter().zip(&sc.std).map(|(a, s)| (a / s) as f32).collect();
            let shift: f64 = w
                .iter()
                .zip(sc.mean.iter().zip(&sc.std))
                .map(|(a, (m, s))| a * m / s)
                .sum();
            weights.push(folded);
            bias.push((b - shift) as f32);
        }
        let l = loss(&weights, &bias, val_x, val_g);
        if best.as_ref().is_none_or(|(bl, _)| l < *bl) {
            best = Some((
                l,
                Trained {
                    weights,
                    bias,
                    lambda,
                },
            ));
        }
    }
    best.map(|b| b.1).unwrap_or(Trained {
        weights: Vec::new(),
        bias: Vec::new(),
        lambda: 0.0,
    })
}

pub fn to_json(t: &Trained) -> String {
    let rows: Vec<String> = t
        .weights
        .iter()
        .map(|r| {
            format!(
                "[{}]",
                r.iter()
                    .map(|v| format!("{v:.6}"))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        })
        .collect();
    let groups: Vec<String> = GROUPS.iter().map(|g| format!("\"{g}\"")).collect();
    let bias: Vec<String> = t.bias.iter().map(|v| format!("{v:.6}")).collect();
    format!(
        "{{\"groups\":[{}],\"weights\":[{}],\"bias\":[{}]}}\n",
        groups.join(","),
        rows.join(","),
        bias.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learns_a_separable_toy_problem_and_is_deterministic() {
        // Group 0 has a high first input, group 1 a high second one, the others stay low.
        let mut x = Vec::new();
        let mut g = Vec::new();
        for i in 0..60 {
            let v = (i % 7) as f32 / 70.0;
            x.push(vec![0.8 + v, 0.1, 0.0]);
            g.push(0);
            x.push(vec![0.1, 0.8 + v, 0.0]);
            g.push(1);
            x.push(vec![0.0, 0.0, 0.2 + v]);
            g.push(4);
        }
        let xs: Vec<&[f32]> = x.iter().map(Vec::as_slice).collect();
        let a = train(&xs, &g, &xs, &g);
        let b = train(&xs, &g, &xs, &g);
        assert_eq!(to_json(&a), to_json(&b));
        let p = apply(&a.weights, &a.bias, &[0.9, 0.1, 0.0]);
        assert!(p[0] > 0.9 && p[1] < 0.2, "{p:?}");
    }
}
