use std::collections::HashMap;

use crate::utils::color::Color;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArtworkPalette {
    pub primary: Color,
    pub secondary: Color,
    pub surface: Color,
    pub deep: Color,
    pub is_vivid: bool,
}

impl Default for ArtworkPalette {
    fn default() -> Self {
        Self::default_studio()
    }
}

impl ArtworkPalette {
    pub fn default_studio() -> Self {
        Self {
            primary: Color::rgb(0.84, 0.62, 0.32),
            secondary: Color::rgb(0.46, 0.56, 0.72),
            surface: Color::rgb(0.075, 0.072, 0.082),
            deep: Color::rgb(0.042, 0.040, 0.048),
            is_vivid: false,
        }
    }

    pub fn extract_from_rgba(rgba: &[u8], width: usize, height: usize) -> Self {
        if width == 0 || height == 0 || rgba.len() < width * height * 4 {
            return Self::default_studio();
        }
        const BINS: usize = 12;
        let mut weights = [0.0_f64; BINS];
        let mut r_sum = [0.0_f64; BINS];
        let mut g_sum = [0.0_f64; BINS];
        let mut b_sum = [0.0_f64; BINS];
        let mut avg_r = 0.0_f64;
        let mut avg_g = 0.0_f64;
        let mut avg_b = 0.0_f64;
        let mut sampled = 0usize;

        let step_x = (width / 48).max(1);
        let step_y = (height / 48).max(1);

        let mut y = 0;
        while y < height {
            let mut x = 0;
            while x < width {
                let idx = (y * width + x) * 4;
                let a = rgba[idx + 3] as f64 / 255.0;
                if a >= 0.35 {
                    let r = rgba[idx] as f64 / 255.0;
                    let g = rgba[idx + 1] as f64 / 255.0;
                    let b = rgba[idx + 2] as f64 / 255.0;
                    avg_r += r;
                    avg_g += g;
                    avg_b += b;
                    sampled += 1;

                    let (h, s, v) = Color::rgb(r as f32, g as f32, b as f32).to_hsv();
                    if s > 0.22 && v > 0.16 && v < 0.96 {
                        let bin = ((h * BINS as f64) as usize).min(BINS - 1);
                        let w = s * s * (0.4 + 0.6 * v);
                        weights[bin] += w;
                        r_sum[bin] += r * w;
                        g_sum[bin] += g * w;
                        b_sum[bin] += b * w;
                    }
                }
                x += step_x;
            }
            y += step_y;
        }

        if sampled == 0 {
            return Self::default_studio();
        }
        avg_r /= sampled as f64;
        avg_g /= sampled as f64;
        avg_b /= sampled as f64;
        let mut order: Vec<usize> = (0..BINS).collect();
        order.sort_by(|&a, &b| weights[b].partial_cmp(&weights[a]).unwrap_or(std::cmp::Ordering::Equal));

        let best = order[0];
        if weights[best] <= 0.05 {
            let neutral = Color::rgb(avg_r as f32, avg_g as f32, avg_b as f32);
            let primary = neutral.blend(Color::rgb(0.76, 0.78, 0.84), 0.35);
            let secondary = neutral.blend(Color::rgb(0.42, 0.44, 0.50), 0.45);
            return Self {
                primary,
                secondary,
                surface: neutral.blend(Color::rgb(0.06, 0.065, 0.075), 0.84),
                deep: neutral.blend(Color::rgb(0.03, 0.032, 0.040), 0.92),
                is_vivid: false,
            };
        }

        let primary_raw = Color::rgb(
            (r_sum[best] / weights[best]) as f32,
            (g_sum[best] / weights[best]) as f32,
            (b_sum[best] / weights[best]) as f32,
        );
        let (ph, ps, pv) = primary_raw.to_hsv();
        let primary = Color::from_hsv(ph, ps.clamp(0.42, 0.88), pv.clamp(0.62, 0.94), 1.0);

        let sec_bin = order
            .iter()
            .copied()
            .skip(1)
            .find(|&b| {
                if weights[b] <= 0.05 {
                    return false;
                }
                let diff = ((b as isize - best as isize).abs()).min(BINS as isize - (b as isize - best as isize).abs());
                diff >= 2
            })
            .unwrap_or(best);

        let secondary = if sec_bin != best {
            let sr = r_sum[sec_bin] / weights[sec_bin];
            let sg = g_sum[sec_bin] / weights[sec_bin];
            let sb = b_sum[sec_bin] / weights[sec_bin];
            let (sh, ss, sv) = Color::rgb(sr as f32, sg as f32, sb as f32).to_hsv();
            Color::from_hsv(sh, ss.clamp(0.32, 0.78), sv.clamp(0.50, 0.86), 1.0)
        } else {
            Color::from_hsv((ph + 0.14) % 1.0, (ps * 0.72).clamp(0.28, 0.72), 0.76, 1.0)
        };

        let surface = Color::from_hsv(ph, (ps * 0.36).min(0.36), 0.11, 1.0);
        let deep = Color::from_hsv(ph, (ps * 0.42).min(0.42), 0.06, 1.0);

        Self {
            primary,
            secondary,
            surface,
            deep,
            is_vivid: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct RgbaImageBuffer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

impl RgbaImageBuffer {
    pub fn downscale(&self, max_side: usize) -> Self {
        let longest = self.width.max(self.height);
        if longest <= max_side || max_side == 0 || self.width == 0 || self.height == 0 {
            return self.clone();
        }
        let scale = max_side as f64 / longest as f64;
        let nw = ((self.width as f64 * scale).round() as usize).max(1);
        let nh = ((self.height as f64 * scale).round() as usize).max(1);
        let mut out = vec![0_u8; nw * nh * 4];
        for y in 0..nh {
            let sy = ((y as f64 + 0.5) * self.height as f64 / nh as f64) as usize;
            let sy = sy.min(self.height - 1);
            for x in 0..nw {
                let sx = ((x as f64 + 0.5) * self.width as f64 / nw as f64) as usize;
                let sx = sx.min(self.width - 1);
                let src_i = (sy * self.width + sx) * 4;
                let dst_i = (y * nw + x) * 4;
                out[dst_i..dst_i + 4].copy_from_slice(&self.pixels[src_i..src_i + 4]);
            }
        }
        Self {
            width: nw,
            height: nh,
            pixels: out,
        }
    }

    pub fn box_blur(&self, radius: usize) -> Self {
        if radius == 0 || self.width == 0 || self.height == 0 {
            return self.clone();
        }
        let r = radius.min(24);
        let w = self.width;
        let h = self.height;
        let mut tmp = vec![0_u8; w * h * 4];
        let mut out = vec![0_u8; w * h * 4];

        for y in 0..h {
            for x in 0..w {
                let x0 = x.saturating_sub(r);
                let x1 = (x + r).min(w - 1);
                let cnt = (x1 - x0 + 1) as u32;
                let (mut sr, mut sg, mut sb, mut sa) = (0_u32, 0_u32, 0_u32, 0_u32);
                for xi in x0..=x1 {
                    let i = (y * w + xi) * 4;
                    sr += self.pixels[i] as u32;
                    sg += self.pixels[i + 1] as u32;
                    sb += self.pixels[i + 2] as u32;
                    sa += self.pixels[i + 3] as u32;
                }
                let o = (y * w + x) * 4;
                tmp[o] = (sr / cnt) as u8;
                tmp[o + 1] = (sg / cnt) as u8;
                tmp[o + 2] = (sb / cnt) as u8;
                tmp[o + 3] = (sa / cnt) as u8;
            }
        }

        for y in 0..h {
            let y0 = y.saturating_sub(r);
            let y1 = (y + r).min(h - 1);
            let cnt = (y1 - y0 + 1) as u32;
            for x in 0..w {
                let (mut sr, mut sg, mut sb, mut sa) = (0_u32, 0_u32, 0_u32, 0_u32);
                for yi in y0..=y1 {
                    let i = (yi * w + x) * 4;
                    sr += tmp[i] as u32;
                    sg += tmp[i + 1] as u32;
                    sb += tmp[i + 2] as u32;
                    sa += tmp[i + 3] as u32;
                }
                let o = (y * w + x) * 4;
                out[o] = (sr / cnt) as u8;
                out[o + 1] = (sg / cnt) as u8;
                out[o + 2] = (sb / cnt) as u8;
                out[o + 3] = (sa / cnt) as u8;
            }
        }

        Self {
            width: w,
            height: h,
            pixels: out,
        }
    }
}

#[cfg(feature = "desktop")]
pub fn decode_image_bytes(bytes: &[u8]) -> Option<RgbaImageBuffer> {
    let img = image::load_from_memory(bytes).ok()?;
    let rgba = img.to_rgba8();
    Some(RgbaImageBuffer {
        width: rgba.width() as usize,
        height: rgba.height() as usize,
        pixels: rgba.into_raw(),
    })
}

pub struct ArtworkTextureCache {
    blurred: HashMap<(String, usize), RgbaImageBuffer>,
    max_entries: usize,
}

impl Default for ArtworkTextureCache {
    fn default() -> Self {
        Self::new(24)
    }
}

impl ArtworkTextureCache {
    pub fn new(max_entries: usize) -> Self {
        Self {
            blurred: HashMap::new(),
            max_entries: max_entries.max(4),
        }
    }

    pub fn get_or_blur(&mut self, key: &str, source: &RgbaImageBuffer, blur_px: f32) -> &RgbaImageBuffer {
        let bucket = (blur_px.round().max(0.0) as usize).min(40);
        let cache_key = (key.to_string(), bucket);
        if !self.blurred.contains_key(&cache_key) {
            if self.blurred.len() >= self.max_entries {
                if let Some(first_k) = self.blurred.keys().next().cloned() {
                    self.blurred.remove(&first_k);
                }
            }
            let buf = if bucket == 0 {
                source.downscale(1024)
            } else {
                let small = source.downscale(320);
                let radius = (bucket / 3).max(1);
                small.box_blur(radius).box_blur(radius)
            };
            self.blurred.insert(cache_key.clone(), buf);
        }
        self.blurred.get(&cache_key).expect("just inserted")
    }

    pub fn clear(&mut self) {
        self.blurred.clear();
    }
}
