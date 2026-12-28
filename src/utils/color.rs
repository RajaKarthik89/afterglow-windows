#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    pub const WHITE: Self = Self::rgb(1.0, 1.0, 1.0);
    pub const BLACK: Self = Self::rgb(0.0, 0.0, 0.0);
    pub const CLEAR: Self = Self::rgba(0.0, 0.0, 0.0, 0.0);
    pub const GREEN: Self = Self::rgb(0.20, 0.78, 0.35);
    pub const ORANGE: Self = Self::rgb(1.0, 0.58, 0.0);
    pub const RED: Self = Self::rgb(0.95, 0.26, 0.21);
    pub const BLUE: Self = Self::rgb(0.16, 0.52, 0.96);
    pub const GRAY: Self = Self::rgb(0.55, 0.55, 0.58);

    pub fn gray(white: f32) -> Self {
        Self::rgb(white, white, white)
    }

    pub fn with_opacity(self, alpha: f64) -> Self {
        Self {
            a: (alpha as f32).clamp(0.0, 1.0),
            ..self
        }
    }

    pub fn multiply_opacity(self, factor: f64) -> Self {
        Self {
            a: (self.a * factor as f32).clamp(0.0, 1.0),
            ..self
        }
    }

    pub fn blend(self, other: Self, fraction: f32) -> Self {
        let t = fraction.clamp(0.0, 1.0);
        Self {
            r: self.r + (other.r - self.r) * t,
            g: self.g + (other.g - self.g) * t,
            b: self.b + (other.b - self.b) * t,
            a: self.a + (other.a - self.a) * t,
        }
    }

    pub fn from_hsv(hue_turns: f64, saturation: f64, brightness: f64, alpha: f64) -> Self {
        let h = ((hue_turns % 1.0) + 1.0) % 1.0 * 6.0;
        let s = saturation.clamp(0.0, 1.0);
        let v = brightness.clamp(0.0, 1.0);
        let c = v * s;
        let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
        let m = v - c;
        let (r1, g1, b1) = if h < 1.0 {
            (c, x, 0.0)
        } else if h < 2.0 {
            (x, c, 0.0)
        } else if h < 3.0 {
            (0.0, c, x)
        } else if h < 4.0 {
            (0.0, x, c)
        } else if h < 5.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };
        Self::rgba((r1 + m) as f32, (g1 + m) as f32, (b1 + m) as f32, alpha as f32)
    }

    pub fn to_hsv(self) -> (f64, f64, f64) {
        let r = self.r as f64;
        let g = self.g as f64;
        let b = self.b as f64;
        let max_c = r.max(g).max(b);
        let min_c = r.min(g).min(b);
        let delta = max_c - min_c;
        let hue = if delta < 1e-6 {
            0.0
        } else if (max_c - r).abs() < 1e-6 {
            (((g - b) / delta) % 6.0) / 6.0
        } else if (max_c - g).abs() < 1e-6 {
            (((b - r) / delta) + 2.0) / 6.0
        } else {
            (((r - g) / delta) + 4.0) / 6.0
        };
        let hue = ((hue % 1.0) + 1.0) % 1.0;
        let sat = if max_c < 1e-6 { 0.0 } else { delta / max_c };
        (hue, sat, max_c)
    }

    pub fn from_hex(hex: &str) -> Self {
        let trimmed = hex.trim().trim_start_matches('#');
        let value = u32::from_str_radix(trimmed, 16).unwrap_or(0xF5F2E6);
        let r = ((value >> 16) & 0xFF) as f32 / 255.0;
        let g = ((value >> 8) & 0xFF) as f32 / 255.0;
        let b = (value & 0xFF) as f32 / 255.0;
        Self::rgb(r, g, b)
    }

    pub fn to_hex(self) -> String {
        let r = (self.r.clamp(0.0, 1.0) * 255.0) as u8;
        let g = (self.g.clamp(0.0, 1.0) * 255.0) as u8;
        let b = (self.b.clamp(0.0, 1.0) * 255.0) as u8;
        format!("{r:02X}{g:02X}{b:02X}")
    }

    pub fn to_u8_rgba(self) -> [u8; 4] {
        [
            (self.r.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.g.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.b.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.a.clamp(0.0, 1.0) * 255.0).round() as u8,
        ]
    }

    pub fn readable_on(self) -> Self {
        let lum = 0.299 * self.r + 0.587 * self.g + 0.114 * self.b;
        if lum > 0.62 {
            Self::rgb(0.06, 0.07, 0.08)
        } else {
            Self::WHITE
        }
    }
}
