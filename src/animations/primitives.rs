use std::f64::consts::PI;

use crate::animations::choreography::RenderLine;
use crate::lyrics::models::LyricWord;
use crate::lyrics::multilingual::needs_cluster_safe_animation;
use crate::utils::color::Color;
use crate::utils::math::clamp01;

pub struct MotionEasing;

impl MotionEasing {
    pub fn clamp01(x: f64) -> f64 { clamp01(x) }
    pub fn ease_out_quad(t: f64) -> f64 {
        let x = clamp01(t);
        1.0 - (1.0 - x) * (1.0 - x)
    }
    pub fn ease_out_cubic(t: f64) -> f64 {
        let x = clamp01(t);
        let i = 1.0 - x;
        1.0 - i * i * i
    }
    pub fn ease_out_quart(t: f64) -> f64 {
        let x = clamp01(t);
        let i = 1.0 - x;
        1.0 - i * i * i * i
    }
    pub fn ease_out_quint(t: f64) -> f64 {
        let x = clamp01(t);
        let i = 1.0 - x;
        1.0 - i * i * i * i * i
    }
    pub fn ease_out_expo(t: f64) -> f64 {
        let x = clamp01(t);
        if x >= 0.999 { 1.0 } else { 1.0 - 2.0_f64.powf(-10.0 * x) }
    }
    pub fn ease_out_circ(t: f64) -> f64 {
        let x = clamp01(t) - 1.0;
        (1.0 - x * x).max(0.0).sqrt()
    }
    pub fn ease_in_quad(t: f64) -> f64 {
        let x = clamp01(t);
        x * x
    }
    pub fn ease_in_cubic(t: f64) -> f64 {
        let x = clamp01(t);
        x * x * x
    }
    pub fn ease_in_quart(t: f64) -> f64 {
        let x = clamp01(t);
        x * x * x * x
    }
    pub fn ease_in_expo(t: f64) -> f64 {
        let x = clamp01(t);
        if x <= 0.001 { 0.0 } else { 2.0_f64.powf(10.0 * x - 10.0) }
    }
    pub fn ease_in_out_cubic(t: f64) -> f64 {
        let x = clamp01(t);
        if x < 0.5 { 4.0 * x * x * x } else { 1.0 - (-2.0 * x + 2.0).powi(3) / 2.0 }
    }
    pub fn ease_in_out_quart(t: f64) -> f64 {
        let x = clamp01(t);
        if x < 0.5 { 8.0 * x * x * x * x } else { 1.0 - (-2.0 * x + 2.0).powi(4) / 2.0 }
    }
    pub fn ease_out_back(t: f64, overshoot: f64) -> f64 {
        let x = clamp01(t);
        let c3 = overshoot + 1.0;
        let m = x - 1.0;
        1.0 + c3 * m * m * m + overshoot * m * m
    }
    pub fn ease_in_back(t: f64, anticipation: f64) -> f64 {
        let x = clamp01(t);
        let c3 = anticipation + 1.0;
        c3 * x * x * x - anticipation * x * x
    }
    pub fn anticipate_and_launch(t: f64, dip_fraction: f64, dip_amount: f64) -> f64 {
        let x = clamp01(t);
        if x <= dip_fraction {
            let u = x / dip_fraction.max(0.01);
            -(u * PI).sin() * dip_amount
        } else {
            let u = (x - dip_fraction) / (1.0 - dip_fraction).max(0.01);
            Self::ease_out_expo(u)
        }
    }
    pub fn spring_settle(age: f64, stiffness: f64, damping: f64) -> f64 {
        if age <= 0.0 {
            0.0
        } else {
            1.0 - (-age / damping.max(0.04)).exp() * (age * stiffness).cos()
        }
    }
    pub fn damped_impact(age: f64, decay: f64, freq: f64) -> f64 {
        if age <= 0.0 {
            0.0
        } else {
            (-age / decay.max(0.04)).exp() * (age * freq).sin()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MotionMaterialID {
    Auto,
    LiquidGlass,
    Chrome,
    Holographic,
    Metallic,
    Matte,
    Neon,
    FrostedGlass,
    Iridescent,
    Emissive,
}

impl MotionMaterialID {
    pub const ALL: [Self; 10] = [
        Self::Auto, Self::LiquidGlass, Self::Chrome, Self::Holographic, Self::Metallic,
        Self::Matte, Self::Neon, Self::FrostedGlass, Self::Iridescent, Self::Emissive,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::LiquidGlass => "Liquid Glass",
            Self::Chrome => "Chrome",
            Self::Holographic => "Holographic",
            Self::Metallic => "Metallic",
            Self::Matte => "Matte",
            Self::Neon => "Neon",
            Self::FrostedGlass => "Frosted Glass",
            Self::Iridescent => "Iridescent",
            Self::Emissive => "Emissive",
        }
    }

    pub fn swatch_colors(self) -> Vec<Color> {
        match self {
            Self::Auto => vec![Color::rgb(0.94, 0.92, 0.87), Color::rgb(0.78, 0.62, 0.38)],
            Self::LiquidGlass => vec![Color::rgb(0.82, 0.94, 1.0), Color::rgb(0.38, 0.68, 0.88)],
            Self::Chrome => vec![Color::WHITE, Color::gray(0.42), Color::gray(0.92)],
            Self::Holographic => vec![Color::rgb(0.68, 0.92, 1.0), Color::rgb(0.96, 0.64, 0.88), Color::rgb(0.72, 0.98, 0.78)],
            Self::Metallic => vec![Color::rgb(0.92, 0.84, 0.68), Color::rgb(0.56, 0.48, 0.36)],
            Self::Matte => vec![Color::rgb(0.92, 0.90, 0.86), Color::rgb(0.72, 0.70, 0.66)],
            Self::Neon => vec![Color::rgb(0.45, 0.95, 0.92), Color::rgb(0.25, 0.65, 0.98)],
            Self::FrostedGlass => vec![Color::rgba(1.0, 1.0, 1.0, 0.92), Color::gray(0.72)],
            Self::Iridescent => vec![Color::rgb(0.85, 0.72, 1.0), Color::rgb(0.58, 0.92, 0.88), Color::rgb(1.0, 0.80, 0.68)],
            Self::Emissive => vec![Color::WHITE, Color::rgb(1.0, 0.68, 0.28)],
        }
    }

    pub fn resolved_color(self, primary: Color, accent: Color, secondary: Color, clock: f64, is_active: bool) -> Color {
        match self {
            Self::Auto => if is_active { primary } else { secondary },
            Self::Matte => primary.multiply_opacity(0.92),
            Self::LiquidGlass => Color::WHITE.blend(accent, 0.35),
            Self::Chrome => Color::WHITE.blend(accent, (0.25 + 0.20 * (clock * 0.65).sin()) as f32),
            Self::Holographic => Color::from_hsv((0.54 + clock * 0.06) % 1.0, 0.52, 0.98, 1.0),
            Self::Metallic => accent.blend(Color::WHITE, 0.38),
            Self::Neon => if is_active { accent.blend(Color::WHITE, 0.30) } else { accent },
            Self::FrostedGlass => Color::WHITE.blend(secondary, 0.22),
            Self::Iridescent => Color::from_hsv((0.72 + clock * 0.04) % 1.0, 0.42, 0.96, 1.0).blend(accent, 0.35),
            Self::Emissive => Color::WHITE.blend(accent, 0.42),
        }
    }

    pub fn shadow_spec(self, accent: Color) -> (Color, f64, f64) {
        match self {
            Self::Auto | Self::Matte => (Color::BLACK.with_opacity(0.45), 10.0, 4.0),
            Self::LiquidGlass => (accent.with_opacity(0.28), 16.0, 6.0),
            Self::Chrome => (Color::BLACK.with_opacity(0.72), 18.0, 8.0),
            Self::Holographic => (accent.with_opacity(0.32), 18.0, 4.0),
            Self::Metallic => (Color::BLACK.with_opacity(0.62), 14.0, 7.0),
            Self::Neon => (accent.with_opacity(0.62), 20.0, 0.0),
            Self::FrostedGlass => (Color::BLACK.with_opacity(0.36), 14.0, 5.0),
            Self::Iridescent => (accent.with_opacity(0.30), 16.0, 4.0),
            Self::Emissive => (accent.with_opacity(0.55), 24.0, 0.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MotionCameraMode {
    Auto,
    Locked,
    Drift,
    DollyIn,
    Orbit,
    Tracking,
    Handheld,
}

impl MotionCameraMode {
    pub const ALL: [Self; 7] = [
        Self::Auto, Self::Locked, Self::Drift, Self::DollyIn, Self::Orbit, Self::Tracking, Self::Handheld,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Locked => "Locked",
            Self::Drift => "Slow Drift",
            Self::DollyIn => "Dolly In",
            Self::Orbit => "3D Orbit",
            Self::Tracking => "Tracking",
            Self::Handheld => "Handheld",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionCameraRig {
    pub mode: MotionCameraMode,
    pub clock: f64,
    pub line_progress: f64,
    pub enter_progress: f64,
    pub exit_progress: f64,
    pub depth: f64,
    pub energy: f64,
    pub seed: i64,
}

impl MotionCameraRig {
    pub fn pan_x(&self) -> f64 {
        let d = self.depth;
        let s = self.seed as f64;
        match self.mode {
            MotionCameraMode::Locked => 0.0,
            MotionCameraMode::Auto | MotionCameraMode::Drift => (self.clock * 0.24 + s).sin() * 12.0 * d,
            MotionCameraMode::DollyIn => (self.clock * 0.16).sin() * 6.0 * d,
            MotionCameraMode::Orbit => (self.clock * 0.34 + s).sin() * 18.0 * d,
            MotionCameraMode::Tracking => (self.line_progress - 0.5) * -32.0 * d,
            MotionCameraMode::Handheld => ((self.clock * 2.1).sin() * 4.5 + (self.clock * 3.7).cos() * 2.5) * (0.6 + self.energy * 0.7) * d,
        }
    }

    pub fn pan_y(&self) -> f64 {
        let d = self.depth;
        let s = self.seed as f64;
        match self.mode {
            MotionCameraMode::Locked => 0.0,
            MotionCameraMode::Auto | MotionCameraMode::Drift => (self.clock * 0.19 + s).cos() * 8.0 * d,
            MotionCameraMode::DollyIn => (0.5 - self.line_progress) * 10.0 * d,
            MotionCameraMode::Orbit => (self.clock * 0.27 + s).cos() * 10.0 * d,
            MotionCameraMode::Tracking => (self.line_progress * PI).sin() * -8.0 * d,
            MotionCameraMode::Handheld => ((self.clock * 2.4).cos() * 3.5 + (self.clock * 4.3).sin() * 1.8) * (0.6 + self.energy * 0.7) * d,
        }
    }

    pub fn zoom(&self) -> f64 {
        let d = self.depth;
        match self.mode {
            MotionCameraMode::Locked => 1.0,
            MotionCameraMode::Auto | MotionCameraMode::Drift => 1.0 + 0.025 * (self.clock * 0.18).sin() * d,
            MotionCameraMode::DollyIn => 0.95 + self.line_progress * 0.11 * d + self.exit_progress * 0.08 * d,
            MotionCameraMode::Orbit => 0.97 + 0.05 * (self.clock * 0.22).cos() * d,
            MotionCameraMode::Tracking => 0.99 + 0.04 * self.energy * d,
            MotionCameraMode::Handheld => 1.0 + self.energy * 0.03 * d,
        }
    }

    pub fn yaw(&self) -> f64 {
        let s = self.seed as f64;
        match self.mode {
            MotionCameraMode::Locked => 0.0,
            MotionCameraMode::Auto | MotionCameraMode::Drift => (self.clock * 0.22 + s).sin() * 3.8 * self.depth,
            MotionCameraMode::DollyIn => (self.clock * 0.14).sin() * 2.2 * self.depth,
            MotionCameraMode::Orbit => (self.clock * 0.36 + s).sin() * 12.0 * self.depth,
            MotionCameraMode::Tracking => (self.line_progress - 0.5) * 6.5 * self.depth,
            MotionCameraMode::Handheld => (self.clock * 1.7).sin() * 2.8 * self.depth,
        }
    }

    pub fn pitch(&self) -> f64 {
        let s = self.seed as f64;
        match self.mode {
            MotionCameraMode::Locked => 0.0,
            MotionCameraMode::Auto | MotionCameraMode::Drift => (self.clock * 0.18 + s).cos() * 2.2 * self.depth,
            MotionCameraMode::DollyIn => (1.0 - self.enter_progress) * 4.0 * self.depth,
            MotionCameraMode::Orbit => (self.clock * 0.28 + s).cos() * 7.5 * self.depth,
            MotionCameraMode::Tracking => (self.clock * 0.3).sin() * 1.8 * self.depth,
            MotionCameraMode::Handheld => (self.clock * 2.2).cos() * 2.2 * self.depth,
        }
    }

    pub fn roll(&self) -> f64 {
        match self.mode {
            MotionCameraMode::Handheld => (self.clock * 1.4).sin() * 1.1 * self.depth,
            MotionCameraMode::Orbit => (self.clock * 0.21).sin() * 1.6 * self.depth,
            _ => 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MotionPhaseTimeline {
    pub position: f64,
    pub line_start: f64,
    pub line_end: f64,
    pub enter_duration: f64,
    pub exit_duration: f64,
    pub is_plain: bool,
}

impl MotionPhaseTimeline {
    pub fn line_span(&self) -> f64 {
        (self.line_end - self.line_start).max(0.35)
    }

    pub fn raw_progress(&self) -> f64 {
        if self.is_plain { 0.5 } else { clamp01((self.position - self.line_start) / self.line_span()) }
    }

    pub fn enter_linear(&self) -> f64 {
        if self.is_plain {
            return 1.0;
        }
        let safe = self.enter_duration.min(self.line_span() * 0.55).max(0.12);
        clamp01((self.position - self.line_start) / safe)
    }

    pub fn enter_eased(&self) -> f64 { MotionEasing::ease_out_expo(self.enter_linear()) }
    pub fn enter_back(&self) -> f64 { MotionEasing::ease_out_back(self.enter_linear(), 1.45) }

    pub fn exit_linear(&self) -> f64 {
        if self.is_plain {
            return 0.0;
        }
        let safe = self.exit_duration.min(self.line_span() * 0.35).max(0.12);
        let rem = self.line_end - self.position;
        clamp01(1.0 - rem / safe)
    }

    pub fn exit_eased(&self) -> f64 { MotionEasing::ease_in_cubic(self.exit_linear()) }
    pub fn exit_expo(&self) -> f64 { MotionEasing::ease_in_expo(self.exit_linear()) }

    pub fn presence_opacity(&self) -> f64 {
        if self.is_plain {
            return 1.0;
        }
        let fade_in = MotionEasing::ease_out_quad(self.enter_linear() / 0.45);
        let fade_out = 1.0 - MotionEasing::ease_in_cubic(self.exit_linear());
        clamp01(fade_in * fade_out)
    }

    pub fn stagger_enter(&self, index: usize, count: usize, max_total: f64, per_item: f64) -> f64 {
        if self.is_plain {
            return 1.0;
        }
        let step = if count <= 1 {
            0.0
        } else {
            (max_total / (count - 1).max(1) as f64).min(0.075)
        };
        let delay = index as f64 * step;
        clamp01((self.position - (self.line_start + delay)) / per_item.max(0.14))
    }

    pub fn stagger_exit(&self, index: usize, count: usize, max_total: f64) -> f64 {
        if self.is_plain || self.exit_linear() <= 0.0 {
            return 0.0;
        }
        let step = if count <= 1 {
            0.0
        } else {
            (max_total / (count - 1).max(1) as f64).min(0.04)
        };
        let delay = index as f64 * step;
        let rem = self.line_end - self.position;
        clamp01(1.0 - (rem - delay) / self.exit_duration.max(0.12))
    }

    pub fn word_age(&self, word: &LyricWord) -> f64 {
        if self.is_plain { 0.8 } else { (self.position - word.start).max(0.0) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParticleBehavior {
    Attraction,
    Repulsion,
    Gravity,
    Turbulence,
    Orbital,
    Trails,
    CollisionBounce,
    Dissolve,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionFontRole {
    Display,
    Editorial,
    Mono,
    Rounded,
}

pub fn measured_rows(words: &[LyricWord], max_width: f64, font_size: f64, width_factor: f64) -> Vec<Vec<usize>> {
    if words.is_empty() {
        return Vec::new();
    }
    let is_complex = words.iter().any(|w| needs_cluster_safe_animation(&w.text));
    let factor = if is_complex { width_factor.max(0.90) } else { width_factor };
    let approx_chars = (max_width / (font_size * factor).max(8.0)) as usize;
    let approx_chars = approx_chars.max(6);
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut cur: Vec<usize> = Vec::new();
    let mut used = 0usize;
    for (idx, w) in words.iter().enumerate() {
        let len = w.text.chars().count();
        let add = len + if cur.is_empty() { 0 } else { 1 };
        if !cur.is_empty() && used + add > approx_chars {
            rows.push(cur);
            cur = vec![idx];
            used = len;
        } else {
            cur.push(idx);
            used += add;
        }
    }
    if !cur.is_empty() {
        rows.push(cur);
    }
    rows
}

pub fn fit_font_size(base: f64, words: &[LyricWord], max_w: f64, max_h: f64, width_factor: f64, line_factor: f64) -> f64 {
    if words.is_empty() {
        return base.max(16.0);
    }
    let is_complex = words.iter().any(|w| needs_cluster_safe_animation(&w.text));
    let lf = if is_complex { line_factor.max(1.56) } else { line_factor };
    let mut sz = base;
    while sz > 16.0 {
        let rows = measured_rows(words, max_w, sz, width_factor);
        if rows.len() as f64 * sz * lf <= max_h {
            return sz;
        }
        sz *= 0.90;
    }
    sz.max(16.0)
}

pub fn line_words_text(line: &RenderLine) -> String {
    line.words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ")
}
