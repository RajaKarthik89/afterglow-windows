use std::f64::consts::PI;

#[derive(Clone, Debug, PartialEq)]
pub struct AudioAnalysisFrame {
    pub rms: f64,
    pub peak: f64,
    pub bass: f64,
    pub mid: f64,
    pub high: f64,
    pub spectral_flux: f64,
    pub transient: f64,
    pub beat_intensity: f64,
    pub vocal_presence: f64,
    pub is_silent: bool,
    pub spectrum: [f64; 16],
    pub is_live_signal: bool,
    pub updated_at: f64,
}

impl Default for AudioAnalysisFrame {
    fn default() -> Self {
        Self::silent()
    }
}

impl AudioAnalysisFrame {
    pub fn silent() -> Self {
        Self {
            rms: 0.0,
            peak: 0.0,
            bass: 0.0,
            mid: 0.0,
            high: 0.0,
            spectral_flux: 0.0,
            transient: 0.0,
            beat_intensity: 0.0,
            vocal_presence: 0.0,
            is_silent: true,
            spectrum: [0.0; 16],
            is_live_signal: false,
            updated_at: 0.0,
        }
    }
}

pub struct AudioSpectrumAnalyzer {
    fft_size: usize,
    window: Vec<f64>,
    re: Vec<f64>,
    im: Vec<f64>,
    magnitudes: Vec<f64>,
    prev_magnitudes: Vec<f64>,
    smooth_rms: f64,
    smooth_bass: f64,
    smooth_mid: f64,
    smooth_high: f64,
    smooth_beat: f64,
    smooth_bands: [f64; 16],
    avg_flux: f64,
}

impl AudioSpectrumAnalyzer {
    pub fn new(fft_size: usize) -> Self {
        let power = fft_size.max(256).next_power_of_two();
        let window = (0..power)
            .map(|i| 0.5 * (1.0 - (2.0 * PI * i as f64 / (power - 1) as f64).cos()))
            .collect();
        let half = power / 2;
        Self {
            fft_size: power,
            window,
            re: vec![0.0; power],
            im: vec![0.0; power],
            magnitudes: vec![0.0; half],
            prev_magnitudes: vec![0.0; half],
            smooth_rms: 0.0,
            smooth_bass: 0.0,
            smooth_mid: 0.0,
            smooth_high: 0.0,
            smooth_beat: 0.0,
            smooth_bands: [0.0; 16],
            avg_flux: 0.02,
        }
    }

    pub fn analyze(&mut self, samples: &[f32], sample_rate: f64, now: f64) -> AudioAnalysisFrame {
        let count = samples.len().min(self.fft_size);
        if count == 0 {
            return AudioAnalysisFrame::silent();
        }
        let mut sum_sq = 0.0_f64;
        let mut peak_val = 0.0_f64;
        for i in 0..self.fft_size {
            if i < count {
                let s = samples[i] as f64;
                sum_sq += s * s;
                let a = s.abs();
                if a > peak_val {
                    peak_val = a;
                }
                self.re[i] = s * self.window[i];
            } else {
                self.re[i] = 0.0;
            }
            self.im[i] = 0.0;
        }
        let rms_val = (sum_sq / count as f64).sqrt();

        fft_in_place(&mut self.re, &mut self.im);

        let half = self.fft_size / 2;
        let norm_scale = 2.0 / self.fft_size as f64;
        for i in 0..half {
            self.magnitudes[i] = self.re[i].hypot(self.im[i]) * norm_scale;
        }

        let bin_hz = sample_rate / self.fft_size as f64;
        let bass_end = (half - 1).min((250.0 / bin_hz) as usize).max(2);
        let mid_end = (half - 1).min((4000.0 / bin_hz) as usize).max(bass_end + 1);
        let high_end = (half - 1).min((16000.0 / bin_hz) as usize).max(mid_end + 1);
        let vocal_start = (half - 2).min((300.0 / bin_hz) as usize).max(1);
        let vocal_end = (half - 1).min((3400.0 / bin_hz) as usize).max(vocal_start + 1);

        let band_energy = |mags: &[f64], start: usize, end: usize| -> f64 {
            if end < start {
                return 0.0;
            }
            let sum: f64 = mags[start..=end].iter().sum();
            let avg = sum / (end - start + 1) as f64;
            (avg * 3.2).clamp(0.0, 1.0)
        };

        let raw_bass = band_energy(&self.magnitudes, 1, bass_end);
        let raw_mid = band_energy(&self.magnitudes, bass_end + 1, mid_end);
        let raw_high = band_energy(&self.magnitudes, mid_end + 1, high_end);
        let vocal = band_energy(&self.magnitudes, vocal_start, vocal_end);

        let mut flux_sum = 0.0;
        for i in 1..high_end {
            let diff = self.magnitudes[i] - self.prev_magnitudes[i];
            if diff > 0.0 {
                flux_sum += diff;
            }
            self.prev_magnitudes[i] = self.magnitudes[i];
        }
        let flux = (flux_sum / high_end.max(1) as f64 * 8.0).clamp(0.0, 1.0);
        self.avg_flux = self.avg_flux * 0.92 + flux * 0.08;
        let transient = ((flux - self.avg_flux * 1.35) * 3.0).clamp(0.0, 1.0);

        let clamped_rms = (rms_val * 3.5).clamp(0.0, 1.0);
        let clamped_peak = peak_val.clamp(0.0, 1.0);
        let is_silent = clamped_rms < 0.012 && clamped_peak < 0.015;

        self.smooth_rms = self.smooth_rms * 0.72 + clamped_rms * 0.28;
        self.smooth_bass = self.smooth_bass * 0.65 + raw_bass * 0.35;
        self.smooth_mid = self.smooth_mid * 0.70 + raw_mid * 0.30;
        self.smooth_high = self.smooth_high * 0.68 + raw_high * 0.32;
        self.smooth_beat = transient.max(self.smooth_beat * 0.86);

        let log_min = 30.0_f64.log10();
        let log_max = 16_000.0_f64.min(sample_rate * 0.45).log10();
        let mut bands = [0.0; 16];
        for b in 0..16 {
            let f0 = 10.0_f64.powf(log_min + (log_max - log_min) * (b as f64 / 16.0));
            let f1 = 10.0_f64.powf(log_min + (log_max - log_min) * ((b + 1) as f64 / 16.0));
            let i0 = (half - 2).min((f0 / bin_hz) as usize).max(1);
            let i1 = (half - 1).min((f1 / bin_hz) as usize).max(i0);
            let val = band_energy(&self.magnitudes, i0, i1);
            self.smooth_bands[b] = self.smooth_bands[b] * 0.65 + val * 0.35;
            bands[b] = self.smooth_bands[b];
        }

        AudioAnalysisFrame {
            rms: if is_silent { 0.0 } else { self.smooth_rms },
            peak: if is_silent { 0.0 } else { clamped_peak },
            bass: if is_silent { 0.0 } else { self.smooth_bass },
            mid: if is_silent { 0.0 } else { self.smooth_mid },
            high: if is_silent { 0.0 } else { self.smooth_high },
            spectral_flux: if is_silent { 0.0 } else { flux },
            transient: if is_silent { 0.0 } else { transient },
            beat_intensity: if is_silent { 0.0 } else { self.smooth_beat },
            vocal_presence: if is_silent { 0.0 } else { vocal },
            is_silent,
            spectrum: if is_silent { [0.0; 16] } else { bands },
            is_live_signal: true,
            updated_at: now,
        }
    }
}

fn fft_in_place(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2usize;
    while len <= n {
        let angle = -2.0 * PI / len as f64;
        let wlen_re = angle.cos();
        let wlen_im = angle.sin();
        let half = len / 2;
        for start in (0..n).step_by(len) {
            let mut wr = 1.0;
            let mut wi = 0.0;
            for k in 0..half {
                let even = start + k;
                let odd = start + k + half;
                let tr = wr * re[odd] - wi * im[odd];
                let ti = wr * im[odd] + wi * re[odd];
                re[odd] = re[even] - tr;
                im[odd] = im[even] - ti;
                re[even] += tr;
                im[even] += ti;
                let next_wr = wr * wlen_re - wi * wlen_im;
                wi = wr * wlen_im + wi * wlen_re;
                wr = next_wr;
            }
        }
        len <<= 1;
    }
}
