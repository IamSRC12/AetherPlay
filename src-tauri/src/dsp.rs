use crate::config::{AudioEqSettings, EqBandConfig};
use std::f64::consts::PI;

/// Direct Form I / Transposed Direct Form II RBJ Biquad coefficients normalized by a0.
#[derive(Debug, Clone, Copy)]
pub struct BiquadCoeffs {
    pub b0: f32,
    pub b1: f32,
    pub b2: f32,
    pub a1: f32,
    pub a2: f32,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, Default)]
pub struct BiquadState {
    pub z1: f32,
    pub z2: f32,
}

impl BiquadCoeffs {
    pub fn from_band(band: &EqBandConfig, sample_rate: f64) -> Self {
        let f0 = (band.freq_hz as f64).clamp(20.0, sample_rate * 0.45);
        let q = (band.q as f64).clamp(0.2, 8.0);
        let gain_db = (band.gain_db as f64).clamp(-12.0, 12.0);
        let a = 10f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * f0 / sample_rate;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / (2.0 * q);

        let (b0, b1, b2, a0, a1, a2) = match band.filter_type.as_str() {
            "lowshelf" => {
                let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
                (
                    a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha),
                    2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0),
                    a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha),
                    (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha,
                    -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0),
                    (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha,
                )
            }
            "highshelf" => {
                let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
                (
                    a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha),
                    -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0),
                    a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha),
                    (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha,
                    2.0 * ((a - 1.0) - (a + 1.0) * cos_w0),
                    (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha,
                )
            }
            _ => {
                // Peaking EQ
                (
                    1.0 + alpha * a,
                    -2.0 * cos_w0,
                    1.0 - alpha * a,
                    1.0 + alpha / a,
                    -2.0 * cos_w0,
                    1.0 - alpha / a,
                )
            }
        };

        Self {
            b0: (b0 / a0) as f32,
            b1: (b1 / a0) as f32,
            b2: (b2 / a0) as f32,
            a1: (a1 / a0) as f32,
            a2: (a2 / a0) as f32,
        }
    }

    #[allow(dead_code)]
    #[inline]
    pub fn process(&self, state: &mut BiquadState, x: f32) -> f32 {
        let y = self.b0 * x + state.z1;
        state.z1 = self.b1 * x - self.a1 * y + state.z2;
        state.z2 = self.b2 * x - self.a2 * y;
        y
    }

    pub fn magnitude_db(&self, freq_hz: f64, sample_rate: f64) -> f64 {
        let w = 2.0 * PI * freq_hz / sample_rate;
        let cos_w = w.cos();
        let sin_w = w.sin();
        let cos_2w = (2.0 * w).cos();
        let sin_2w = (2.0 * w).sin();

        let num_re = self.b0 as f64 + (self.b1 as f64) * cos_w + (self.b2 as f64) * cos_2w;
        let num_im = -(self.b1 as f64) * sin_w - (self.b2 as f64) * sin_2w;
        let den_re = 1.0 + (self.a1 as f64) * cos_w + (self.a2 as f64) * cos_2w;
        let den_im = -(self.a1 as f64) * sin_w - (self.a2 as f64) * sin_2w;

        let num_mag2 = num_re * num_re + num_im * num_im;
        let den_mag2 = (den_re * den_re + den_im * den_im).max(1e-18);
        10.0 * (num_mag2 / den_mag2).max(1e-18).log10()
    }
}

/// Soft-knee tanh limiter preventing digital wrap/clipping when boosting up to 200%.
#[allow(dead_code)]
#[inline]
pub fn soft_knee_limit(sample: f32) -> f32 {
    const KNEE: f32 = 0.85;
    let abs = sample.abs();
    if abs <= KNEE {
        sample
    } else {
        let excess = (abs - KNEE) / (1.0 - KNEE);
        let shaped = KNEE + (1.0 - KNEE) * excess.tanh();
        sample.signum() * shaped.min(0.995)
    }
}

#[allow(dead_code)]
pub struct Float32DspChain {
    coeffs: Vec<BiquadCoeffs>,
    states: Vec<Vec<BiquadState>>, // [channel][band]
    linear_gain: f32,
    soft_limiter: bool,
    night_compressor: bool,
    env: f32,
}

impl Float32DspChain {
    #[allow(dead_code)]
    pub fn new(
        settings: &AudioEqSettings,
        volume_pct: f32,
        channels: usize,
        sample_rate: f64,
    ) -> Self {
        let coeffs = if settings.eq_enabled {
            settings
                .eq_bands
                .iter()
                .map(|b| BiquadCoeffs::from_band(b, sample_rate))
                .collect()
        } else {
            Vec::new()
        };
        let band_count = coeffs.len();
        Self {
            coeffs,
            states: vec![vec![BiquadState::default(); band_count]; channels.max(1)],
            linear_gain: (volume_pct / 100.0).clamp(0.0, 2.0),
            soft_limiter: settings.soft_limiter,
            night_compressor: settings.night_mode_compressor,
            env: 0.0,
        }
    }

    /// Processes planar/interleaved float32 audio frame-by-frame in-place.
    #[allow(dead_code)]
    pub fn process_interleaved(&mut self, samples: &mut [f32], channels: usize) {
        let ch_count = channels.max(1).min(self.states.len());
        for (idx, sample) in samples.iter_mut().enumerate() {
            let ch = idx % ch_count;
            let mut s = *sample;
            for (b_idx, coeff) in self.coeffs.iter().enumerate() {
                s = coeff.process(&mut self.states[ch][b_idx], s);
            }
            if self.night_compressor {
                let abs_s = s.abs();
                let coeff = if abs_s > self.env { 0.01 } else { 0.0005 };
                self.env += coeff * (abs_s - self.env);
                if self.env > 0.25 {
                    let ratio_gain = (0.25 + (self.env - 0.25) * 0.3) / self.env.max(1e-6);
                    s *= ratio_gain * 1.35;
                } else {
                    s *= 1.35;
                }
            }
            s *= self.linear_gain;
            if self.soft_limiter {
                s = soft_knee_limit(s);
            }
            *sample = s;
        }
    }
}

/// Computes the combined 5-band RBJ frequency response in dB across log-spaced points.
pub fn compute_eq_curve(bands: &[EqBandConfig], points: usize) -> Vec<(f64, f64)> {
    let sample_rate = 48_000.0;
    let coeffs: Vec<BiquadCoeffs> = bands
        .iter()
        .map(|b| BiquadCoeffs::from_band(b, sample_rate))
        .collect();
    let count = points.max(16);
    let min_log = 20.0f64.ln();
    let max_log = 20_000.0f64.ln();
    (0..count)
        .map(|i| {
            let t = i as f64 / (count - 1) as f64;
            let freq = (min_log + t * (max_log - min_log)).exp();
            let db: f64 = coeffs
                .iter()
                .map(|c| c.magnitude_db(freq, sample_rate))
                .sum();
            (freq, db.clamp(-18.0, 18.0))
        })
        .collect()
}

/// Builds the live FFmpeg `lavfi` audio filter string for `libmpv` `af` property.
pub fn build_mpv_audio_filter(settings: &AudioEqSettings) -> String {
    let mut filters: Vec<String> = Vec::new();

    if settings.eq_enabled {
        for band in &settings.eq_bands {
            if band.gain_db.abs() < 0.05 {
                continue;
            }
            match band.filter_type.as_str() {
                "lowshelf" => filters.push(format!(
                    "lavfi=[lowshelf=f={:.1}:t=q:w={:.3}:g={:.2}]",
                    band.freq_hz, band.q, band.gain_db
                )),
                "highshelf" => filters.push(format!(
                    "lavfi=[highshelf=f={:.1}:t=q:w={:.3}:g={:.2}]",
                    band.freq_hz, band.q, band.gain_db
                )),
                _ => filters.push(format!(
                    "lavfi=[equalizer=f={:.1}:t=q:w={:.3}:g={:.2}]",
                    band.freq_hz, band.q, band.gain_db
                )),
            }
        }
    }

    if settings.night_mode_compressor {
        filters.push(
            "lavfi=[acompressor=threshold=-20dB:ratio=4:attack=15:release=200:makeup=4dB]".into(),
        );
    }

    if settings.soft_limiter {
        filters
            .push("lavfi=[alimiter=level_in=1:level_out=1:limit=0.95:attack=5:release=50]".into());
    }

    filters.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;

    #[test]
    fn limiter_prevents_clipping_at_200_percent_boost() {
        let mut cfg = AppConfig::default().audio_eq;
        cfg.eq_enabled = true;
        cfg.eq_bands[0].gain_db = 6.0;
        let mut chain = Float32DspChain::new(&cfg, 200.0, 2, 48_000.0);
        let mut buf = vec![0.95_f32; 256];
        chain.process_interleaved(&mut buf, 2);
        assert!(buf.iter().all(|&s| s.abs() < 1.0));
    }

    #[test]
    fn flat_eq_curve_is_zero_db() {
        let bands = AppConfig::default().audio_eq.eq_bands;
        let curve = compute_eq_curve(&bands, 32);
        assert_eq!(curve.len(), 32);
        assert!(curve.iter().all(|&(_, db)| db.abs() < 1e-4));
    }
}
