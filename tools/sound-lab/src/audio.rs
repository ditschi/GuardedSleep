//! WAV reading and the fixed analysis window of the lab: the first 4 s at 16 kHz, zero-padded.

use std::path::Path;

use guardedsleep_sound::resample::resample;

pub const WINDOW: usize = 64_000;
const MODEL_HZ: u32 = 16_000;

/// 16-bit PCM WAV: `(sample rate, mono floats in [-1, 1])`. A data chunk cut short by a ranged
/// download is read as far as it goes.
pub fn read_wav(path: &Path) -> Result<(u32, Vec<f32>), String> {
    let b = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if b.len() < 12 || &b[..4] != b"RIFF" {
        return Err(format!("{}: not a RIFF file", path.display()));
    }
    let (mut rate, mut channels, mut bits) = (0u32, 1usize, 16u16);
    let mut i = 12;
    while i + 8 <= b.len() {
        let size = u32::from_le_bytes([b[i + 4], b[i + 5], b[i + 6], b[i + 7]]) as usize;
        let body = i + 8;
        match &b[i..i + 4] {
            b"fmt " if body + 16 <= b.len() => {
                channels = usize::from(u16::from_le_bytes([b[body + 2], b[body + 3]])).max(1);
                rate = u32::from_le_bytes([b[body + 4], b[body + 5], b[body + 6], b[body + 7]]);
                bits = u16::from_le_bytes([b[body + 14], b[body + 15]]);
            }
            b"data" => {
                if bits != 16 || rate == 0 {
                    return Err(format!("{}: only 16-bit PCM", path.display()));
                }
                let end = (body + size).min(b.len());
                let frames = b[body..end].as_chunks::<2>().0;
                let mono = frames
                    .chunks(channels)
                    .map(|f| {
                        f.iter()
                            .map(|c| f32::from(i16::from_le_bytes(*c)) / 32768.0)
                            .sum::<f32>()
                            / f.len() as f32
                    })
                    .collect();
                return Ok((rate, mono));
            }
            _ => {}
        }
        i = body + size + (size & 1);
    }
    Err(format!("{}: no data chunk", path.display()))
}

/// The first 4 s of a clip at 16 kHz, zero-padded to exactly [`WINDOW`] samples.
pub fn window(path: &Path) -> Result<Vec<f32>, String> {
    let (rate, x) = read_wav(path)?;
    let keep = (rate as usize * 4).min(x.len());
    let mut y = resample(&x[..keep], rate, MODEL_HZ);
    y.resize(WINDOW, 0.0);
    Ok(y)
}

/// A whole clip at 16 kHz, no window and no padding.
pub fn clip_16k(path: &Path) -> Result<Vec<f32>, String> {
    let (rate, x) = read_wav(path)?;
    Ok(resample(&x, rate, MODEL_HZ))
}
