use std::f64::consts::PI;

use crate::animations::choreography::RenderStageData;
use crate::animations::primitives::{
    fit_font_size, measured_rows, MotionEasing, MotionFontRole, MotionPhaseTimeline,
};
use crate::animations::rendering::{DrawList, ScenePrimitive, TextWeight};
use crate::lyrics::models::LyricWord;
use crate::lyrics::multilingual::{display_cased, needs_cluster_safe_animation};
use crate::utils::color::Color;
use crate::utils::math::{clamp01, seeded, stable_seed, Point, Rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LyricExperienceMode {
    Engines,
    KineticPro,
    NotificationFlow,
}

impl LyricExperienceMode {
    pub const ALL: [Self; 3] = [Self::Engines, Self::KineticPro, Self::NotificationFlow];

    pub fn label(self) -> &'static str {
        match self {
            Self::Engines => "Engines",
            Self::KineticPro => "Kinetic Pro",
            Self::NotificationFlow => "Notification Flow",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum KineticFontWeightChoice {
    Light,
    Regular,
    Medium,
    Semibold,
    Bold,
    Black,
}

impl KineticFontWeightChoice {
    pub const ALL: [Self; 6] = [
        Self::Light,
        Self::Regular,
        Self::Medium,
        Self::Semibold,
        Self::Bold,
        Self::Black,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Regular => "Regular",
            Self::Medium => "Medium",
            Self::Semibold => "Semibold",
            Self::Bold => "Bold",
            Self::Black => "Black",
        }
    }

    pub fn to_text_weight(self) -> TextWeight {
        match self {
            Self::Light => TextWeight::Light,
            Self::Regular => TextWeight::Regular,
            Self::Medium => TextWeight::Medium,
            Self::Semibold => TextWeight::Semibold,
            Self::Bold => TextWeight::Bold,
            Self::Black => TextWeight::Black,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum KineticTypographyPresetID {
    CinematicReveal,
    BlurEmergence,
    KineticFlow,
    WordExplosion,
    LiquidTypography,
    ElasticLetters,
    NeonPulse,
    TypewriterPro,
    FloatingWords,
    ParticleTypography,
    WaveTypography,
    GlitchReveal,
    MagneticWords,
    RotatingCharacters,
    DepthTypography,
    SmokeReveal,
    LightSweep,
    ChromaticMotion,
    FrequencyTypography,
    DynamicChorus,
}

impl KineticTypographyPresetID {
    pub const ALL: [Self; 20] = [
        Self::CinematicReveal,
        Self::BlurEmergence,
        Self::KineticFlow,
        Self::WordExplosion,
        Self::LiquidTypography,
        Self::ElasticLetters,
        Self::NeonPulse,
        Self::TypewriterPro,
        Self::FloatingWords,
        Self::ParticleTypography,
        Self::WaveTypography,
        Self::GlitchReveal,
        Self::MagneticWords,
        Self::RotatingCharacters,
        Self::DepthTypography,
        Self::SmokeReveal,
        Self::LightSweep,
        Self::ChromaticMotion,
        Self::FrequencyTypography,
        Self::DynamicChorus,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::CinematicReveal => "Cinematic Reveal",
            Self::BlurEmergence => "Blur Emergence",
            Self::KineticFlow => "Kinetic Flow",
            Self::WordExplosion => "Word Explosion",
            Self::LiquidTypography => "Liquid Typography",
            Self::ElasticLetters => "Elastic Letters",
            Self::NeonPulse => "Neon Pulse",
            Self::TypewriterPro => "Typewriter Pro",
            Self::FloatingWords => "Floating Words",
            Self::ParticleTypography => "Particle Typography",
            Self::WaveTypography => "Wave Typography",
            Self::GlitchReveal => "Glitch Reveal",
            Self::MagneticWords => "Magnetic Words",
            Self::RotatingCharacters => "Rotating Characters",
            Self::DepthTypography => "Depth Typography",
            Self::SmokeReveal => "Smoke Reveal",
            Self::LightSweep => "Light Sweep",
            Self::ChromaticMotion => "Chromatic Motion",
            Self::FrequencyTypography => "Frequency Typography",
            Self::DynamicChorus => "Dynamic Chorus",
        }
    }

    pub fn cycle(self, delta: isize) -> Self {
        let idx = Self::ALL.iter().position(|&x| x == self).unwrap_or(0) as isize;
        let len = Self::ALL.len() as isize;
        Self::ALL[((idx + delta).rem_euclid(len)) as usize]
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KineticTypographySettings {
    pub preset: KineticTypographyPresetID,
    pub speed: f64,
    pub intensity: f64,
    pub blur_strength: f64,
    pub glow_intensity: f64,
    pub particle_density: f64,
    pub font_weight: KineticFontWeightChoice,
    pub scale: f64,
    pub audio_reactive: bool,
    pub chorus_escalation: bool,
}

impl Default for KineticTypographySettings {
    fn default() -> Self {
        Self {
            preset: KineticTypographyPresetID::CinematicReveal,
            speed: 1.0,
            intensity: 1.0,
            blur_strength: 1.0,
            glow_intensity: 0.75,
            particle_density: 0.7,
            font_weight: KineticFontWeightChoice::Bold,
            scale: 1.0,
            audio_reactive: true,
            chorus_escalation: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WordRevealState {
    pub progress: f64,
    pub is_active: bool,
    pub is_past: bool,
    pub age: f64,
}

pub struct WordRevealEngine;

impl WordRevealEngine {
    pub fn evaluate(word: &LyricWord, position: f64, is_plain: bool) -> WordRevealState {
        if is_plain {
            return WordRevealState {
                progress: 1.0,
                is_active: false,
                is_past: true,
                age: 1.0,
            };
        }
        let end = word.end.unwrap_or(word.start + 0.45).max(word.start + 0.08);
        let span = (end - word.start).max(0.08);
        if position < word.start {
            WordRevealState {
                progress: 0.0,
                is_active: false,
                is_past: false,
                age: 0.0,
            }
        } else if position <= end {
            WordRevealState {
                progress: clamp01((position - word.start) / span),
                is_active: true,
                is_past: false,
                age: position - word.start,
            }
        } else {
            WordRevealState {
                progress: 1.0,
                is_active: false,
                is_past: true,
                age: position - word.start,
            }
        }
    }
}

pub struct CharacterAnimationEngine;

impl CharacterAnimationEngine {
    pub fn can_split(text: &str) -> bool {
        !needs_cluster_safe_animation(text)
    }

    pub fn char_offset(index: usize, count: usize, clock: f64, amp: f64) -> (f64, f64, f64) {
        let ph = clock * 2.6 + (index as f64 / count.max(1) as f64) * PI * 2.0;
        (0.0, ph.sin() * 14.0 * amp, ph.cos() * 10.0 * amp)
    }
}

pub struct BlurTransitionEngine;

impl BlurTransitionEngine {
    pub fn blur_for(enter: f64, exit: f64, strength: f64) -> f64 {
        ((1.0 - clamp01(enter)) * 18.0 + clamp01(exit) * 14.0) * strength.max(0.0)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AudioReactiveTypographySignals {
    pub rms: f32,
    pub bass: f32,
    pub mid: f32,
    pub high: f32,
    pub vocal: f32,
    pub beat_pulse: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ChorusVisualProfile {
    pub is_chorus: bool,
    pub scale_boost: f64,
    pub glow_boost: f64,
    pub particle_boost: f64,
}

impl ChorusVisualProfile {
    pub fn resolve(is_chorus: bool, enabled: bool) -> Self {
        if is_chorus && enabled {
            Self {
                is_chorus: true,
                scale_boost: 1.12,
                glow_boost: 1.42,
                particle_boost: 1.55,
            }
        } else {
            Self {
                is_chorus: false,
                scale_boost: 1.0,
                glow_boost: 1.0,
                particle_boost: 1.0,
            }
        }
    }
}

pub fn build_kinetic_typography_scene(
    stage: &RenderStageData,
    settings: &KineticTypographySettings,
    audio: AudioReactiveTypographySignals,
    is_chorus: bool,
    reduced_motion: bool,
    draw: &mut DrawList,
) {
    let w = stage.size.width.max(120.0);
    let h = stage.size.height.max(120.0);
    let min_dim = w.min(h);
    let center = Point::new(w * 0.5, h * 0.5);
    let Some(line) = stage.current_line() else {
        return;
    };

    let speed = settings.speed.clamp(0.4, 2.2);
    let clock = stage.clock * speed;
    let chorus = ChorusVisualProfile::resolve(is_chorus, settings.chorus_escalation);
    let react = if settings.audio_reactive && !reduced_motion {
        (audio.beat_pulse as f64 * 0.65 + audio.bass as f64 * 0.35).clamp(0.0, 1.2)
    } else {
        0.0
    };
    let amp = if reduced_motion {
        0.16
    } else {
        settings.intensity.clamp(0.2, 2.0)
    };
    let glow = settings.glow_intensity.clamp(0.0, 2.0) * chorus.glow_boost;
    let tl = MotionPhaseTimeline {
        position: stage.position,
        line_start: line.start,
        line_end: line.end,
        enter_duration: 0.48 / speed,
        exit_duration: 0.32 / speed,
        is_plain: stage.is_plain,
    };
    let font_size = fit_font_size(
        (stage.font_size * stage.text_scale * settings.scale * chorus.scale_boost)
            .clamp(24.0, min_dim * 0.14),
        &line.words,
        w * 0.82,
        h * 0.62,
        0.58,
        1.32,
    );
    let rows = measured_rows(&line.words, w * 0.82, font_size, 0.58);
    let lh = font_size * 1.32;
    let total_h = rows.len() as f64 * lh;
    let seed = stable_seed(&format!("{}:{}", settings.preset.label(), line.index));
    let weight = settings.font_weight.to_text_weight();

    if settings.preset == KineticTypographyPresetID::ParticleTypography
        || settings.preset == KineticTypographyPresetID::SmokeReveal
        || settings.preset == KineticTypographyPresetID::WordExplosion
    {
        let p_count = if reduced_motion {
            6
        } else {
            ((18.0 * settings.particle_density * chorus.particle_boost).round() as usize).clamp(4, 42)
        };
        for i in 0..p_count {
            let ph = (clock * (0.28 + seeded(seed, i as i64) * 0.4) + seeded(seed + 11, i as i64)) % 1.0;
            let px = w * seeded(seed + 3, i as i64) + (clock + i as f64).sin() * 24.0;
            let py = if settings.preset == KineticTypographyPresetID::SmokeReveal {
                h * (0.9 - ph * 0.8)
            } else {
                center.y + (seeded(seed + 9, i as i64) - 0.5) * h * 0.64
            };
            draw.push(ScenePrimitive::Circle {
                center: Point::new(px, py),
                radius: 2.0 + seeded(seed + 5, i as i64) * 3.0,
                fill: Some(stage.accent.with_opacity((1.0 - ph) * 0.55 * glow.min(1.4))),
                stroke: None,
                z: 0.7,
            });
        }
    }

    if settings.preset == KineticTypographyPresetID::LightSweep {
        let sx = w * (0.12 + 0.76 * tl.raw_progress());
        draw.push(ScenePrimitive::RadialGlow {
            center: Point::new(sx, center.y),
            radius: min_dim * 0.46,
            inner: stage.accent.with_opacity(0.32 * glow.min(1.2)),
            outer: Color::CLEAR,
            z: 0.6,
        });
    }

    if settings.preset == KineticTypographyPresetID::FrequencyTypography {
        let bars = 12;
        let bw = (w * 0.7) / bars as f64;
        for b in 0..bars {
            let h_val = (0.12 + react * 0.65 + (clock * 3.2 + b as f64 * 0.6).sin().abs() * 0.25)
                .clamp(0.08, 1.0)
                * h
                * 0.24;
            draw.push(ScenePrimitive::Rect {
                rect: Rect::new(w * 0.15 + b as f64 * bw + 3.0, h * 0.80 - h_val, bw - 6.0, h_val),
                color: stage.accent.with_opacity(0.26 * glow.min(1.2)),
                corner_radius: 3.0,
                stroke: None,
                rotation_deg: 0.0,
                z: 0.5,
            });
        }
    }

    if settings.preset == KineticTypographyPresetID::TypewriterPro {
        let full = line.text.clone();
        let chars: Vec<char> = full.chars().collect();
        let shown = if stage.is_plain {
            chars.len()
        } else {
            ((chars.len() as f64) * clamp01(tl.raw_progress() * 1.25)).round() as usize
        };
        let mut s: String = chars.into_iter().take(shown).collect();
        if !stage.is_plain && ((clock * 3.0) as i64) % 2 == 0 {
            s.push('|');
        }
        draw.push(ScenePrimitive::Text {
            text: s,
            center,
            font_size: (font_size * 0.90) as f32,
            font_role: MotionFontRole::Mono,
            weight,
            color: stage.text,
            shadow_color: Some(stage.accent.with_opacity(0.32 * glow)),
            shadow_radius: 12.0,
            shadow_y: 2.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation_deg: 0.0,
            tilt_x_deg: 0.0,
            tilt_y_deg: 0.0,
            blur_radius: 0.0,
            tracking: 0.6,
            opacity: tl.presence_opacity() as f32,
            pill_bg: None,
            underline: None,
            z: 2.0,
        });
        return;
    }

    for (ri, row) in rows.iter().enumerate() {
        let y = center.y - total_h * 0.5 + (ri as f64 + 0.5) * lh;
        let widths: Vec<f64> = row
            .iter()
            .map(|&wi| {
                let len = line.words[wi].text.chars().count().max(1) as f64;
                let wf = if needs_cluster_safe_animation(&line.words[wi].text) { 0.90 } else { 0.58 };
                len * font_size * wf
            })
            .collect();
        let space = font_size * 0.34;
        let rw = widths.iter().sum::<f64>() + space * row.len().saturating_sub(1) as f64;
        let mut x = center.x - rw * 0.5;
        for (col, &wi) in row.iter().enumerate() {
            let ww = widths[col];
            let pos = Point::new(x + ww * 0.5, y);
            x += ww + space;

            let word = &line.words[wi];
            let ws = WordRevealEngine::evaluate(word, stage.position, stage.is_plain);
            let st = tl.stagger_enter(wi, line.words.len(), 0.42, 0.30);
            let e = MotionEasing::ease_out_expo(st);
            let base_op = if ws.is_active || ws.is_past { 1.0 } else { 0.38 } * tl.presence_opacity();
            let (mut dx, mut dy, mut sx, mut sy, mut rot, mut blur) = (0.0, 0.0, 1.0, 1.0, 0.0, 0.0);
            let mut role = MotionFontRole::Display;
            let mut col_out = if ws.is_active { stage.accent } else { stage.text };

            match settings.preset {
                KineticTypographyPresetID::CinematicReveal => {
                    role = MotionFontRole::Editorial;
                    dy = (1.0 - e) * 18.0;
                    blur = BlurTransitionEngine::blur_for(st, tl.exit_eased(), settings.blur_strength * 0.6);
                }
                KineticTypographyPresetID::BlurEmergence => {
                    blur = BlurTransitionEngine::blur_for(st, tl.exit_eased(), settings.blur_strength * 1.25);
                    sx = 1.08 - e * 0.08;
                    sy = sx;
                }
                KineticTypographyPresetID::KineticFlow => {
                    dx = (1.0 - e) * -42.0 * amp;
                    if ws.is_active {
                        sx = 1.08 + react * 0.1;
                        sy = sx;
                    }
                }
                KineticTypographyPresetID::WordExplosion => {
                    let ang = seeded(seed, wi as i64) * PI * 2.0;
                    let spread = (1.0 - e) * 110.0 * amp + tl.exit_expo() * 140.0;
                    dx = ang.cos() * spread;
                    dy = ang.sin() * spread;
                    rot = (1.0 - e) * 28.0;
                }
                KineticTypographyPresetID::LiquidTypography => {
                    let ph = clock * 2.2 + wi as f64 * 0.7;
                    dy = ph.sin() * 14.0 * amp;
                    sx = 1.0 + ph.cos() * 0.08 * amp;
                    sy = 1.0 - ph.cos() * 0.08 * amp;
                }
                KineticTypographyPresetID::ElasticLetters => {
                    let pop = MotionEasing::ease_out_back(st, 2.0 * amp.min(1.3));
                    sx = pop.max(0.2);
                    sy = pop.max(0.2);
                }
                KineticTypographyPresetID::NeonPulse => {
                    if ws.is_active {
                        col_out = Color::WHITE;
                        sx = 1.08 + react * 0.12;
                        sy = sx;
                    } else {
                        col_out = stage.accent.blend(stage.text, 0.35);
                    }
                }
                KineticTypographyPresetID::FloatingWords => {
                    dy = (clock * 1.1 + wi as f64 * 0.9).sin() * 12.0 * amp;
                    dx = (clock * 0.7 + wi as f64 * 1.3).cos() * 8.0 * amp;
                }
                KineticTypographyPresetID::ParticleTypography => {
                    blur = (1.0 - e) * 8.0 * settings.blur_strength;
                    dy = (1.0 - e) * 24.0;
                }
                KineticTypographyPresetID::WaveTypography => {
                    let (_, wy, wr) = CharacterAnimationEngine::char_offset(wi, line.words.len(), clock, amp);
                    dy = wy;
                    rot = wr * 0.65;
                }
                KineticTypographyPresetID::GlitchReveal => {
                    let burst = if (clock * 8.0).sin() > 0.65 || st < 0.35 { 1.0 } else { 0.15 } * amp;
                    dx = (seeded(wi as i64, (clock * 22.0) as i64) - 0.5) * 18.0 * burst;
                    role = MotionFontRole::Mono;
                }
                KineticTypographyPresetID::MagneticWords => {
                    let pull = if ws.is_active { 1.0 } else { 0.0 };
                    dy = -pull * 10.0 * amp;
                    sx = 1.0 + pull * 0.14;
                    sy = 1.0 + pull * 0.14;
                }
                KineticTypographyPresetID::RotatingCharacters => {
                    if CharacterAnimationEngine::can_split(&word.text) {
                        rot = (1.0 - e) * 85.0 * if wi % 2 == 0 { 1.0 } else { -1.0 };
                    } else {
                        dy = (1.0 - e) * 16.0;
                    }
                }
                KineticTypographyPresetID::DepthTypography => {
                    let d = 0.8 + seeded(seed, wi as i64) * 0.45;
                    sx = d;
                    sy = d;
                    blur = if ws.is_active { 0.0 } else { (1.0 - d).abs() * 6.0 * settings.blur_strength };
                }
                KineticTypographyPresetID::SmokeReveal => {
                    dy = (1.0 - e) * 24.0;
                    blur = (1.0 - e) * 14.0 * settings.blur_strength;
                }
                KineticTypographyPresetID::LightSweep => {
                    let sx_pos = w * (0.12 + 0.76 * tl.raw_progress());
                    let lit = 1.0 - ((pos.x - sx_pos).abs() / (w * 0.28)).clamp(0.0, 1.0);
                    col_out = stage.text.blend(stage.accent, (lit * 0.5) as f32);
                }
                KineticTypographyPresetID::ChromaticMotion => {
                    draw.push(ScenePrimitive::Text {
                        text: word.text.clone(),
                        center: Point::new(pos.x - 4.0 * amp, pos.y),
                        font_size: font_size as f32,
                        font_role: role,
                        weight,
                        color: Color::rgb(1.0, 0.24, 0.42).with_opacity(0.42 * base_op),
                        shadow_color: None,
                        shadow_radius: 0.0,
                        shadow_y: 0.0,
                        scale_x: 1.0,
                        scale_y: 1.0,
                        rotation_deg: 0.0,
                        tilt_x_deg: 0.0,
                        tilt_y_deg: 0.0,
                        blur_radius: 0.0,
                        tracking: 0.0,
                        opacity: 0.55,
                        pill_bg: None,
                        underline: None,
                        z: 1.6,
                    });
                    draw.push(ScenePrimitive::Text {
                        text: word.text.clone(),
                        center: Point::new(pos.x + 4.0 * amp, pos.y),
                        font_size: font_size as f32,
                        font_role: role,
                        weight,
                        color: Color::rgb(0.20, 0.90, 1.0).with_opacity(0.42 * base_op),
                        shadow_color: None,
                        shadow_radius: 0.0,
                        shadow_y: 0.0,
                        scale_x: 1.0,
                        scale_y: 1.0,
                        rotation_deg: 0.0,
                        tilt_x_deg: 0.0,
                        tilt_y_deg: 0.0,
                        blur_radius: 0.0,
                        tracking: 0.0,
                        opacity: 0.55,
                        pill_bg: None,
                        underline: None,
                        z: 1.7,
                    });
                }
                KineticTypographyPresetID::FrequencyTypography => {
                    dy = -react * 22.0 * amp * (0.4 + seeded(seed, wi as i64) * 0.6);
                }
                KineticTypographyPresetID::DynamicChorus => {
                    if is_chorus {
                        sx = 1.14 + react * 0.14;
                        sy = sx;
                        col_out = if ws.is_active { Color::WHITE } else { stage.accent };
                    } else {
                        role = MotionFontRole::Editorial;
                    }
                }
                KineticTypographyPresetID::TypewriterPro => {}
            }

            let out_text = if settings.preset == KineticTypographyPresetID::DynamicChorus && is_chorus {
                display_cased(&word.text, true)
            } else {
                word.text.clone()
            };

            draw.push(ScenePrimitive::Text {
                text: out_text,
                center: Point::new(pos.x + dx, pos.y + dy),
                font_size: font_size as f32,
                font_role: role,
                weight: if ws.is_active { TextWeight::Black } else { weight },
                color: col_out,
                shadow_color: Some(stage.accent.with_opacity(0.42 * glow.min(1.5))),
                shadow_radius: (16.0 * glow.min(1.5)) as f32,
                shadow_y: 2.0,
                scale_x: sx as f32,
                scale_y: sy as f32,
                rotation_deg: rot as f32,
                tilt_x_deg: 0.0,
                tilt_y_deg: 0.0,
                blur_radius: blur as f32,
                tracking: 0.0,
                opacity: clamp01(base_op) as f32,
                pill_bg: None,
                underline: None,
                z: if ws.is_active { 2.5 } else { 2.0 },
            });
        }
    }
}
