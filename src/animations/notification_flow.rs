use crate::animations::choreography::{RenderLine, RenderStageData};
use crate::animations::primitives::{MotionEasing, MotionFontRole};
use crate::animations::rendering::{DrawList, ScenePrimitive, TextWeight};
use crate::utils::color::Color;
use crate::utils::math::{clamp01, Point, Rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NotificationBackgroundStyle {
    AmbientViolet,
    ArtworkGlow,
    OriginalArtwork,
}

impl NotificationBackgroundStyle {
    pub const ALL: [Self; 3] = [
        Self::AmbientViolet,
        Self::ArtworkGlow,
        Self::OriginalArtwork,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::AmbientViolet => "Ambient Violet",
            Self::ArtworkGlow => "Artwork Glow",
            Self::OriginalArtwork => "Original Artwork",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NotificationFlowSettings {
    pub show_five_cards: bool,
    pub background_style: NotificationBackgroundStyle,
    pub card_corner_radius: f64,
    pub card_opacity: f64,
    pub glow_intensity: f64,
    pub word_illumination: bool,
    pub music_reactive_bounce: bool,
    pub font_scale: f64,
}

impl Default for NotificationFlowSettings {
    fn default() -> Self {
        Self {
            show_five_cards: true,
            background_style: NotificationBackgroundStyle::AmbientViolet,
            card_corner_radius: 26.0,
            card_opacity: 0.78,
            glow_intensity: 0.85,
            word_illumination: true,
            music_reactive_bounce: true,
            font_scale: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NotificationCardTheme {
    pub top: Color,
    pub bottom: Color,
    pub accent: Color,
    pub rim: Color,
    pub tint: Color,
}

pub fn artwork_color_theme(
    accent: Color,
    secondary: Color,
    style: NotificationBackgroundStyle,
) -> NotificationCardTheme {
    match style {
        NotificationBackgroundStyle::AmbientViolet => NotificationCardTheme {
            top: Color::rgb(0.11, 0.08, 0.22),
            bottom: Color::rgb(0.05, 0.04, 0.11),
            accent: accent.blend(Color::rgb(0.68, 0.52, 0.98), 0.55),
            rim: Color::rgb(0.84, 0.78, 1.0),
            tint: Color::rgba(0.18, 0.15, 0.30, 0.56),
        },
        NotificationBackgroundStyle::ArtworkGlow => NotificationCardTheme {
            top: accent.blend(Color::BLACK, 0.76),
            bottom: secondary.blend(Color::BLACK, 0.86),
            accent,
            rim: accent.blend(Color::WHITE, 0.52),
            tint: accent.blend(Color::rgb(0.10, 0.10, 0.14), 0.74).with_opacity(0.62),
        },
        NotificationBackgroundStyle::OriginalArtwork => NotificationCardTheme {
            top: Color::rgba(0.06, 0.06, 0.08, 0.18),
            bottom: Color::rgba(0.04, 0.04, 0.06, 0.32),
            accent,
            rim: Color::WHITE,
            tint: Color::rgba(0.09, 0.09, 0.12, 0.50),
        },
    }
}

#[derive(Clone, Debug)]
pub struct NotificationStackSlot<'a> {
    pub relative_offset: isize,
    pub line: &'a RenderLine,
    pub is_current: bool,
}

pub struct NotificationStackManager;

impl NotificationStackManager {
    pub fn visible_slots<'a>(
        lines: &'a [RenderLine],
        current_index: usize,
        show_five_cards: bool,
    ) -> Vec<NotificationStackSlot<'a>> {
        if lines.is_empty() {
            return Vec::new();
        }
        let radius: isize = if show_five_cards { 2 } else { 1 };
        let mut slots = Vec::with_capacity((radius * 2 + 1) as usize);
        for offset in -radius..=radius {
            let idx = current_index as isize + offset;
            if idx >= 0 && (idx as usize) < lines.len() {
                slots.push(NotificationStackSlot {
                    relative_offset: offset,
                    line: &lines[idx as usize],
                    is_current: offset == 0,
                });
            }
        }
        slots
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CardTransformMetrics {
    pub y_offset: f64,
    pub scale: f64,
    pub opacity: f64,
    pub blur_radius: f64,
    pub tilt_deg: f64,
}

pub struct CardTransitionEngine;

impl CardTransitionEngine {
    pub fn metrics(offset: isize, line_enter: f64, stage_h: f64) -> CardTransformMetrics {
        let abs_o = offset.abs() as f64;
        let eased = MotionEasing::ease_out_quint(line_enter);
        let slide_in = (1.0 - eased) * stage_h * 0.06;
        let spacing = stage_h * 0.155;
        let y_offset = offset as f64 * spacing + slide_in;
        let scale = match offset.abs() {
            0 => 1.0,
            1 => 0.90,
            _ => 0.80,
        };
        let opacity = match offset.abs() {
            0 => 1.0,
            1 => 0.62,
            _ => 0.34,
        };
        let blur_radius = abs_o * 1.4;
        let tilt_deg = offset as f64 * -1.1;
        CardTransformMetrics {
            y_offset,
            scale,
            opacity,
            blur_radius,
            tilt_deg,
        }
    }
}

pub struct MusicReactiveCardEngine;

impl MusicReactiveCardEngine {
    pub fn bounce_scale(beat_pulse: f64, bass: f32, enabled: bool) -> f64 {
        if !enabled {
            return 1.0;
        }
        1.0 + (beat_pulse * 0.032 + bass as f64 * 0.025).clamp(0.0, 0.075)
    }

    pub fn rim_boost(beat_pulse: f64, glow_intensity: f64) -> f64 {
        (0.28 + beat_pulse * 0.55) * glow_intensity.clamp(0.0, 2.0)
    }
}

pub fn build_notification_flow_scene(
    stage: &RenderStageData,
    settings: &NotificationFlowSettings,
    beat_pulse: f64,
    bass_energy: f32,
    reduced_motion: bool,
    draw: &mut DrawList,
) {
    let w = stage.size.width.max(200.0);
    let h = stage.size.height.max(160.0);
    let center = Point::new(w * 0.5, h * 0.5);
    let theme = artwork_color_theme(stage.accent, stage.secondary, settings.background_style);

    if settings.background_style != NotificationBackgroundStyle::OriginalArtwork {
        draw.push(ScenePrimitive::RadialGlow {
            center: Point::new(w * 0.28 + (stage.clock * 0.22).sin() * 40.0, h * 0.36),
            radius: w.min(h) * 0.62,
            inner: theme.accent.with_opacity(0.28),
            outer: Color::CLEAR,
            z: -3.0,
        });
        draw.push(ScenePrimitive::RadialGlow {
            center: Point::new(w * 0.72, h * 0.66),
            radius: w.min(h) * 0.52,
            inner: theme.top.blend(theme.accent, 0.32).with_opacity(0.32),
            outer: Color::CLEAR,
            z: -2.8,
        });
    }

    let Some(cur_idx) = stage.current_line_index() else {
        return;
    };
    let cur_line = &stage.lines[cur_idx];
    let enter = if stage.is_plain || reduced_motion {
        1.0
    } else {
        clamp01((stage.position - cur_line.start) / 0.36)
    };
    let slots = NotificationStackManager::visible_slots(
        &stage.lines,
        cur_idx,
        settings.show_five_cards,
    );
    let bounce = if reduced_motion {
        1.0
    } else {
        MusicReactiveCardEngine::bounce_scale(beat_pulse, bass_energy, settings.music_reactive_bounce)
    };
    let rim_boost = if reduced_motion {
        0.22
    } else {
        MusicReactiveCardEngine::rim_boost(beat_pulse, settings.glow_intensity)
    };
    let card_w = (w * 0.72).clamp(280.0, 820.0);
    let base_card_h = (h * 0.135).clamp(72.0, 132.0);
    let font_base = (stage.font_size * 0.56 * settings.font_scale * stage.text_scale).clamp(16.0, 42.0);

    for slot in slots {
        let m = CardTransitionEngine::metrics(slot.relative_offset, enter, h);
        let sc = m.scale * if slot.is_current { bounce } else { 1.0 };
        let cw = card_w * sc;
        let ch = base_card_h * sc * if slot.is_current { 1.06 } else { 0.94 };
        let cy = center.y + m.y_offset;
        let rect = Rect::new(center.x - cw * 0.5, cy - ch * 0.5, cw, ch);
        let z_base = 2.0 - slot.relative_offset.abs() as f32 * 0.45;
        let card_op = (m.opacity * settings.card_opacity).clamp(0.12, 1.0) as f32;

        draw.push(ScenePrimitive::GlassCard {
            rect,
            corner_radius: (settings.card_corner_radius * sc) as f32,
            tint: theme.tint,
            accent: theme.accent,
            border_intensity: if slot.is_current { 0.92 } else { 0.42 },
            glow_intensity: if slot.is_current {
                settings.glow_intensity as f32
            } else {
                (settings.glow_intensity * 0.25) as f32
            },
            is_current: slot.is_current,
            rim_boost: if slot.is_current { rim_boost as f32 } else { 0.15 },
            tilt_deg: if reduced_motion { 0.0 } else { m.tilt_deg as f32 },
            opacity: card_op,
            z: z_base,
        });

        let text_color = if slot.is_current {
            Color::WHITE
        } else {
            Color::WHITE.with_opacity(0.72)
        };
        let font_sz = (font_base * sc * if slot.is_current { 1.12 } else { 0.88 }) as f32;
        if slot.is_current && settings.word_illumination && !stage.is_plain && !slot.line.words.is_empty() {
            let ws = &slot.line.words;
            let approx_w: Vec<f64> = ws
                .iter()
                .map(|wd| wd.text.chars().count().max(1) as f64 * font_sz as f64 * 0.54)
                .collect();
            let sp = font_sz as f64 * 0.30;
            let total_w = approx_w.iter().sum::<f64>() + sp * ws.len().saturating_sub(1) as f64;
            if total_w <= cw * 0.90 {
                let mut x = center.x - total_w * 0.5;
                for (wi, wd) in ws.iter().enumerate() {
                    let ww = approx_w[wi];
                    let active = wd.start <= stage.position + 0.04
                        && stage.position <= wd.end.unwrap_or(wd.start + 0.5) + 0.08;
                    let past = wd.start <= stage.position + 0.04;
                    draw.push(ScenePrimitive::Text {
                        text: wd.text.clone(),
                        center: Point::new(x + ww * 0.5, cy),
                        font_size: font_sz,
                        font_role: MotionFontRole::Rounded,
                        weight: if active { TextWeight::Black } else { TextWeight::Semibold },
                        color: if active {
                            Color::WHITE
                        } else if past {
                            theme.rim
                        } else {
                            Color::WHITE.with_opacity(0.45)
                        },
                        shadow_color: if active {
                            Some(theme.accent.with_opacity(0.72))
                        } else {
                            None
                        },
                        shadow_radius: if active { 14.0 } else { 0.0 },
                        shadow_y: 0.0,
                        scale_x: if active { 1.07 } else { 1.0 },
                        scale_y: if active { 1.07 } else { 1.0 },
                        rotation_deg: 0.0,
                        tilt_x_deg: 0.0,
                        tilt_y_deg: 0.0,
                        blur_radius: 0.0,
                        tracking: 0.0,
                        opacity: m.opacity as f32,
                        pill_bg: None,
                        underline: None,
                        z: z_base + 0.1,
                    });
                    x += ww + sp;
                }
                continue;
            }
        }

        draw.push(ScenePrimitive::Text {
            text: slot.line.text.clone(),
            center: Point::new(center.x, cy),
            font_size: font_sz,
            font_role: MotionFontRole::Rounded,
            weight: if slot.is_current {
                TextWeight::Bold
            } else {
                TextWeight::Medium
            },
            color: text_color,
            shadow_color: if slot.is_current {
                Some(theme.accent.with_opacity(0.4))
            } else {
                None
            },
            shadow_radius: if slot.is_current { 12.0 } else { 0.0 },
            shadow_y: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation_deg: 0.0,
            tilt_x_deg: 0.0,
            tilt_y_deg: 0.0,
            blur_radius: m.blur_radius as f32,
            tracking: 0.0,
            opacity: m.opacity as f32,
            pill_bg: None,
            underline: None,
            z: z_base + 0.1,
        });
    }
}
