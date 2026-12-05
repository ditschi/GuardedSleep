//! A linear head over the clip scores of one model: one sigmoid output per group, trained by
//! `sound-lab train` and shipped as JSON `{"groups": [...], "weights": [[...]], "bias": [...]}`
//! (weights are `groups x inputs`).

#[derive(Debug, Clone, PartialEq)]
pub struct Head {
    groups: Vec<String>,
    weights: Vec<Vec<f32>>,
    bias: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadError(pub String);

fn err(m: &str) -> HeadError {
    HeadError(m.to_string())
}

fn floats(v: &serde_json::Value) -> Option<Vec<f32>> {
    v.as_array()?
        .iter()
        .map(|x| x.as_f64().map(|f| f as f32))
        .collect()
}

impl Head {
    pub fn from_json(json: &str) -> Result<Self, HeadError> {
        let v: serde_json::Value =
            serde_json::from_str(json).map_err(|e| HeadError(e.to_string()))?;
        let groups: Vec<String> = v["groups"]
            .as_array()
            .ok_or_else(|| err("groups missing"))?
            .iter()
            .map(|g| {
                g.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| err("group name"))
            })
            .collect::<Result<_, _>>()?;
        let weights: Vec<Vec<f32>> = v["weights"]
            .as_array()
            .ok_or_else(|| err("weights missing"))?
            .iter()
            .map(|r| floats(r).ok_or_else(|| err("weights row")))
            .collect::<Result<_, _>>()?;
        let bias = floats(&v["bias"]).ok_or_else(|| err("bias missing"))?;
        let inputs = weights.first().map_or(0, Vec::len);
        let one_per_group = weights.len() == groups.len() && bias.len() == groups.len();
        let rectangular = inputs > 0 && weights.iter().all(|r| r.len() == inputs);
        let well_formed = !groups.is_empty() && one_per_group && rectangular;
        if !well_formed {
            return Err(err("shape mismatch"));
        }
        Ok(Self {
            groups,
            weights,
            bias,
        })
    }

    pub fn inputs(&self) -> usize {
        self.weights.first().map_or(0, Vec::len)
    }

    /// Sigmoid scores per group for the clip scores `x`; `None` if `x` has the wrong length.
    pub fn apply(&self, x: &[f32]) -> Option<Vec<(String, f32)>> {
        if x.len() != self.inputs() {
            return None;
        }
        Some(
            self.groups
                .iter()
                .zip(self.weights.iter().zip(&self.bias))
                .map(|(g, (w, b))| {
                    let z: f32 = w.iter().zip(x).map(|(a, b)| a * b).sum::<f32>() + b;
                    (g.clone(), 1.0 / (1.0 + (-z).exp()))
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const JSON: &str = r#"{"groups":["a","b"],"weights":[[1.0,0.0],[0.0,-2.0]],"bias":[0.0,1.0]}"#;

    #[test]
    fn applies_a_sigmoid_per_group() {
        let h = Head::from_json(JSON).unwrap();
        let out = h.apply(&[0.0, 0.5]).unwrap();
        assert_eq!(out[0].0, "a");
        assert!((out[0].1 - 0.5).abs() < 1e-6);
        assert!((out[1].1 - 0.5).abs() < 1e-6);
    }

    #[test]
    fn wrong_input_length_is_none() {
        assert_eq!(Head::from_json(JSON).unwrap().apply(&[0.0]), None);
    }

    #[test]
    fn bad_json_is_an_error_not_a_panic() {
        for bad in ["", "{}", r#"{"groups":["a"],"weights":[[1.0]],"bias":[]}"#] {
            assert!(Head::from_json(bad).is_err(), "{bad}");
        }
    }
}
