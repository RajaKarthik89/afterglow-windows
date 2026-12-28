use std::f64::consts::PI;

use crate::animations::choreography::{word_icon_glyph, RenderStageData};
use crate::animations::primitives::{fit_font_size, MotionEasing, MotionFontRole};
use crate::animations::rendering::{DrawList, ScenePrimitive, TextWeight};
use crate::utils::color::Color;
use crate::utils::math::{clamp01, constellation_kick, landing_kick, seeded, stable_seed, star_points, Point, Rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AnimationEngineKind {
    Motion30,
    Presets,
    Kinetic,
    Flow,
    Cinema,
    Float,
    Pulse,
    Minimal,
}

impl AnimationEngineKind {
    pub const ALL: [Self; 8] = [
        Self::Motion30,
        Self::Presets,
        Self::Kinetic,
        Self::Flow,
        Self::Cinema,
        Self::Float,
        Self::Pulse,
        Self::Minimal,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Motion30 => "Motion 30",
            Self::Presets => "Presets",
            Self::Kinetic => "Kinetic",
            Self::Flow => "Flow",
            Self::Cinema => "Cinema",
            Self::Float => "Float",
            Self::Pulse => "Pulse",
            Self::Minimal => "Minimal",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum StyleGroup {
    KineticType,
    MotionScenes,
    Magnetic,
    NativeScenes,
}

impl StyleGroup {
    pub const ALL: [Self; 4] = [
        Self::KineticType,
        Self::MotionScenes,
        Self::Magnetic,
        Self::NativeScenes,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::KineticType => "Kinetic type",
            Self::MotionScenes => "Motion scenes",
            Self::Magnetic => "Magnetic",
            Self::NativeScenes => "Native scenes",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum StyleID {
    Ship,
    Fisheye,
    Visual,
    FisheyeVisual,
    Wall,
    Butter,
    SlotMachine,
    Silk,
    Codestyle,
    CodestyleVisual,
    Branches,
    Web,
    Constellation,
    Record,
    MagneticRose,
    NativeDesign,
    Money,
    Map,
    Notifications,
}

impl StyleID {
    pub const ALL: [Self; 19] = [
        Self::Ship,
        Self::Fisheye,
        Self::Visual,
        Self::FisheyeVisual,
        Self::Wall,
        Self::Butter,
        Self::SlotMachine,
        Self::Silk,
        Self::Codestyle,
        Self::CodestyleVisual,
        Self::Branches,
        Self::Web,
        Self::Constellation,
        Self::Record,
        Self::MagneticRose,
        Self::NativeDesign,
        Self::Money,
        Self::Map,
        Self::Notifications,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Ship => "Ship",
            Self::Fisheye => "Fisheye",
            Self::Visual => "Visual",
            Self::FisheyeVisual => "Fisheye Visual",
            Self::Wall => "Wall",
            Self::Butter => "Butter",
            Self::SlotMachine => "Slot Machine",
            Self::Silk => "Silk",
            Self::Codestyle => "Codestyle",
            Self::CodestyleVisual => "Codestyle Visual",
            Self::Branches => "Branches",
            Self::Web => "Web",
            Self::Constellation => "Constellation",
            Self::Record => "Record",
            Self::MagneticRose => "Magnetic Rose",
            Self::NativeDesign => "Native Design",
            Self::Money => "Native Design Money",
            Self::Map => "Native Design Map",
            Self::Notifications => "Native Design Notifications",
        }
    }

    pub fn group(self) -> StyleGroup {
        match self {
            Self::Ship
            | Self::Fisheye
            | Self::Visual
            | Self::FisheyeVisual
            | Self::Wall
            | Self::Butter
            | Self::SlotMachine
            | Self::Silk => StyleGroup::KineticType,
            Self::Codestyle
            | Self::CodestyleVisual
            | Self::Branches
            | Self::Web
            | Self::Constellation => StyleGroup::MotionScenes,
            Self::Record | Self::MagneticRose => StyleGroup::Magnetic,
            Self::NativeDesign | Self::Money | Self::Map | Self::Notifications => {
                StyleGroup::NativeScenes
            }
        }
    }

    pub fn cycle(self, delta: isize) -> Self {
        let idx = Self::ALL.iter().position(|&x| x == self).unwrap_or(0) as isize;
        let len = Self::ALL.len() as isize;
        Self::ALL[((idx + delta).rem_euclid(len)) as usize]
    }
}

pub fn build_classic_style_scene(style: StyleID, stage: &RenderStageData, draw: &mut DrawList) {
    let w = stage.size.width.max(120.0);
    let h = stage.size.height.max(120.0);
    let min_dim = w.min(h);
    let center = Point::new(w * 0.5, h * 0.5);
    let Some(line) = stage.current_line() else {
        return;
    };
    let font_sz = fit_font_size(
        (stage.font_size * stage.text_scale).clamp(24.0, min_dim * 0.12),
        &line.words,
        w * 0.80,
        h * 0.60,
        0.58,
        1.30,
    );
    let clock = stage.clock;
    let seed = stable_seed(&format!("{}:{}", style.label(), line.index));
    let words = &line.words;
    let act_idx = if stage.is_plain {
        None
    } else {
        words.iter().rposition(|wd| wd.start <= stage.position + 0.04)
    };

    match style {
        StyleID::Ship => {
            let bob = (clock * 1.4).sin() * 14.0;
            let tilt = (clock * 0.9).cos() * 4.2;
            draw.push(ScenePrimitive::Polyline {
                points: (0..22)
                    .map(|k| {
                        let t = k as f64 / 21.0;
                        Point::new(t * w, h * 0.66 + (t * 8.0 + clock * 1.8).sin() * 16.0)
                    })
                    .collect(),
                color: stage.accent.with_opacity(0.45),
                width: 2.2,
                closed: false,
                z: 0.7,
            });
            draw.push(ScenePrimitive::Text {
                text: line.text.clone(),
                center: Point::new(center.x, center.y - 16.0 + bob),
                font_size: font_sz as f32,
                font_role: MotionFontRole::Editorial,
                weight: TextWeight::Bold,
                color: stage.text,
                shadow_color: Some(stage.accent.with_opacity(0.32)),
                shadow_radius: 12.0,
                shadow_y: 4.0,
                scale_x: 1.0,
                scale_y: 1.0,
                rotation_deg: tilt as f32,
                tilt_x_deg: 0.0,
                tilt_y_deg: 0.0,
                blur_radius: 0.0,
                tracking: 0.0,
                opacity: 1.0,
                pill_bg: None,
                underline: None,
                z: 2.0,
            });
        }
        StyleID::Fisheye | StyleID::FisheyeVisual => {
            let count = words.len().max(1);
            let active = act_idx.unwrap_or(count / 2) as f64;
            for (wi, wd) in words.iter().enumerate() {
                let d = wi as f64 - active;
                let lens = (1.0 / (1.0 + d * d * 0.28)).clamp(0.45, 1.35);
                let x = center.x + d * font_sz * 1.45 * lens;
                draw.push(ScenePrimitive::Text {
                    text: wd.text.clone(),
                    center: Point::new(x, center.y + d.abs() * d.abs() * 3.0),
                    font_size: (font_sz * lens * 1.15) as f32,
                    font_role: MotionFontRole::Display,
                    weight: if wi == active as usize { TextWeight::Black } else { TextWeight::Medium },
                    color: if wi == active as usize { stage.accent } else { stage.text },
                    shadow_color: None,
                    shadow_radius: 0.0,
                    shadow_y: 0.0,
                    scale_x: 1.0,
                    scale_y: 1.0,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: ((1.0 - lens.min(1.0)) * 5.0) as f32,
                    tracking: 0.0,
                    opacity: lens.min(1.0) as f32,
                    pill_bg: None,
                    underline: None,
                    z: lens as f32,
                });
                if style == StyleID::FisheyeVisual {
                    if let Some(icon) = word_icon_glyph(&wd.text) {
                        draw.push(ScenePrimitive::Text {
                            text: icon.to_string(),
                            center: Point::new(x, center.y - font_sz * lens * 0.85),
                            font_size: (font_sz * 0.65) as f32,
                            font_role: MotionFontRole::Display,
                            weight: TextWeight::Bold,
                            color: stage.accent,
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
                            opacity: 0.85,
                            pill_bg: None,
                            underline: None,
                            z: 2.5,
                        });
                    }
                }
            }
        }
        StyleID::Visual => {
            for (wi, wd) in words.iter().enumerate() {
                if let Some(icon) = word_icon_glyph(&wd.text) {
                    let ang = wi as f64 * 1.15 + clock * 0.4;
                    let ix = center.x + ang.cos() * min_dim * 0.30;
                    let iy = center.y + ang.sin() * min_dim * 0.18;
                    draw.push(ScenePrimitive::Text {
                        text: icon.to_string(),
                        center: Point::new(ix, iy),
                        font_size: (font_sz * 0.85) as f32,
                        font_role: MotionFontRole::Display,
                        weight: TextWeight::Bold,
                        color: stage.accent.with_opacity(0.68),
                        shadow_color: Some(stage.accent.with_opacity(0.45)),
                        shadow_radius: 14.0,
                        shadow_y: 0.0,
                        scale_x: 1.0,
                        scale_y: 1.0,
                        rotation_deg: (clock * 14.0).sin() as f32 * 8.0,
                        tilt_x_deg: 0.0,
                        tilt_y_deg: 0.0,
                        blur_radius: 0.0,
                        tracking: 0.0,
                        opacity: 0.85,
                        pill_bg: None,
                        underline: None,
                        z: 1.2,
                    });
                }
            }
            emit_simple_active_line(stage, font_sz, MotionFontRole::Display, TextWeight::Bold, draw);
        }
        StyleID::Wall => {
            let rows = 5;
            for r in 0..rows {
                let y = (r as f64 + 0.5) * (h / rows as f64);
                let dir = if r % 2 == 0 { 1.0 } else { -1.0 };
                let x = center.x + ((clock * 46.0 * dir) % (w * 0.45)) - w * 0.22 * dir;
                let is_mid = r == rows / 2;
                draw.push(ScenePrimitive::Text {
                    text: line.text.clone(),
                    center: Point::new(x, y),
                    font_size: (font_sz * if is_mid { 1.05 } else { 0.65 }) as f32,
                    font_role: MotionFontRole::Display,
                    weight: if is_mid { TextWeight::Black } else { TextWeight::Medium },
                    color: if is_mid { stage.accent } else { stage.text.with_opacity(0.24) },
                    shadow_color: None,
                    shadow_radius: 0.0,
                    shadow_y: 0.0,
                    scale_x: 1.0,
                    scale_y: 1.0,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: if is_mid { 0.0 } else { 1.5 },
                    tracking: 0.0,
                    opacity: if is_mid { 1.0 } else { 0.45 },
                    pill_bg: None,
                    underline: None,
                    z: if is_mid { 2.0 } else { 0.8 },
                });
            }
        }
        StyleID::Butter => {
            let sway = (clock * 0.9).sin() * 20.0;
            draw.push(ScenePrimitive::RadialGlow {
                center: Point::new(center.x + sway, center.y),
                radius: min_dim * 0.46,
                inner: Color::rgb(0.98, 0.84, 0.48).with_opacity(0.24),
                outer: Color::CLEAR,
                z: 0.5,
            });
            draw.push(ScenePrimitive::Text {
                text: line.text.clone(),
                center: Point::new(center.x + sway * 0.25, center.y + (clock * 1.1).cos() * 6.0),
                font_size: font_sz as f32,
                font_role: MotionFontRole::Rounded,
                weight: TextWeight::Semibold,
                color: Color::rgb(1.0, 0.95, 0.80),
                shadow_color: Some(Color::rgb(0.96, 0.72, 0.28).with_opacity(0.45)),
                shadow_radius: 18.0,
                shadow_y: 4.0,
                scale_x: 1.0,
                scale_y: 1.0,
                rotation_deg: 0.0,
                tilt_x_deg: 0.0,
                tilt_y_deg: 0.0,
                blur_radius: 0.0,
                tracking: 0.4,
                opacity: 1.0,
                pill_bg: None,
                underline: None,
                z: 2.0,
            });
        }
        StyleID::SlotMachine => {
            let slot_w = (w * 0.76).min(780.0);
            let slot_h = font_sz * 1.8;
            draw.push(ScenePrimitive::Rect {
                rect: Rect::new(center.x - slot_w * 0.5, center.y - slot_h * 0.5, slot_w, slot_h),
                color: Color::BLACK.with_opacity(0.32),
                corner_radius: 16.0,
                stroke: Some((stage.accent.with_opacity(0.55), 2.0)),
                rotation_deg: 0.0,
                z: 1.0,
            });
            let age = (stage.position - line.start).max(0.0);
            let spin = (1.0 - MotionEasing::ease_out_expo(age / 0.42)) * slot_h * 0.9;
            draw.push(ScenePrimitive::Text {
                text: line.text.clone(),
                center: Point::new(center.x, center.y + spin),
                font_size: (font_sz * 0.92) as f32,
                font_role: MotionFontRole::Mono,
                weight: TextWeight::Bold,
                color: stage.text,
                shadow_color: None,
                shadow_radius: 0.0,
                shadow_y: 0.0,
                scale_x: 1.0,
                scale_y: 1.0,
                rotation_deg: 0.0,
                tilt_x_deg: 0.0,
                tilt_y_deg: 0.0,
                blur_radius: (spin * 0.25) as f32,
                tracking: 0.5,
                opacity: 1.0,
                pill_bg: None,
                underline: None,
                z: 2.0,
            });
        }
        StyleID::Silk => {
            for r in 0..3 {
                let pts: Vec<Point> = (0..24)
                    .map(|k| {
                        let t = k as f64 / 23.0;
                        let y = center.y + (r as f64 - 1.0) * 44.0 + (t * 6.0 + clock * (0.9 + r as f64 * 0.2)).sin() * 28.0;
                        Point::new(t * w, y)
                    })
                    .collect();
                draw.push(ScenePrimitive::Polyline {
                    points: pts,
                    color: stage.accent.with_opacity(0.24 - r as f64 * 0.05),
                    width: 4.0,
                    closed: false,
                    z: 0.7,
                });
            }
            emit_simple_active_line(stage, font_sz, MotionFontRole::Editorial, TextWeight::Light, draw);
        }
        StyleID::Codestyle | StyleID::CodestyleVisual => {
            let panel = Rect::new(w * 0.10, h * 0.22, w * 0.80, h * 0.56);
            draw.push(ScenePrimitive::Rect {
                rect: panel,
                color: Color::rgba(0.05, 0.06, 0.08, 0.78),
                corner_radius: 12.0,
                stroke: Some((stage.accent.with_opacity(0.38), 1.4)),
                rotation_deg: 0.0,
                z: 0.8,
            });
            for (di, dc) in [Color::RED, Color::ORANGE, Color::GREEN].iter().enumerate() {
                draw.push(ScenePrimitive::Circle {
                    center: Point::new(panel.x + 22.0 + di as f64 * 18.0, panel.y + 18.0),
                    radius: 5.0,
                    fill: Some(*dc),
                    stroke: None,
                    z: 1.0,
                });
            }
            draw.push(ScenePrimitive::Text {
                text: format!("{:02} | lyric(\"{}\");", line.index + 1, line.text),
                center: Point::new(center.x, center.y + 8.0),
                font_size: (font_sz * 0.62).max(14.0) as f32,
                font_role: MotionFontRole::Mono,
                weight: TextWeight::Medium,
                color: Color::rgb(0.68, 0.94, 0.76),
                shadow_color: None,
                shadow_radius: 0.0,
                shadow_y: 0.0,
                scale_x: 1.0,
                scale_y: 1.0,
                rotation_deg: 0.0,
                tilt_x_deg: 0.0,
                tilt_y_deg: 0.0,
                blur_radius: 0.0,
                tracking: 0.4,
                opacity: 1.0,
                pill_bg: None,
                underline: None,
                z: 2.0,
            });
        }
        StyleID::Branches => {
            let root = Point::new(w * 0.14, h * 0.5);
            for (wi, wd) in words.iter().enumerate() {
                let frac = (wi as f64 + 1.0) / words.len().max(1) as f64;
                let tx = w * (0.24 + frac * 0.62);
                let ty = h * (0.5 + (seeded(seed, wi as i64) - 0.5) * 0.44);
                let is_cur = act_idx == Some(wi);
                draw.push(ScenePrimitive::Line {
                    a: root,
                    b: Point::new(tx, ty),
                    color: stage.accent.with_opacity(if is_cur { 0.85 } else { 0.34 }),
                    width: if is_cur { 2.6 } else { 1.3 },
                    z: 1.0,
                });
                draw.push(ScenePrimitive::Text {
                    text: wd.text.clone(),
                    center: Point::new(tx, ty),
                    font_size: (font_sz * if is_cur { 0.92 } else { 0.64 }) as f32,
                    font_role: MotionFontRole::Editorial,
                    weight: if is_cur { TextWeight::Bold } else { TextWeight::Regular },
                    color: if is_cur { stage.accent } else { stage.text },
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
                    opacity: 1.0,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        StyleID::Web => {
            let nodes: Vec<Point> = words
                .iter()
                .enumerate()
                .map(|(i, _)| {
                    let a = i as f64 * (2.0 * PI / words.len().max(1) as f64) + clock * 0.16;
                    Point::new(center.x + a.cos() * min_dim * 0.32, center.y + a.sin() * min_dim * 0.24)
                })
                .collect();
            for i in 0..nodes.len() {
                for j in (i + 1)..nodes.len() {
                    draw.push(ScenePrimitive::Line {
                        a: nodes[i],
                        b: nodes[j],
                        color: stage.accent.with_opacity(0.24),
                        width: 1.0,
                        z: 0.8,
                    });
                }
                let is_cur = act_idx == Some(i);
                draw.push(ScenePrimitive::Text {
                    text: words[i].text.clone(),
                    center: nodes[i],
                    font_size: (font_sz * if is_cur { 0.88 } else { 0.62 }) as f32,
                    font_role: MotionFontRole::Mono,
                    weight: if is_cur { TextWeight::Bold } else { TextWeight::Medium },
                    color: if is_cur { stage.accent } else { stage.text },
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
                    opacity: 1.0,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        StyleID::Constellation => {
            let mut prev_pt: Option<Point> = None;
            for (wi, wd) in words.iter().enumerate() {
                let x = w * (0.14 + (wi as f64 / words.len().max(1) as f64) * 0.72);
                let y = h * (0.5 + (seeded(seed, wi as i64) - 0.5) * 0.34);
                let pt = Point::new(x, y);
                let age = (stage.position - wd.start).max(0.0);
                let kick = constellation_kick(age);
                if let Some(p0) = prev_pt {
                    draw.push(ScenePrimitive::Line {
                        a: p0,
                        b: pt,
                        color: stage.accent.with_opacity(0.45),
                        width: 1.2,
                        z: 0.9,
                    });
                }
                prev_pt = Some(pt);
                let pts = star_points(pt, (8.0 + kick.abs() * 8.0).max(4.0), clock * 0.6);
                draw.push(ScenePrimitive::Polygon {
                    points: pts,
                    fill: Some(stage.accent.with_opacity(0.82)),
                    stroke: None,
                    z: 1.4,
                });
                draw.push(ScenePrimitive::Text {
                    text: wd.text.clone(),
                    center: Point::new(pt.x, pt.y + 24.0),
                    font_size: (font_sz * 0.68) as f32,
                    font_role: MotionFontRole::Editorial,
                    weight: if act_idx == Some(wi) { TextWeight::Bold } else { TextWeight::Regular },
                    color: if act_idx == Some(wi) { Color::WHITE } else { stage.text },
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
                    opacity: 1.0,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        StyleID::Record => {
            let r = min_dim * 0.28;
            draw.push(ScenePrimitive::Circle {
                center: Point::new(w * 0.30, center.y),
                radius: r,
                fill: Some(Color::rgb(0.08, 0.08, 0.09)),
                stroke: Some((stage.accent.with_opacity(0.45), 3.0)),
                z: 0.7,
            });
            for g in 1..5 {
                draw.push(ScenePrimitive::Circle {
                    center: Point::new(w * 0.30, center.y),
                    radius: r * (0.28 + g as f64 * 0.14),
                    fill: None,
                    stroke: Some((Color::gray(0.32).with_opacity(0.4), 1.0)),
                    z: 0.8,
                });
            }
            let arm_ang = clock * 0.3;
            draw.push(ScenePrimitive::Line {
                a: Point::new(w * 0.30 + arm_ang.cos() * r * 0.18, center.y + arm_ang.sin() * r * 0.18),
                b: Point::new(w * 0.30 + arm_ang.cos() * r * 0.90, center.y + arm_ang.sin() * r * 0.90),
                color: stage.accent,
                width: 2.0,
                z: 0.9,
            });
            draw.push(ScenePrimitive::Text {
                text: line.text.clone(),
                center: Point::new(w * 0.66, center.y),
                font_size: (font_sz * 0.82) as f32,
                font_role: MotionFontRole::Editorial,
                weight: TextWeight::Bold,
                color: stage.text,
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
                opacity: 1.0,
                pill_bg: None,
                underline: None,
                z: 2.0,
            });
        }
        StyleID::MagneticRose => {
            let petals = 12;
            for p in 0..petals {
                let a = p as f64 * (2.0 * PI / petals as f64) + clock * 0.32;
                let r = min_dim * (0.20 + 0.09 * (a * 3.0 + clock).sin());
                draw.push(ScenePrimitive::Circle {
                    center: Point::new(center.x + a.cos() * r, center.y + a.sin() * r),
                    radius: min_dim * 0.045,
                    fill: Some(stage.accent.with_opacity(0.16)),
                    stroke: Some((stage.accent.with_opacity(0.45), 1.2)),
                    z: 0.7,
                });
            }
            emit_simple_active_line(stage, font_sz, MotionFontRole::Editorial, TextWeight::Semibold, draw);
        }
        StyleID::NativeDesign | StyleID::Money | StyleID::Map | StyleID::Notifications => {
            let badge = match style {
                StyleID::Money => "Balance · Lyric",
                StyleID::Map => "Route · Lyric",
                StyleID::Notifications => "Now Singing",
                _ => "Afterglow",
            };
            let card = Rect::new(center.x - w * 0.34, center.y - h * 0.14, w * 0.68, h * 0.28);
            draw.push(ScenePrimitive::GlassCard {
                rect: card,
                corner_radius: 22.0,
                tint: Color::rgba(0.12, 0.13, 0.16, 0.76),
                accent: stage.accent,
                border_intensity: 0.8,
                glow_intensity: 0.6,
                is_current: true,
                rim_boost: 0.35,
                tilt_deg: 0.0,
                opacity: 0.96,
                z: 1.0,
            });
            draw.push(ScenePrimitive::Text {
                text: badge.to_string(),
                center: Point::new(center.x, card.y + 26.0),
                font_size: 13.0,
                font_role: MotionFontRole::Rounded,
                weight: TextWeight::Semibold,
                color: stage.accent,
                shadow_color: None,
                shadow_radius: 0.0,
                shadow_y: 0.0,
                scale_x: 1.0,
                scale_y: 1.0,
                rotation_deg: 0.0,
                tilt_x_deg: 0.0,
                tilt_y_deg: 0.0,
                blur_radius: 0.0,
                tracking: 1.2,
                opacity: 0.9,
                pill_bg: None,
                underline: None,
                z: 1.5,
            });
            draw.push(ScenePrimitive::Text {
                text: line.text.clone(),
                center: Point::new(center.x, center.y + 12.0),
                font_size: (font_sz * 0.78).max(16.0) as f32,
                font_role: MotionFontRole::Rounded,
                weight: TextWeight::Bold,
                color: Color::WHITE,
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
                opacity: 1.0,
                pill_bg: None,
                underline: None,
                z: 2.0,
            });
        }
    }
}

fn emit_simple_active_line(
    stage: &RenderStageData,
    font_sz: f64,
    role: MotionFontRole,
    weight: TextWeight,
    draw: &mut DrawList,
) {
    let Some(line) = stage.current_line() else { return };
    draw.push(ScenePrimitive::Text {
        text: line.text.clone(),
        center: Point::new(stage.size.width * 0.5, stage.size.height * 0.5),
        font_size: font_sz as f32,
        font_role: role,
        weight,
        color: stage.text,
        shadow_color: Some(stage.accent.with_opacity(0.32)),
        shadow_radius: 14.0,
        shadow_y: 2.0,
        scale_x: 1.0,
        scale_y: 1.0,
        rotation_deg: 0.0,
        tilt_x_deg: 0.0,
        tilt_y_deg: 0.0,
        blur_radius: 0.0,
        tracking: 0.0,
        opacity: 1.0,
        pill_bg: None,
        underline: None,
        z: 2.0,
    });
}

pub fn build_float_scene(stage: &RenderStageData, draw: &mut DrawList) {
    let Some(line) = stage.current_line() else { return };
    let w = stage.size.width.max(120.0);
    let h = stage.size.height.max(120.0);
    let center = Point::new(w * 0.5, h * 0.5);
    let font_sz = fit_font_size(stage.font_size * stage.text_scale * 0.88, &line.words, w * 0.78, h * 0.55, 0.58, 1.32);
    for (wi, wd) in line.words.iter().enumerate() {
        let active = !stage.is_plain && wd.start <= stage.position + 0.04;
        let drift_y = (stage.clock * 1.15 + wi as f64 * 0.75).sin() * 14.0;
        let spread = (wi as f64 - (line.words.len().saturating_sub(1) as f64) * 0.5) * (font_sz * 1.85);
        let x = (center.x + spread).clamp(w * 0.14, w * 0.86);
        draw.push(ScenePrimitive::Text {
            text: wd.text.clone(),
            center: Point::new(x, center.y + drift_y - if active { 8.0 } else { 0.0 }),
            font_size: font_sz as f32,
            font_role: MotionFontRole::Rounded,
            weight: if active { TextWeight::Bold } else { TextWeight::Medium },
            color: if active { stage.text } else { stage.secondary },
            shadow_color: Some(stage.accent.with_opacity(if active { 0.35 } else { 0.0 })),
            shadow_radius: if active { 14.0 } else { 0.0 },
            shadow_y: 4.0,
            scale_x: if active { 1.06 } else { 0.94 },
            scale_y: if active { 1.06 } else { 0.94 },
            rotation_deg: 0.0,
            tilt_x_deg: 0.0,
            tilt_y_deg: 0.0,
            blur_radius: if active { 0.0 } else { 2.0 },
            tracking: 0.0,
            opacity: if active { 1.0 } else { 0.45 },
            pill_bg: Some(stage.accent.with_opacity(if active { 0.22 } else { 0.06 })),
            underline: None,
            z: if active { 2.2 } else { 1.2 },
        });
    }
}

pub fn build_pulse_scene(stage: &RenderStageData, draw: &mut DrawList) {
    let Some(line) = stage.current_line() else { return };
    let w = stage.size.width.max(120.0);
    let h = stage.size.height.max(120.0);
    let center = Point::new(w * 0.5, h * 0.5);
    let font_sz = fit_font_size(stage.font_size * stage.text_scale, &line.words, w * 0.80, h * 0.60, 0.58, 1.32);
    let age = (stage.position - line.start).max(0.0);
    let kick = landing_kick(age).abs();
    for ri in 0..3 {
        let rr = ((age * 0.65 + ri as f64 * 0.28) % 1.0) * w.min(h) * 0.52;
        draw.push(ScenePrimitive::Circle {
            center,
            radius: rr.max(8.0),
            fill: None,
            stroke: Some((stage.accent.with_opacity((1.0 - rr / (w.min(h) * 0.52)).max(0.0) * 0.55), 2.4)),
            z: 0.9,
        });
    }
    draw.push(ScenePrimitive::Text {
        text: line.text.clone(),
        center,
        font_size: font_sz as f32,
        font_role: MotionFontRole::Display,
        weight: TextWeight::Black,
        color: stage.text,
        shadow_color: Some(stage.accent.with_opacity(0.5)),
        shadow_radius: 20.0,
        shadow_y: 0.0,
        scale_x: (1.0 + kick * 0.14) as f32,
        scale_y: (1.0 + kick * 0.14) as f32,
        rotation_deg: 0.0,
        tilt_x_deg: 0.0,
        tilt_y_deg: 0.0,
        blur_radius: 0.0,
        tracking: 0.0,
        opacity: 1.0,
        pill_bg: None,
        underline: None,
        z: 2.0,
    });
}

pub fn build_minimal_scene(stage: &RenderStageData, draw: &mut DrawList) {
    let Some(cur_idx) = stage.current_line_index() else { return };
    let line = &stage.lines[cur_idx];
    let w = stage.size.width.max(120.0);
    let h = stage.size.height.max(120.0);
    let center = Point::new(w * 0.5, h * 0.48);
    let font_sz = fit_font_size(stage.font_size * stage.text_scale * 0.92, &line.words, w * 0.80, h * 0.48, 0.58, 1.32);
    draw.push(ScenePrimitive::Text {
        text: line.text.clone(),
        center,
        font_size: font_sz as f32,
        font_role: MotionFontRole::Editorial,
        weight: TextWeight::Semibold,
        color: stage.text,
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
        opacity: 1.0,
        pill_bg: None,
        underline: None,
        z: 2.0,
    });
    if let Some(next) = stage.lines.get(cur_idx + 1) {
        draw.push(ScenePrimitive::Text {
            text: next.text.clone(),
            center: Point::new(w * 0.5, h * 0.66),
            font_size: (font_sz * 0.44).max(13.0) as f32,
            font_role: MotionFontRole::Editorial,
            weight: TextWeight::Regular,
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
            opacity: 0.72,
            pill_bg: None,
            underline: None,
            z: 1.5,
        });
    }
    let bar_w = w * 0.48;
    let bar_x = (w - bar_w) * 0.5;
    draw.push(ScenePrimitive::Rect {
        rect: Rect::new(bar_x, h * 0.78, bar_w, 3.0),
        color: stage.secondary.with_opacity(0.28),
        corner_radius: 1.5,
        stroke: None,
        rotation_deg: 0.0,
        z: 1.0,
    });
    draw.push(ScenePrimitive::Rect {
        rect: Rect::new(bar_x, h * 0.78, bar_w * clamp01(stage.progress), 3.0),
        color: stage.accent,
        corner_radius: 1.5,
        stroke: None,
        rotation_deg: 0.0,
        z: 1.1,
    });
}

pub fn build_cinema_scene(stage: &RenderStageData, draw: &mut DrawList) {
    let Some(cur_idx) = stage.current_line_index() else { return };
    let w = stage.size.width.max(120.0);
    let h = stage.size.height.max(120.0);
    let center = Point::new(w * 0.5, h * 0.5);
    let font_sz = (stage.font_size * stage.text_scale * 0.78).clamp(18.0, 56.0);
    for bar_y in [0.0, h * 0.90] {
        draw.push(ScenePrimitive::Rect {
            rect: Rect::new(0.0, bar_y, w, h * 0.10),
            color: Color::BLACK.with_opacity(0.76),
            corner_radius: 0.0,
            stroke: None,
            rotation_deg: 0.0,
            z: 3.0,
        });
    }
    for offset in -2_isize..=2 {
        let idx = cur_idx as isize + offset;
        if idx < 0 || idx as usize >= stage.lines.len() {
            continue;
        }
        let line = &stage.lines[idx as usize];
        let dist = offset.abs() as f64;
        let y = center.y + offset as f64 * (h * 0.13);
        draw.push(ScenePrimitive::Text {
            text: line.text.clone(),
            center: Point::new(center.x, y),
            font_size: (font_sz * (1.0 - dist * 0.16)) as f32,
            font_role: MotionFontRole::Editorial,
            weight: if offset == 0 { TextWeight::Bold } else { TextWeight::Regular },
            color: if offset == 0 { stage.text } else { stage.secondary },
            shadow_color: Some(Color::BLACK.with_opacity(0.65)),
            shadow_radius: 16.0,
            shadow_y: 4.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation_deg: 0.0,
            tilt_x_deg: 0.0,
            tilt_y_deg: 0.0,
            blur_radius: (dist * 2.4) as f32,
            tracking: 0.5,
            opacity: (1.0 - dist * 0.34).max(0.18) as f32,
            pill_bg: None,
            underline: None,
            z: 2.0 - dist as f32 * 0.3,
        });
    }
}

pub fn build_flow_scene(stage: &RenderStageData, draw: &mut DrawList) {
    let Some(cur_idx) = stage.current_line_index() else { return };
    let w = stage.size.width.max(120.0);
    let h = stage.size.height.max(120.0);
    let center = Point::new(w * 0.5, h * 0.5);
    let font_sz = (stage.font_size * stage.text_scale * 0.68).clamp(16.0, 46.0);
    for offset in -3_isize..=3 {
        let idx = cur_idx as isize + offset;
        if idx < 0 || idx as usize >= stage.lines.len() {
            continue;
        }
        let line = &stage.lines[idx as usize];
        let dist = offset.abs() as f64;
        let y = center.y + offset as f64 * (h * 0.105);
        let is_cur = offset == 0;
        draw.push(ScenePrimitive::Text {
            text: line.text.clone(),
            center: Point::new(center.x, y),
            font_size: (font_sz * if is_cur { 1.24 } else { (1.0 - dist * 0.10).max(0.65) }) as f32,
            font_role: MotionFontRole::Rounded,
            weight: if is_cur { TextWeight::Black } else { TextWeight::Medium },
            color: if is_cur { Color::WHITE } else { stage.secondary },
            shadow_color: if is_cur { Some(stage.accent.with_opacity(0.45)) } else { None },
            shadow_radius: if is_cur { 18.0 } else { 0.0 },
            shadow_y: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation_deg: 0.0,
            tilt_x_deg: 0.0,
            tilt_y_deg: 0.0,
            blur_radius: (dist * 1.1) as f32,
            tracking: 0.0,
            opacity: (1.0 - dist * 0.24).max(0.16) as f32,
            pill_bg: None,
            underline: None,
            z: 2.0 - dist as f32 * 0.25,
        });
    }
}
