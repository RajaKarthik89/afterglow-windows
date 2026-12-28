use std::f64::consts::PI;

use crate::animations::choreography::{RenderLine, RenderStageData};
use crate::animations::music_director::{MusicAwareDirector, MusicalSection, SectionAnalysis};
use crate::animations::primitives::{
    fit_font_size, line_words_text, measured_rows, MotionEasing, MotionFontRole,
    MotionPhaseTimeline,
};
use crate::animations::rendering::{DrawList, ScenePrimitive, TextWeight};
use crate::lyrics::models::LyricWord;
use crate::lyrics::multilingual::{display_cased, needs_cluster_safe_animation};
use crate::utils::color::Color;
use crate::utils::math::{clamp01, seeded, stable_seed, Point, Rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PresetCategory {
    Kinetic,
    Cinematic,
    Experimental,
    Musical,
}

impl PresetCategory {
    pub const ALL: [Self; 4] = [
        Self::Kinetic,
        Self::Cinematic,
        Self::Experimental,
        Self::Musical,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Kinetic => "Kinetic",
            Self::Cinematic => "Cinematic",
            Self::Experimental => "Experimental",
            Self::Musical => "Musical",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AnimationPresetID {
    WordSlam,
    ElasticPop,
    LetterCascade,
    Flip3D,
    KineticStack,
    GravityDrop,
    CinematicZoom,
    BlurReveal,
    DepthParallax,
    SpotlightReveal,
    VerticalShutter,
    ParticleFormation,
    LiquidMorph,
    GlitchDistortion,
    NeonFlicker,
    SmokeAndEmbers,
    ScrambleDecode,
    WaveTypography,
    RadialBurst,
    TypewriterReveal,
    LetterSqueeze,
    EchoTrail,
}

impl AnimationPresetID {
    pub const ALL: [Self; 22] = [
        Self::WordSlam,
        Self::ElasticPop,
        Self::LetterCascade,
        Self::Flip3D,
        Self::KineticStack,
        Self::GravityDrop,
        Self::CinematicZoom,
        Self::BlurReveal,
        Self::DepthParallax,
        Self::SpotlightReveal,
        Self::VerticalShutter,
        Self::ParticleFormation,
        Self::LiquidMorph,
        Self::GlitchDistortion,
        Self::NeonFlicker,
        Self::SmokeAndEmbers,
        Self::ScrambleDecode,
        Self::WaveTypography,
        Self::RadialBurst,
        Self::TypewriterReveal,
        Self::LetterSqueeze,
        Self::EchoTrail,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::WordSlam => "Word Slam",
            Self::ElasticPop => "Elastic Pop",
            Self::LetterCascade => "Letter Cascade",
            Self::Flip3D => "3D Flip",
            Self::KineticStack => "Kinetic Stack",
            Self::GravityDrop => "Gravity Drop",
            Self::CinematicZoom => "Cinematic Zoom",
            Self::BlurReveal => "Blur Reveal",
            Self::DepthParallax => "Depth Parallax",
            Self::SpotlightReveal => "Spotlight Reveal",
            Self::VerticalShutter => "Vertical Shutter",
            Self::ParticleFormation => "Particle Formation",
            Self::LiquidMorph => "Liquid Morph",
            Self::GlitchDistortion => "Glitch Distortion",
            Self::NeonFlicker => "Neon Flicker",
            Self::SmokeAndEmbers => "Smoke & Embers",
            Self::ScrambleDecode => "Scramble Decode",
            Self::WaveTypography => "Wave Typography",
            Self::RadialBurst => "Radial Burst",
            Self::TypewriterReveal => "Typewriter Reveal",
            Self::LetterSqueeze => "Letter Squeeze",
            Self::EchoTrail => "Echo Trail",
        }
    }

    pub fn category(self) -> PresetCategory {
        match self {
            Self::WordSlam
            | Self::ElasticPop
            | Self::LetterCascade
            | Self::Flip3D
            | Self::KineticStack
            | Self::GravityDrop => PresetCategory::Kinetic,
            Self::CinematicZoom
            | Self::BlurReveal
            | Self::DepthParallax
            | Self::SpotlightReveal
            | Self::VerticalShutter => PresetCategory::Cinematic,
            Self::ParticleFormation
            | Self::LiquidMorph
            | Self::GlitchDistortion
            | Self::NeonFlicker
            | Self::SmokeAndEmbers
            | Self::ScrambleDecode => PresetCategory::Experimental,
            Self::WaveTypography
            | Self::RadialBurst
            | Self::TypewriterReveal
            | Self::LetterSqueeze
            | Self::EchoTrail => PresetCategory::Musical,
        }
    }

    pub fn descriptor(self) -> AnimationPresetDescriptor {
        let (summary, duration_hint, energy) = match self {
            Self::WordSlam => ("Heavy scale slam with shockwave ring on each active word", 0.34, 0.95),
            Self::ElasticPop => ("Bouncy overshoot pop with harmonic recoil", 0.42, 0.85),
            Self::LetterCascade => ("Staggered glyph wave descending into baseline", 0.56, 0.72),
            Self::Flip3D => ("Perspective horizontal tile flip per word", 0.46, 0.78),
            Self::KineticStack => ("Alternating left/right editorial poster stack", 0.50, 0.88),
            Self::GravityDrop => ("Ballistic drop with floor bounce & shadow squash", 0.48, 0.86),
            Self::CinematicZoom => ("Slow theatrical push-in with depth haze", 0.85, 0.45),
            Self::BlurReveal => ("Optical rack-focus emergence from soft blur", 0.65, 0.40),
            Self::DepthParallax => ("Multi-plane layered depth drift across lines", 0.60, 0.55),
            Self::SpotlightReveal => ("Sweeping warm cone revealing illuminated ink", 0.62, 0.58),
            Self::VerticalShutter => ("Split aperture blades opening around lyric band", 0.52, 0.75),
            Self::ParticleFormation => ("Drifting sparks coalescing onto each word", 0.68, 0.80),
            Self::LiquidMorph => ("Organic fluid blobs and undulating baselines", 0.70, 0.62),
            Self::GlitchDistortion => ("Stepped RGB channel tear & slice offsets", 0.32, 0.96),
            Self::NeonFlicker => ("Discharge tube strike ignition with halo bloom", 0.44, 0.84),
            Self::SmokeAndEmbers => ("Rising glowing embers & hazy warm plumes", 0.78, 0.66),
            Self::ScrambleDecode => ("Cipher glyph scramble resolving cleanly to text", 0.54, 0.74),
            Self::WaveTypography => ("Travelling sinusoidal crest across words", 0.58, 0.70),
            Self::RadialBurst => ("Beat-locked radial spoke burst around center", 0.40, 0.92),
            Self::TypewriterReveal => ("Crisp monospace typing cadence with live caret", 0.60, 0.52),
            Self::LetterSqueeze => ("Wide tracking compression into razor baseline", 0.52, 0.76),
            Self::EchoTrail => ("Receding chromatic echo ghost copies", 0.58, 0.68),
        };
        AnimationPresetDescriptor {
            id: self,
            label: self.label(),
            category: self.category(),
            summary,
            enter_duration: duration_hint,
            energy,
        }
    }

    pub fn cycle(self, delta: isize) -> Self {
        let idx = Self::ALL.iter().position(|&x| x == self).unwrap_or(0) as isize;
        let len = Self::ALL.len() as isize;
        Self::ALL[((idx + delta).rem_euclid(len)) as usize]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AnimationPresetDescriptor {
    pub id: AnimationPresetID,
    pub label: &'static str,
    pub category: PresetCategory,
    pub summary: &'static str,
    pub enter_duration: f64,
    pub energy: f64,
}

#[derive(Clone, Debug)]
pub struct PresetRenderContext {
    pub preset: AnimationPresetID,
    pub stage: RenderStageData,
    pub music_aware: bool,
    pub section_analysis: Option<SectionAnalysis>,
    pub beat_pulse: f64,
    pub speed_multiplier: f64,
    pub intensity: f64,
    pub reduced_motion: bool,
}

impl PresetRenderContext {
    pub fn resolved_preset(&self, line: &RenderLine) -> (AnimationPresetID, MusicalSection, f64) {
        if !self.music_aware {
            return (self.preset, MusicalSection::Unknown, self.intensity.clamp(0.25, 1.8));
        }
        if let Some(analysis) = &self.section_analysis {
            let meta = analysis.meta(line.index);
            let seed = stable_seed(&format!("{}:{}", self.stage.track_title, self.stage.track_artist));
            let chosen = MusicAwareDirector::preset_for(meta.section, meta.intensity, self.preset, seed);
            let boost = (0.78 + meta.intensity * 0.44) * self.intensity;
            return (chosen, meta.section, boost.clamp(0.3, 1.9));
        }
        (self.preset, MusicalSection::Unknown, self.intensity.clamp(0.25, 1.8))
    }
}

fn word_positions(
    words: &[LyricWord],
    center: Point,
    max_width: f64,
    font_size: f64,
    width_factor: f64,
    line_factor: f64,
) -> Vec<(usize, Point, f64, usize, usize)> {
    let rows = measured_rows(words, max_width, font_size, width_factor);
    if rows.is_empty() {
        return Vec::new();
    }
    let line_h = font_size * line_factor;
    let total_h = rows.len() as f64 * line_h;
    let mut out = Vec::with_capacity(words.len());
    for (r_idx, row) in rows.iter().enumerate() {
        let y = center.y - total_h * 0.5 + (r_idx as f64 + 0.5) * line_h;
        let widths: Vec<f64> = row
            .iter()
            .map(|&wi| {
                let len = words[wi].text.chars().count().max(1) as f64;
                let mult = if needs_cluster_safe_animation(&words[wi].text) {
                    width_factor.max(0.88)
                } else {
                    width_factor
                };
                len * font_size * mult
            })
            .collect();
        let space = font_size * 0.36;
        let row_w: f64 = widths.iter().sum::<f64>() + space * row.len().saturating_sub(1) as f64;
        let mut x = center.x - row_w * 0.5;
        for (col, &wi) in row.iter().enumerate() {
            let ww = widths[col];
            out.push((wi, Point::new(x + ww * 0.5, y), ww, r_idx, rows.len()));
            x += ww + space;
        }
    }
    out
}

fn active_word_index(words: &[LyricWord], position: f64, is_plain: bool) -> Option<usize> {
    if is_plain || words.is_empty() {
        return None;
    }
    let mut found = None;
    for (i, w) in words.iter().enumerate() {
        if w.start <= position + 0.04 {
            found = Some(i);
        }
    }
    found
}

fn emit_ambient_backdrop_glow(
    draw: &mut DrawList,
    center: Point,
    min_dim: f64,
    accent: Color,
    secondary: Color,
    clock: f64,
    pulse: f64,
) {
    let dx = (clock * 0.45).sin() * min_dim * 0.08;
    let dy = (clock * 0.33).cos() * min_dim * 0.06;
    draw.push(ScenePrimitive::RadialGlow {
        center: Point::new(center.x + dx, center.y + dy),
        radius: min_dim * (0.48 + pulse * 0.09),
        inner: accent.with_opacity(0.18 + pulse * 0.14),
        outer: Color::CLEAR,
        z: -5.0,
    });
    draw.push(ScenePrimitive::RadialGlow {
        center: Point::new(center.x - dx * 0.7, center.y - dy * 0.8),
        radius: min_dim * 0.34,
        inner: secondary.with_opacity(0.10),
        outer: Color::CLEAR,
        z: -4.5,
    });
}

fn scramble_text(text: &str, progress: f64, clock: f64, seed: i64) -> String {
    if progress >= 0.98 || needs_cluster_safe_animation(text) {
        return text.to_string();
    }
    const GLYPHS: &[char] = &['#', '%', '&', 'X', '0', '1', '/', '\\', '*', '+', '?', '=', '@'];
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len().max(1);
    chars
        .into_iter()
        .enumerate()
        .map(|(i, c)| {
            if c.is_whitespace() {
                return c;
            }
            let threshold = i as f64 / total as f64;
            if progress > threshold * 0.85 + 0.15 {
                c
            } else {
                let tick = (clock * 18.0) as i64;
                let idx = (seeded(seed + i as i64, tick) * GLYPHS.len() as f64) as usize;
                GLYPHS[idx.min(GLYPHS.len() - 1)]
            }
        })
        .collect()
}

pub fn build_preset_scene(ctx: &PresetRenderContext, draw: &mut DrawList) {
    let stage = &ctx.stage;
    let w = stage.size.width.max(120.0);
    let h = stage.size.height.max(120.0);
    let min_dim = w.min(h);
    let center = Point::new(w * 0.5, h * 0.5);
    let Some(line) = stage.current_line() else {
        draw.push(ScenePrimitive::Text {
            text: "Waiting for lyric line…".to_string(),
            center,
            font_size: (min_dim * 0.042).max(16.0) as f32,
            font_role: MotionFontRole::Editorial,
            weight: TextWeight::Medium,
            color: stage.secondary.with_opacity(0.65),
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
            opacity: 0.8,
            pill_bg: None,
            underline: None,
            z: 1.0,
        });
        return;
    };

    let (preset, _section, eff_intensity) = ctx.resolved_preset(line);
    let desc = preset.descriptor();
    let speed = ctx.speed_multiplier.clamp(0.4, 2.2);
    let rm = ctx.reduced_motion;
    let motion_amp = if rm { 0.18 } else { eff_intensity };
    let tl = MotionPhaseTimeline {
        position: stage.position,
        line_start: line.start,
        line_end: line.end,
        enter_duration: desc.enter_duration / speed,
        exit_duration: 0.34 / speed,
        is_plain: stage.is_plain,
    };

    let pulse = if rm { 0.0 } else { ctx.beat_pulse.clamp(0.0, 1.0) * eff_intensity };
    let clock = stage.clock * speed;
    let text_primary = stage.text;
    let accent = stage.accent;
    let secondary = stage.secondary;
    let base_font = fit_font_size(
        (stage.font_size * stage.text_scale).clamp(24.0, min_dim * 0.13),
        &line.words,
        w * 0.82,
        h * 0.62,
        0.58,
        1.32,
    );
    let active_idx = active_word_index(&line.words, stage.position, stage.is_plain);
    let seed = stable_seed(&format!("{}:{}", line.index, line.text));
    let layout = word_positions(&line.words, center, w * 0.82, base_font, 0.58, 1.32);

    emit_ambient_backdrop_glow(draw, center, min_dim, accent, secondary, clock, pulse);

    if line.index + 1 < stage.lines.len() && !stage.is_plain {
        let next = &stage.lines[line.index + 1];
        draw.push(ScenePrimitive::Text {
            text: next.text.clone(),
            center: Point::new(center.x, h * 0.84),
            font_size: (base_font * 0.38).max(13.0) as f32,
            font_role: MotionFontRole::Editorial,
            weight: TextWeight::Regular,
            color: secondary.with_opacity(0.36 * tl.presence_opacity()),
            shadow_color: None,
            shadow_radius: 0.0,
            shadow_y: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation_deg: 0.0,
            tilt_x_deg: 0.0,
            tilt_y_deg: 0.0,
            blur_radius: 1.5,
            tracking: 0.0,
            opacity: 0.48,
            pill_bg: None,
            underline: None,
            z: 0.5,
        });
    }

    match preset {
        AnimationPresetID::WordSlam => {
            for (wi, pos, ww, _ri, _rc) in layout {
                let word = &line.words[wi];
                let age = tl.word_age(word);
                let is_cur = active_idx == Some(wi);
                let is_past = active_idx.map(|a| wi < a).unwrap_or(stage.is_plain);
                let hit = if age < 0.0 && !stage.is_plain {
                    0.0
                } else {
                    MotionEasing::ease_out_expo(tl.stagger_enter(wi, line.words.len(), 0.25, 0.22))
                };
                let slam_scale = if is_cur || (is_past && age < 0.24) {
                    1.0 + (1.0 - MotionEasing::ease_out_cubic(age / 0.24)) * 0.65 * motion_amp
                        + pulse * 0.08
                } else {
                    1.0
                };
                let op = if is_past || is_cur { 1.0 } else { 0.34 } * tl.presence_opacity() * hit.max(0.18);
                if is_cur && age < 0.42 && !rm {
                    let r = ww * 0.5 + age * min_dim * 0.42;
                    draw.push(ScenePrimitive::Circle {
                        center: pos,
                        radius: r,
                        fill: None,
                        stroke: Some((accent.with_opacity((1.0 - age / 0.42) * 0.55), 2.5)),
                        z: 1.0,
                    });
                }
                let kick_y = if is_cur { (1.0 - MotionEasing::ease_out_quad(age / 0.18)) * -14.0 * motion_amp } else { 0.0 };
                draw.push(ScenePrimitive::Text {
                    text: display_cased(&word.text, true),
                    center: Point::new(pos.x, pos.y + kick_y),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: TextWeight::Black,
                    color: if is_cur { text_primary.blend(accent, 0.25) } else { text_primary },
                    shadow_color: Some(accent.with_opacity(if is_cur { 0.45 } else { 0.0 })),
                    shadow_radius: if is_cur { 18.0 } else { 0.0 },
                    shadow_y: 4.0,
                    scale_x: slam_scale as f32,
                    scale_y: slam_scale as f32,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: 0.0,
                    tracking: 0.0,
                    opacity: op as f32,
                    pill_bg: None,
                    underline: None,
                    z: if is_cur { 3.0 } else { 2.0 },
                });
            }
        }
        AnimationPresetID::ElasticPop => {
            for (wi, pos, _ww, _ri, _rc) in layout {
                let word = &line.words[wi];
                let st = tl.stagger_enter(wi, line.words.len(), 0.36, 0.34);
                let pop = MotionEasing::ease_out_back(st, 2.2 * motion_amp.min(1.4));
                let is_cur = active_idx == Some(wi);
                let age = tl.word_age(word);
                let wobble = if is_cur {
                    MotionEasing::damped_impact(age, 0.32, 18.0) * 0.18 * motion_amp
                } else {
                    0.0
                };
                draw.push(ScenePrimitive::Text {
                    text: word.text.clone(),
                    center: Point::new(pos.x, pos.y + (1.0 - pop) * 26.0 * motion_amp),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Rounded,
                    weight: TextWeight::Heavy,
                    color: if is_cur { accent } else { text_primary },
                    shadow_color: Some(Color::BLACK.with_opacity(0.45)),
                    shadow_radius: 10.0,
                    shadow_y: 5.0,
                    scale_x: (pop.max(0.05) * (1.0 + wobble)) as f32,
                    scale_y: (pop.max(0.05) * (1.0 - wobble * 0.7)) as f32,
                    rotation_deg: (wobble * 16.0) as f32,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: 0.0,
                    tracking: 0.0,
                    opacity: (tl.presence_opacity() * clamp01(st * 1.6)) as f32,
                    pill_bg: if is_cur { Some(accent.with_opacity(0.18)) } else { None },
                    underline: None,
                    z: if is_cur { 3.0 } else { 2.0 },
                });
            }
        }
        AnimationPresetID::LetterCascade => {
            let line_txt = line_words_text(line);
            let cluster_safe = needs_cluster_safe_animation(&line_txt);
            if cluster_safe {
                for (wi, pos, _ww, _ri, _rc) in layout {
                    let st = tl.stagger_enter(wi, line.words.len(), 0.48, 0.28);
                    let e = MotionEasing::ease_out_quint(st);
                    let is_cur = active_idx == Some(wi);
                    draw.push(ScenePrimitive::Text {
                        text: line.words[wi].text.clone(),
                        center: Point::new(pos.x, pos.y - (1.0 - e) * 44.0 * motion_amp),
                        font_size: base_font as f32,
                        font_role: MotionFontRole::Display,
                        weight: if is_cur { TextWeight::Bold } else { TextWeight::Medium },
                        color: if is_cur { accent } else { text_primary },
                        shadow_color: Some(Color::BLACK.with_opacity(0.4)),
                        shadow_radius: 8.0,
                        shadow_y: 4.0,
                        scale_x: 1.0,
                        scale_y: 1.0,
                        rotation_deg: 0.0,
                        tilt_x_deg: 0.0,
                        tilt_y_deg: 0.0,
                        blur_radius: ((1.0 - e) * 6.0) as f32,
                        tracking: 0.0,
                        opacity: (e * tl.presence_opacity()) as f32,
                        pill_bg: None,
                        underline: None,
                        z: 2.0,
                    });
                }
            } else {
                let chars: Vec<char> = line_txt.chars().collect();
                let step = (base_font * 0.58).min((w * 0.80) / chars.len().max(1) as f64);
                let start_x = center.x - (chars.len().saturating_sub(1) as f64) * step * 0.5;
                for (ci, ch) in chars.iter().enumerate() {
                    if ch.is_whitespace() {
                        continue;
                    }
                    let st = tl.stagger_enter(ci, chars.len(), 0.52, 0.26);
                    let e = MotionEasing::ease_out_back(st, 1.3);
                    let ex = tl.stagger_exit(ci, chars.len(), 0.25);
                    let y = center.y - (1.0 - e) * 58.0 * motion_amp + ex * 46.0 * motion_amp;
                    let col = text_primary.blend(accent, (0.5 + 0.5 * (ci as f64 * 0.4 + clock * 2.2).sin()) as f32 * 0.45);
                    draw.push(ScenePrimitive::Text {
                        text: ch.to_string(),
                        center: Point::new(start_x + ci as f64 * step, y),
                        font_size: base_font as f32,
                        font_role: MotionFontRole::Display,
                        weight: TextWeight::Bold,
                        color: col,
                        shadow_color: Some(accent.with_opacity(0.25)),
                        shadow_radius: 8.0,
                        shadow_y: 3.0,
                        scale_x: 1.0,
                        scale_y: (0.7 + e * 0.3) as f32,
                        rotation_deg: ((1.0 - e) * if ci % 2 == 0 { -18.0 } else { 18.0 }) as f32,
                        tilt_x_deg: 0.0,
                        tilt_y_deg: 0.0,
                        blur_radius: ((1.0 - e) * 4.0) as f32,
                        tracking: 0.0,
                        opacity: (clamp01(st * 1.8) * (1.0 - ex)) as f32,
                        pill_bg: None,
                        underline: None,
                        z: 2.0,
                    });
                }
            }
        }
        AnimationPresetID::Flip3D => {
            for (wi, pos, _ww, _ri, _rc) in layout {
                let st = tl.stagger_enter(wi, line.words.len(), 0.38, 0.34);
                let e = MotionEasing::ease_out_cubic(st);
                let is_cur = active_idx == Some(wi);
                let flip_angle = (1.0 - e) * 86.0;
                let squash_y = (flip_angle.to_radians().cos()).abs().max(0.08);
                draw.push(ScenePrimitive::Text {
                    text: line.words[wi].text.clone(),
                    center: pos,
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: TextWeight::Heavy,
                    color: if is_cur { accent } else { text_primary },
                    shadow_color: Some(Color::BLACK.with_opacity(0.55)),
                    shadow_radius: 14.0,
                    shadow_y: (8.0 * squash_y) as f32,
                    scale_x: (1.0 + if is_cur { 0.06 } else { 0.0 }) as f32,
                    scale_y: squash_y as f32,
                    rotation_deg: 0.0,
                    tilt_x_deg: flip_angle as f32,
                    tilt_y_deg: ((wi as f64 - 1.5) * 4.0 * motion_amp) as f32,
                    blur_radius: 0.0,
                    tracking: 0.0,
                    opacity: (e * tl.presence_opacity()) as f32,
                    pill_bg: None,
                    underline: None,
                    z: if is_cur { 3.0 } else { 2.0 },
                });
            }
        }
        AnimationPresetID::KineticStack => {
            let count = line.words.len().max(1);
            let row_h = (h * 0.68) / count as f64;
            let sz = (row_h * 0.72).clamp(20.0, base_font * 1.15);
            for (wi, word) in line.words.iter().enumerate() {
                let st = tl.stagger_enter(wi, count, 0.42, 0.28);
                let e = MotionEasing::ease_out_expo(st);
                let dir = if wi % 2 == 0 { -1.0 } else { 1.0 };
                let x = center.x + dir * (1.0 - e) * w * 0.36 + dir * w * 0.04;
                let y = h * 0.18 + (wi as f64 + 0.5) * row_h;
                let is_cur = active_idx == Some(wi);
                draw.push(ScenePrimitive::Rect {
                    rect: Rect::new(x - w * 0.16, y - sz * 0.45, w * 0.32, sz * 0.90),
                    color: if is_cur { accent.with_opacity(0.24) } else { Color::CLEAR },
                    corner_radius: 6.0,
                    stroke: Some((accent.with_opacity(if is_cur { 0.65 } else { 0.14 }), 1.2)),
                    rotation_deg: (dir * 1.2) as f32,
                    z: 1.0,
                });
                draw.push(ScenePrimitive::Text {
                    text: display_cased(&word.text, true),
                    center: Point::new(x, y),
                    font_size: sz as f32,
                    font_role: MotionFontRole::Display,
                    weight: if is_cur { TextWeight::Black } else { TextWeight::Bold },
                    color: if is_cur { text_primary } else { secondary },
                    shadow_color: None,
                    shadow_radius: 0.0,
                    shadow_y: 0.0,
                    scale_x: (1.0 + pulse * if is_cur { 0.08 } else { 0.0 }) as f32,
                    scale_y: 1.0,
                    rotation_deg: (dir * 1.2) as f32,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: 0.0,
                    tracking: 0.0,
                    opacity: (e * tl.presence_opacity()) as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        AnimationPresetID::GravityDrop => {
            for (wi, pos, ww, _ri, _rc) in layout {
                let st = tl.stagger_enter(wi, line.words.len(), 0.42, 0.36);
                let bounce_y = if st < 0.55 {
                    let u = st / 0.55;
                    -(1.0 - u * u) * h * 0.42 * motion_amp
                } else {
                    let u = (st - 0.55) / 0.45;
                    -((u * PI * 2.0).sin().abs()) * (1.0 - u) * 28.0 * motion_amp
                };
                let is_cur = active_idx == Some(wi);
                let shadow_w = (ww * (0.45 + 0.55 * st)).max(16.0);
                draw.push(ScenePrimitive::Rect {
                    rect: Rect::new(pos.x - shadow_w * 0.5, pos.y + base_font * 0.48, shadow_w, 4.0),
                    color: Color::BLACK.with_opacity(0.32 * st * tl.presence_opacity()),
                    corner_radius: 2.0,
                    stroke: None,
                    rotation_deg: 0.0,
                    z: 1.0,
                });
                draw.push(ScenePrimitive::Text {
                    text: line.words[wi].text.clone(),
                    center: Point::new(pos.x, pos.y + bounce_y),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: TextWeight::Heavy,
                    color: if is_cur { accent } else { text_primary },
                    shadow_color: None,
                    shadow_radius: 0.0,
                    shadow_y: 0.0,
                    scale_x: if st > 0.52 && st < 0.62 { 1.12 } else { 1.0 },
                    scale_y: if st > 0.52 && st < 0.62 { 0.88 } else { 1.0 },
                    rotation_deg: ((1.0 - st) * (seeded(seed, wi as i64) - 0.5) * 16.0) as f32,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: 0.0,
                    tracking: 0.0,
                    opacity: (clamp01(st * 2.2) * tl.presence_opacity()) as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        AnimationPresetID::CinematicZoom => {
            let zoom = 0.84 + tl.raw_progress() * 0.34 * motion_amp + tl.exit_expo() * 0.28;
            let blur = (1.0 - tl.enter_eased()) * 10.0 + tl.exit_eased() * 8.0;
            draw.push(ScenePrimitive::Rect {
                rect: Rect::new(0.0, 0.0, w, h * 0.11),
                color: Color::BLACK.with_opacity(0.68),
                corner_radius: 0.0,
                stroke: None,
                rotation_deg: 0.0,
                z: 4.0,
            });
            draw.push(ScenePrimitive::Rect {
                rect: Rect::new(0.0, h * 0.89, w, h * 0.11),
                color: Color::BLACK.with_opacity(0.68),
                corner_radius: 0.0,
                stroke: None,
                rotation_deg: 0.0,
                z: 4.0,
            });
            for (wi, pos, _ww, _ri, _rc) in layout {
                let is_cur = active_idx == Some(wi);
                let px = center.x + (pos.x - center.x) * zoom;
                let py = center.y + (pos.y - center.y) * zoom;
                draw.push(ScenePrimitive::Text {
                    text: line.words[wi].text.clone(),
                    center: Point::new(px, py),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Editorial,
                    weight: if is_cur { TextWeight::Bold } else { TextWeight::Regular },
                    color: if is_cur { text_primary.blend(accent, 0.2) } else { text_primary.with_opacity(0.76) },
                    shadow_color: Some(Color::BLACK.with_opacity(0.65)),
                    shadow_radius: 18.0,
                    shadow_y: 6.0,
                    scale_x: zoom as f32,
                    scale_y: zoom as f32,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: blur as f32,
                    tracking: 1.5,
                    opacity: tl.presence_opacity() as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        AnimationPresetID::BlurReveal => {
            for (wi, pos, _ww, _ri, _rc) in layout {
                let st = tl.stagger_enter(wi, line.words.len(), 0.48, 0.42);
                let e = MotionEasing::ease_out_quart(st);
                let is_cur = active_idx == Some(wi);
                let focus_blur = (1.0 - e) * 20.0 + tl.exit_eased() * 14.0;
                draw.push(ScenePrimitive::Text {
                    text: line.words[wi].text.clone(),
                    center: Point::new(pos.x, pos.y + (1.0 - e) * 14.0),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Editorial,
                    weight: if is_cur { TextWeight::Semibold } else { TextWeight::Light },
                    color: if is_cur { text_primary } else { secondary },
                    shadow_color: Some(accent.with_opacity(if is_cur { 0.35 } else { 0.08 })),
                    shadow_radius: 14.0,
                    shadow_y: 0.0,
                    scale_x: (1.08 - e * 0.08) as f32,
                    scale_y: (1.08 - e * 0.08) as f32,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: focus_blur as f32,
                    tracking: 0.5,
                    opacity: (e * tl.presence_opacity()) as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        AnimationPresetID::DepthParallax => {
            if line.index > 0 {
                let prev = &stage.lines[line.index - 1];
                draw.push(ScenePrimitive::Text {
                    text: prev.text.clone(),
                    center: Point::new(center.x + (clock * 0.4).sin() * 24.0, h * 0.22),
                    font_size: (base_font * 0.54).max(16.0) as f32,
                    font_role: MotionFontRole::Editorial,
                    weight: TextWeight::Regular,
                    color: secondary.with_opacity(0.28),
                    shadow_color: None,
                    shadow_radius: 0.0,
                    shadow_y: 0.0,
                    scale_x: 0.90,
                    scale_y: 0.90,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: 3.5,
                    tracking: 0.0,
                    opacity: 0.45,
                    pill_bg: None,
                    underline: None,
                    z: 0.4,
                });
            }
            for (wi, pos, _ww, _ri, _rc) in layout {
                let depth = 0.65 + seeded(seed, wi as i64) * 0.7;
                let px = pos.x + (clock * 0.55).sin() * 18.0 * depth * motion_amp;
                let py = pos.y + (clock * 0.42).cos() * 10.0 * depth * motion_amp;
                let is_cur = active_idx == Some(wi);
                draw.push(ScenePrimitive::Text {
                    text: line.words[wi].text.clone(),
                    center: Point::new(px, py),
                    font_size: (base_font * (0.85 + 0.18 * depth)) as f32,
                    font_role: MotionFontRole::Display,
                    weight: if is_cur { TextWeight::Bold } else { TextWeight::Medium },
                    color: if is_cur { accent } else { text_primary },
                    shadow_color: Some(Color::BLACK.with_opacity(0.45)),
                    shadow_radius: (12.0 * depth) as f32,
                    shadow_y: (6.0 * depth) as f32,
                    scale_x: 1.0,
                    scale_y: 1.0,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: if is_cur { 0.0 } else { (1.0 - depth).abs() * 2.5 } as f32,
                    tracking: 0.0,
                    opacity: tl.presence_opacity() as f32,
                    pill_bg: None,
                    underline: None,
                    z: (1.0 + depth) as f32,
                });
            }
        }
        AnimationPresetID::SpotlightReveal => {
            let sweep_x = w * (0.14 + 0.72 * tl.raw_progress());
            draw.push(ScenePrimitive::RadialGlow {
                center: Point::new(sweep_x, center.y),
                radius: min_dim * 0.44,
                inner: accent.with_opacity(0.36 * tl.presence_opacity()),
                outer: Color::CLEAR,
                z: 0.5,
            });
            for (wi, pos, _ww, _ri, _rc) in layout {
                let dist = ((pos.x - sweep_x).abs() / (w * 0.28)).clamp(0.0, 1.0);
                let lit = 1.0 - dist * 0.82;
                let is_cur = active_idx == Some(wi);
                draw.push(ScenePrimitive::Text {
                    text: line.words[wi].text.clone(),
                    center: pos,
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Editorial,
                    weight: if is_cur || lit > 0.75 { TextWeight::Bold } else { TextWeight::Regular },
                    color: text_primary.blend(accent, (lit * 0.35) as f32),
                    shadow_color: Some(accent.with_opacity(lit * 0.45)),
                    shadow_radius: (18.0 * lit) as f32,
                    shadow_y: 0.0,
                    scale_x: (0.98 + lit * 0.08) as f32,
                    scale_y: (0.98 + lit * 0.08) as f32,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: ((1.0 - lit) * 3.0) as f32,
                    tracking: 0.6,
                    opacity: (lit * tl.presence_opacity()) as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        AnimationPresetID::VerticalShutter => {
            let open = tl.enter_eased() * (1.0 - tl.exit_eased());
            let gap = (h * 0.22 * open).max(2.0);
            draw.push(ScenePrimitive::Line {
                a: Point::new(w * 0.08, center.y - gap),
                b: Point::new(w * 0.92, center.y - gap),
                color: accent.with_opacity(0.68),
                width: 2.0,
                z: 3.0,
            });
            draw.push(ScenePrimitive::Line {
                a: Point::new(w * 0.08, center.y + gap),
                b: Point::new(w * 0.92, center.y + gap),
                color: accent.with_opacity(0.68),
                width: 2.0,
                z: 3.0,
            });
            for (wi, pos, _ww, _ri, _rc) in layout {
                let is_cur = active_idx == Some(wi);
                draw.push(ScenePrimitive::Text {
                    text: display_cased(&line.words[wi].text, true),
                    center: pos,
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: TextWeight::Heavy,
                    color: if is_cur { accent } else { text_primary },
                    shadow_color: None,
                    shadow_radius: 0.0,
                    shadow_y: 0.0,
                    scale_x: 1.0,
                    scale_y: open.max(0.05) as f32,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: 0.0,
                    tracking: 0.8,
                    opacity: open as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        AnimationPresetID::ParticleFormation => {
            let form = tl.enter_eased();
            let scatter = (1.0 - form) * 140.0 * motion_amp + tl.exit_eased() * 120.0;
            for (wi, pos, _ww, _ri, _rc) in layout {
                let is_cur = active_idx == Some(wi);
                let p_count = if rm { 2 } else { 7 };
                for pi in 0..p_count {
                    let ang = seeded(seed + wi as i64 * 17, pi) * PI * 2.0 + clock * 0.6;
                    let dist = (1.0 - form) * (30.0 + seeded(wi as i64, pi + 9) * 130.0)
                        + 12.0 * (clock * 1.6 + pi as f64).sin().abs();
                    let px = pos.x + ang.cos() * dist;
                    let py = pos.y + ang.sin() * dist;
                    draw.push(ScenePrimitive::Circle {
                        center: Point::new(px, py),
                        radius: (2.0 + if is_cur { 2.0 } else { 0.8 }) * (1.0 - form * 0.45),
                        fill: Some(accent.with_opacity(0.62 * tl.presence_opacity())),
                        stroke: None,
                        z: 1.2,
                    });
                }
                let jx = (seeded(seed, wi as i64 * 3) - 0.5) * scatter;
                let jy = (seeded(seed + 5, wi as i64 * 3) - 0.5) * scatter;
                draw.push(ScenePrimitive::Text {
                    text: line.words[wi].text.clone(),
                    center: Point::new(pos.x + jx, pos.y + jy),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: if is_cur { TextWeight::Bold } else { TextWeight::Medium },
                    color: if is_cur { accent } else { text_primary },
                    shadow_color: Some(accent.with_opacity(0.32)),
                    shadow_radius: 12.0,
                    shadow_y: 0.0,
                    scale_x: 1.0,
                    scale_y: 1.0,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: ((1.0 - form) * 8.0) as f32,
                    tracking: 0.0,
                    opacity: (form * tl.presence_opacity()) as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        AnimationPresetID::LiquidMorph => {
            for bi in 0..5 {
                let ang = clock * (0.28 + bi as f64 * 0.07) + bi as f64 * 1.25;
                let bx = center.x + ang.cos() * min_dim * 0.24;
                let by = center.y + (ang * 1.3).sin() * min_dim * 0.14;
                draw.push(ScenePrimitive::RadialGlow {
                    center: Point::new(bx, by),
                    radius: min_dim * (0.16 + 0.04 * (clock + bi as f64).sin()),
                    inner: accent.with_opacity(0.18),
                    outer: Color::CLEAR,
                    z: 0.6,
                });
            }
            for (wi, pos, _ww, _ri, _rc) in layout {
                let phase = clock * 2.2 + wi as f64 * 0.72;
                let dy = phase.sin() * 14.0 * motion_amp;
                let sx = 1.0 + (phase * 0.9).cos() * 0.09 * motion_amp;
                let sy = 1.0 - (phase * 0.9).cos() * 0.09 * motion_amp;
                let is_cur = active_idx == Some(wi);
                draw.push(ScenePrimitive::Text {
                    text: line.words[wi].text.clone(),
                    center: Point::new(pos.x, pos.y + dy),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Rounded,
                    weight: TextWeight::Bold,
                    color: if is_cur { text_primary.blend(accent, 0.45) } else { text_primary },
                    shadow_color: Some(accent.with_opacity(0.28)),
                    shadow_radius: 16.0,
                    shadow_y: 4.0,
                    scale_x: sx as f32,
                    scale_y: sy as f32,
                    rotation_deg: (phase.cos() * 3.5 * motion_amp) as f32,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: (phase.sin().abs() * 1.4) as f32,
                    tracking: 0.0,
                    opacity: tl.presence_opacity() as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        AnimationPresetID::GlitchDistortion => {
            let burst = if (clock * 7.5).sin() > 0.68 || tl.enter_linear() < 0.35 || pulse > 0.55 {
                1.0
            } else {
                0.22
            } * motion_amp;
            for (wi, pos, _ww, _ri, _rc) in layout {
                let jitter = (seeded(wi as i64, (clock * 24.0) as i64) - 0.5) * 26.0 * burst;
                let is_cur = active_idx == Some(wi);
                let txt = line.words[wi].text.clone();
                if burst > 0.35 && !rm {
                    draw.push(ScenePrimitive::Text {
                        text: txt.clone(),
                        center: Point::new(pos.x - 6.0 * burst + jitter * 0.4, pos.y),
                        font_size: base_font as f32,
                        font_role: MotionFontRole::Mono,
                        weight: TextWeight::Black,
                        color: Color::rgb(1.0, 0.16, 0.32).with_opacity(0.62 * tl.presence_opacity()),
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
                        opacity: 0.65,
                        pill_bg: None,
                        underline: None,
                        z: 1.8,
                    });
                    draw.push(ScenePrimitive::Text {
                        text: txt.clone(),
                        center: Point::new(pos.x + 6.0 * burst - jitter * 0.4, pos.y),
                        font_size: base_font as f32,
                        font_role: MotionFontRole::Mono,
                        weight: TextWeight::Black,
                        color: Color::rgb(0.14, 0.94, 1.0).with_opacity(0.62 * tl.presence_opacity()),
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
                        opacity: 0.65,
                        pill_bg: None,
                        underline: None,
                        z: 1.9,
                    });
                }
                draw.push(ScenePrimitive::Text {
                    text: txt,
                    center: Point::new(pos.x + jitter * 0.25, pos.y),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Mono,
                    weight: TextWeight::Black,
                    color: if is_cur { accent } else { text_primary },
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
                    opacity: tl.presence_opacity() as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.2,
                });
            }
        }
        AnimationPresetID::NeonFlicker => {
            for (wi, pos, _ww, _ri, _rc) in layout {
                let tick = (clock * 19.0 + wi as f64 * 3.1) as i64;
                let st = tl.stagger_enter(wi, line.words.len(), 0.36, 0.28);
                let flicker = if st < 0.8 && seeded(seed + wi as i64, tick) < 0.32 {
                    0.22
                } else {
                    1.0
                };
                let is_cur = active_idx == Some(wi);
                let glow_col = if is_cur { accent.blend(Color::WHITE, 0.3) } else { accent };
                draw.push(ScenePrimitive::RadialGlow {
                    center: pos,
                    radius: base_font * 1.45,
                    inner: glow_col.with_opacity(0.28 * flicker * tl.presence_opacity()),
                    outer: Color::CLEAR,
                    z: 1.2,
                });
                draw.push(ScenePrimitive::Text {
                    text: line.words[wi].text.clone(),
                    center: pos,
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: TextWeight::Bold,
                    color: if is_cur { Color::WHITE } else { glow_col },
                    shadow_color: Some(glow_col.with_opacity(0.85 * flicker)),
                    shadow_radius: 22.0,
                    shadow_y: 0.0,
                    scale_x: 1.0,
                    scale_y: 1.0,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: 0.0,
                    tracking: 1.0,
                    opacity: (flicker * tl.presence_opacity()) as f32,
                    pill_bg: None,
                    underline: Some((glow_col.with_opacity(0.75 * flicker), 2.0)),
                    z: 2.2,
                });
            }
        }
        AnimationPresetID::SmokeAndEmbers => {
            let ember_count = if rm { 6 } else { 22 };
            for i in 0..ember_count {
                let speed_i = 0.22 + seeded(seed, i) * 0.42;
                let life = (clock * speed_i + seeded(seed + 19, i)) % 1.0;
                let ex = w * seeded(seed + 7, i) + (clock * 1.4 + i as f64).sin() * 24.0;
                let ey = h * (0.94 - life * 0.88);
                let col = Color::rgb(1.0, 0.56 + (life * 0.35) as f32, 0.18).with_opacity((1.0 - life) * 0.72);
                draw.push(ScenePrimitive::Circle {
                    center: Point::new(ex, ey),
                    radius: (1.5 + seeded(seed + 3, i) * 3.0) * (1.0 - life * 0.5),
                    fill: Some(col),
                    stroke: None,
                    z: 1.4,
                });
            }
            for (wi, pos, _ww, _ri, _rc) in layout {
                let st = tl.stagger_enter(wi, line.words.len(), 0.44, 0.40);
                let e = MotionEasing::ease_out_cubic(st);
                let is_cur = active_idx == Some(wi);
                draw.push(ScenePrimitive::Text {
                    text: line.words[wi].text.clone(),
                    center: Point::new(pos.x, pos.y + (1.0 - e) * 26.0),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Editorial,
                    weight: if is_cur { TextWeight::Bold } else { TextWeight::Medium },
                    color: if is_cur { Color::rgb(1.0, 0.78, 0.46) } else { text_primary },
                    shadow_color: Some(Color::rgb(1.0, 0.42, 0.12).with_opacity(0.45)),
                    shadow_radius: 18.0,
                    shadow_y: 2.0,
                    scale_x: 1.0,
                    scale_y: 1.0,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: ((1.0 - e) * 12.0) as f32,
                    tracking: 0.4,
                    opacity: (e * tl.presence_opacity()) as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.2,
                });
            }
        }
        AnimationPresetID::ScrambleDecode => {
            for (wi, pos, _ww, _ri, _rc) in layout {
                let st = tl.stagger_enter(wi, line.words.len(), 0.42, 0.40);
                let txt = scramble_text(&line.words[wi].text, st, clock, seed + wi as i64 * 11);
                let is_cur = active_idx == Some(wi);
                draw.push(ScenePrimitive::Text {
                    text: txt,
                    center: pos,
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Mono,
                    weight: if is_cur { TextWeight::Bold } else { TextWeight::Medium },
                    color: if st < 0.96 { accent } else if is_cur { text_primary.blend(accent, 0.28) } else { text_primary },
                    shadow_color: None,
                    shadow_radius: 0.0,
                    shadow_y: 0.0,
                    scale_x: 1.0,
                    scale_y: 1.0,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: 0.0,
                    tracking: 0.5,
                    opacity: tl.presence_opacity() as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        AnimationPresetID::WaveTypography => {
            for (wi, pos, _ww, _ri, _rc) in layout {
                let ph = clock * 3.0 + wi as f64 * 0.65;
                let dy = ph.sin() * 22.0 * motion_amp;
                let rot = ph.cos() * 6.5 * motion_amp;
                let is_cur = active_idx == Some(wi);
                draw.push(ScenePrimitive::Text {
                    text: line.words[wi].text.clone(),
                    center: Point::new(pos.x, pos.y + dy),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: if is_cur { TextWeight::Black } else { TextWeight::Semibold },
                    color: if is_cur { accent } else { text_primary },
                    shadow_color: Some(accent.with_opacity(0.24)),
                    shadow_radius: 10.0,
                    shadow_y: 3.0,
                    scale_x: (1.0 + if is_cur { 0.12 + pulse * 0.08 } else { 0.0 }) as f32,
                    scale_y: (1.0 + if is_cur { 0.12 + pulse * 0.08 } else { 0.0 }) as f32,
                    rotation_deg: rot as f32,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: 0.0,
                    tracking: 0.0,
                    opacity: tl.presence_opacity() as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        AnimationPresetID::RadialBurst => {
            let spokes = 16;
            let base_r = min_dim * (0.16 + tl.enter_eased() * 0.12 + pulse * 0.07);
            for si in 0..spokes {
                let a = si as f64 * (2.0 * PI / spokes as f64) + clock * 0.18;
                let p0 = Point::new(center.x + a.cos() * base_r * 0.45, center.y + a.sin() * base_r * 0.45);
                let p1 = Point::new(center.x + a.cos() * base_r * 1.4, center.y + a.sin() * base_r * 1.4);
                draw.push(ScenePrimitive::Line {
                    a: p0,
                    b: p1,
                    color: accent.with_opacity(0.32 * tl.presence_opacity()),
                    width: 2.0,
                    z: 0.8,
                });
            }
            for (wi, pos, _ww, _ri, _rc) in layout {
                let is_cur = active_idx == Some(wi);
                let sc = (0.72 + tl.enter_back() * 0.28 + if is_cur { 0.16 + pulse * 0.12 } else { 0.0 }).max(0.1);
                draw.push(ScenePrimitive::Text {
                    text: display_cased(&line.words[wi].text, true),
                    center: pos,
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: TextWeight::Black,
                    color: if is_cur { Color::WHITE } else { text_primary },
                    shadow_color: Some(accent.with_opacity(0.55)),
                    shadow_radius: 16.0,
                    shadow_y: 0.0,
                    scale_x: sc as f32,
                    scale_y: sc as f32,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: 0.0,
                    tracking: 0.4,
                    opacity: tl.presence_opacity() as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.5,
                });
            }
        }
        AnimationPresetID::TypewriterReveal => {
            let full = line_words_text(line);
            let prog = if stage.is_plain { 1.0 } else { clamp01(tl.raw_progress() * 1.25) };
            let chars: Vec<char> = full.chars().collect();
            let shown = ((chars.len() as f64) * prog).round() as usize;
            let caret = if ((clock * 3.0) as i64) % 2 == 0 { "▌" } else { " " };
            let mut visible: String = chars.into_iter().take(shown).collect();
            if !stage.is_plain {
                visible.push_str(caret);
            }
            draw.push(ScenePrimitive::Text {
                text: visible,
                center,
                font_size: (base_font * 0.86) as f32,
                font_role: MotionFontRole::Mono,
                weight: TextWeight::Medium,
                color: text_primary,
                shadow_color: Some(accent.with_opacity(0.28)),
                shadow_radius: 10.0,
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
        }
        AnimationPresetID::LetterSqueeze => {
            let e = tl.enter_eased();
            let spread = 1.0 + (1.0 - e) * 0.85 * motion_amp;
            for (wi, pos, _ww, _ri, _rc) in layout {
                let is_cur = active_idx == Some(wi);
                let px = center.x + (pos.x - center.x) * spread;
                draw.push(ScenePrimitive::Text {
                    text: line.words[wi].text.clone(),
                    center: Point::new(px, pos.y),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: if is_cur { TextWeight::Heavy } else { TextWeight::Semibold },
                    color: if is_cur { accent } else { text_primary },
                    shadow_color: None,
                    shadow_radius: 0.0,
                    shadow_y: 0.0,
                    scale_x: (0.78 + e * 0.22) as f32,
                    scale_y: (1.28 - e * 0.28) as f32,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: ((1.0 - e) * 6.0) as f32,
                    tracking: ((1.0 - e) * 14.0) as f32,
                    opacity: (e * tl.presence_opacity()) as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        AnimationPresetID::EchoTrail => {
            let echoes = if rm { 1 } else { 4 };
            for ei in (1..=echoes).rev() {
                let frac = ei as f64 / echoes as f64;
                let off_x = -ei as f64 * 16.0 * motion_amp * (clock * 1.1).cos();
                let off_y = ei as f64 * 10.0 * motion_amp;
                let echo_col = accent.blend(secondary, frac as f32).with_opacity((1.0 - frac) * 0.42 * tl.presence_opacity());
                draw.push(ScenePrimitive::Text {
                    text: line_words_text(line),
                    center: Point::new(center.x + off_x, center.y + off_y),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: TextWeight::Bold,
                    color: echo_col,
                    shadow_color: None,
                    shadow_radius: 0.0,
                    shadow_y: 0.0,
                    scale_x: (1.0 - frac * 0.12) as f32,
                    scale_y: (1.0 - frac * 0.12) as f32,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: (frac * 5.0) as f32,
                    tracking: 0.0,
                    opacity: ((1.0 - frac) * 0.55) as f32,
                    pill_bg: None,
                    underline: None,
                    z: 1.0 - frac as f32 * 0.5,
                });
            }
            for (wi, pos, _ww, _ri, _rc) in layout {
                let is_cur = active_idx == Some(wi);
                draw.push(ScenePrimitive::Text {
                    text: line.words[wi].text.clone(),
                    center: pos,
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: if is_cur { TextWeight::Black } else { TextWeight::Bold },
                    color: if is_cur { Color::WHITE } else { text_primary },
                    shadow_color: Some(accent.with_opacity(0.35)),
                    shadow_radius: 12.0,
                    shadow_y: 2.0,
                    scale_x: 1.0,
                    scale_y: 1.0,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: 0.0,
                    tracking: 0.0,
                    opacity: tl.presence_opacity() as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.5,
                });
            }
        }
    }
}
