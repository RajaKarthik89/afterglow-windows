use std::f64::consts::PI;

use crate::animations::choreography::{RenderLine, RenderStageData};
use crate::animations::primitives::{
    fit_font_size, line_words_text, measured_rows, MotionCameraMode, MotionCameraRig,
    MotionEasing, MotionFontRole, MotionMaterialID, MotionPhaseTimeline,
};
use crate::animations::rendering::{DrawList, ScenePrimitive, TextWeight};
use crate::animations::semantic_motion::{
    ArtDirectionProfile, CompositionMode, MotionDirectorDecision, MotionSystemID,
};
use crate::lyrics::models::LyricWord;
use crate::lyrics::multilingual::{display_cased, needs_cluster_safe_animation};
use crate::utils::color::Color;
use crate::utils::math::{clamp01, seeded, stable_seed, Point, Rect};

#[derive(Clone, Debug)]
pub struct MotionSystemContext {
    pub system: MotionSystemID,
    pub secondary_system: Option<MotionSystemID>,
    pub stage: RenderStageData,
    pub material: MotionMaterialID,
    pub camera_mode: MotionCameraMode,
    pub composition: CompositionMode,
    pub profile: ArtDirectionProfile,
    pub speed: f64,
    pub intensity: f64,
    pub depth: f64,
    pub beat_pulse: f64,
    pub spectrum_bands: [f32; 16],
    pub bass_energy: f32,
    pub vocal_energy: f32,
    pub reduced_motion: bool,
    pub director_decision: Option<MotionDirectorDecision>,
}

impl Default for MotionSystemContext {
    fn default() -> Self {
        Self {
            system: MotionSystemID::LiquidTypography,
            secondary_system: None,
            stage: RenderStageData {
                lines: Vec::new(),
                position: 0.0,
                clock: 0.0,
                size: crate::utils::math::Size::new(1280.0, 720.0),
                font_size: 54.0,
                text_scale: 1.0,
                font_name: "Segoe UI".to_string(),
                text: Color::rgb(0.96, 0.94, 0.89),
                accent: Color::rgb(0.84, 0.65, 0.36),
                secondary: Color::rgb(0.68, 0.64, 0.56),
                is_sample: true,
                is_plain: false,
                source_label: "Preview".to_string(),
                track_title: "Preview Reel".to_string(),
                track_artist: "Afterglow Studio".to_string(),
                progress: 0.0,
            },
            material: MotionMaterialID::Auto,
            camera_mode: MotionCameraMode::Auto,
            composition: CompositionMode::Immersive,
            profile: ArtDirectionProfile::Auto,
            speed: 1.0,
            intensity: 1.0,
            depth: 1.0,
            beat_pulse: 0.0,
            spectrum_bands: [0.0; 16],
            bass_energy: 0.0,
            vocal_energy: 0.0,
            reduced_motion: false,
            director_decision: None,
        }
    }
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

fn layout_words(
    words: &[LyricWord],
    center: Point,
    max_width: f64,
    font_size: f64,
    width_factor: f64,
    line_factor: f64,
) -> Vec<(usize, Point, f64)> {
    let rows = measured_rows(words, max_width, font_size, width_factor);
    let lh = font_size * line_factor;
    let total_h = rows.len() as f64 * lh;
    let mut out = Vec::with_capacity(words.len());
    for (ri, row) in rows.iter().enumerate() {
        let y = center.y - total_h * 0.5 + (ri as f64 + 0.5) * lh;
        let widths: Vec<f64> = row
            .iter()
            .map(|&wi| {
                let len = words[wi].text.chars().count().max(1) as f64;
                let wf = if needs_cluster_safe_animation(&words[wi].text) {
                    width_factor.max(0.90)
                } else {
                    width_factor
                };
                len * font_size * wf
            })
            .collect();
        let space = font_size * 0.34;
        let row_w = widths.iter().sum::<f64>() + space * row.len().saturating_sub(1) as f64;
        let mut x = center.x - row_w * 0.5;
        for (ci, &wi) in row.iter().enumerate() {
            let ww = widths[ci];
            out.push((wi, Point::new(x + ww * 0.5, y), ww));
            x += ww + space;
        }
    }
    out
}

fn emit_secondary_overlay(
    secondary: MotionSystemID,
    center: Point,
    w: f64,
    h: f64,
    accent: Color,
    clock: f64,
    pulse: f64,
    draw: &mut DrawList,
) {
    let min_dim = w.min(h);
    match secondary {
        MotionSystemID::ParticleConstellation => {
            let pts: Vec<Point> = (0..10)
                .map(|i| {
                    let a = i as f64 * (2.0 * PI / 10.0) + clock * 0.24;
                    let r = min_dim * (0.28 + 0.08 * (i as f64 * 1.9 + clock).sin());
                    Point::new(center.x + a.cos() * r, center.y + a.sin() * r * 0.7)
                })
                .collect();
            for i in 0..pts.len() {
                draw.push(ScenePrimitive::Line {
                    a: pts[i],
                    b: pts[(i + 1) % pts.len()],
                    color: accent.with_opacity(0.18),
                    width: 1.0,
                    z: 0.3,
                });
                draw.push(ScenePrimitive::Circle {
                    center: pts[i],
                    radius: 2.6,
                    fill: Some(accent.with_opacity(0.35)),
                    stroke: None,
                    z: 0.35,
                });
            }
        }
        MotionSystemID::VolumetricLightSweep => {
            let sx = w * (0.2 + 0.6 * (clock * 0.32).sin().abs());
            draw.push(ScenePrimitive::RadialGlow {
                center: Point::new(sx, h * 0.42),
                radius: min_dim * (0.38 + pulse * 0.08),
                inner: accent.with_opacity(0.20),
                outer: Color::CLEAR,
                z: 0.3,
            });
        }
        MotionSystemID::ProceduralGeometryTunnel => {
            for ring in 0..4 {
                let frac = ((clock * 0.35 + ring as f64 * 0.25) % 1.0).max(0.05);
                let rw = w * frac * 0.92;
                let rh = h * frac * 0.76;
                draw.push(ScenePrimitive::Rect {
                    rect: Rect::new(center.x - rw * 0.5, center.y - rh * 0.5, rw, rh),
                    color: Color::CLEAR,
                    corner_radius: 4.0,
                    stroke: Some((accent.with_opacity((1.0 - frac) * 0.24), 1.2)),
                    rotation_deg: (frac * 18.0) as f32,
                    z: 0.2,
                });
            }
        }
        _ => {
            draw.push(ScenePrimitive::RadialGlow {
                center,
                radius: min_dim * (0.34 + pulse * 0.06),
                inner: accent.with_opacity(0.14),
                outer: Color::CLEAR,
                z: 0.25,
            });
        }
    }
}

pub fn build_motion_system_scene(ctx: &MotionSystemContext, draw: &mut DrawList) {
    let stage = &ctx.stage;
    let w = stage.size.width.max(120.0);
    let h = stage.size.height.max(120.0);
    let min_dim = w.min(h);
    let sys = ctx.system;
    draw.shader_mode = sys.shader_mode();

    let Some(line) = stage.current_line() else {
        draw.push(ScenePrimitive::Text {
            text: sys.label().to_string(),
            center: Point::new(w * 0.5, h * 0.5),
            font_size: (min_dim * 0.048).max(16.0) as f32,
            font_role: MotionFontRole::Display,
            weight: TextWeight::Semibold,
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
            tracking: 1.0,
            opacity: 0.72,
            pill_bg: None,
            underline: None,
            z: 1.0,
        });
        return;
    };

    let speed = ctx.speed.clamp(0.4, 2.2);
    let rm = ctx.reduced_motion;
    let clock = stage.clock * speed;
    let energy = (ctx.beat_pulse * 0.55 + ctx.bass_energy as f64 * 0.30 + ctx.vocal_energy as f64 * 0.25).clamp(0.0, 1.0);
    let eff_intensity = if rm { 0.22 } else { ctx.intensity.clamp(0.25, 1.8) };
    let pulse = if rm { 0.0 } else { (ctx.beat_pulse + ctx.bass_energy as f64 * 0.5).clamp(0.0, 1.2) * eff_intensity };
    let seed = stable_seed(&format!("{}:{}:{}", sys.label(), line.index, line.text));
    let tl = MotionPhaseTimeline {
        position: stage.position,
        line_start: line.start,
        line_end: line.end,
        enter_duration: 0.48 / speed,
        exit_duration: 0.34 / speed,
        is_plain: stage.is_plain,
    };

    let cam = MotionCameraRig {
        mode: ctx.camera_mode,
        clock,
        line_progress: tl.raw_progress(),
        enter_progress: tl.enter_eased(),
        exit_progress: tl.exit_eased(),
        depth: if rm { 0.1 } else { ctx.depth.clamp(0.0, 1.8) },
        energy,
        seed,
    };
    let cam_center = Point::new(w * 0.5 + cam.pan_x(), h * 0.5 + cam.pan_y());
    let cam_zoom = cam.zoom();

    let (base_col, accent_col, sec_col) = (stage.text, stage.accent, stage.secondary);
    let (sh_col, sh_rad, sh_y) = ctx.material.shadow_spec(accent_col);
    let active_idx = active_word_index(&line.words, stage.position, stage.is_plain);
    let base_font = fit_font_size(
        (stage.font_size * stage.text_scale * cam_zoom).clamp(24.0, min_dim * 0.13),
        &line.words,
        w * 0.80,
        h * 0.62,
        0.58,
        1.32,
    );
    let words = &line.words;
    let layout = layout_words(words, cam_center, w * 0.80, base_font, 0.58, 1.32);
    let full_text = line_words_text(line);
    let cluster_safe = needs_cluster_safe_animation(&full_text);

    if let Some(sec_sys) = ctx.secondary_system {
        emit_secondary_overlay(sec_sys, cam_center, w, h, accent_col, clock, pulse, draw);
    }

    match sys {
        MotionSystemID::LiquidTypography => {
            for ri in 0..4 {
                let pts: Vec<Point> = (0..18)
                    .map(|k| {
                        let t = k as f64 / 17.0;
                        let y = h * (0.28 + ri as f64 * 0.14)
                            + (t * 5.0 + clock * (0.8 + ri as f64 * 0.2)).sin() * 26.0 * eff_intensity;
                        Point::new(t * w, y)
                    })
                    .collect();
                draw.push(ScenePrimitive::Polyline {
                    points: pts,
                    color: accent_col.with_opacity(0.16 + 0.04 * ri as f64),
                    width: 2.2,
                    closed: false,
                    z: 0.4,
                });
            }
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Rounded, TextWeight::Bold,
                (sh_col, sh_rad, sh_y), tl.presence_opacity(),
                |wi, _p| {
                    let ph = clock * 2.1 + wi as f64 * 0.8;
                    (0.0, ph.sin() * 14.0 * eff_intensity, 1.0 + ph.cos() * 0.07, 1.0 - ph.cos() * 0.07, ph.cos() * 3.0, 0.0)
                },
            );
        }
        MotionSystemID::ElasticTypography => {
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Display, TextWeight::Heavy,
                (sh_col, sh_rad, sh_y), tl.presence_opacity(),
                |wi, _p| {
                    let st = tl.stagger_enter(wi, words.len(), 0.36, 0.36);
                    let sp = MotionEasing::spring_settle(st * 0.9, 18.0, 0.28);
                    let sx = (1.0 + (1.0 - sp) * 0.45 * eff_intensity).max(0.2);
                    let sy = (1.0 - (1.0 - sp) * 0.32 * eff_intensity).max(0.2);
                    (0.0, (1.0 - sp) * 32.0, sx, sy, 0.0, 0.0)
                },
            );
        }
        MotionSystemID::TypographyMorph => {
            let morph = tl.enter_eased();
            let ex = tl.exit_eased();
            let prev_line: Option<&RenderLine> = line.index.checked_sub(1).and_then(|i| stage.lines.get(i));
            if let Some(prev) = prev_line {
                if morph < 0.85 {
                    draw.push(ScenePrimitive::Text {
                        text: prev.text.clone(),
                        center: cam_center,
                        font_size: (base_font * (1.0 + morph * 0.16)) as f32,
                        font_role: MotionFontRole::Editorial,
                        weight: TextWeight::Regular,
                        color: sec_col.with_opacity((1.0 - morph) * 0.65),
                        shadow_color: None,
                        shadow_radius: 0.0,
                        shadow_y: 0.0,
                        scale_x: (1.0 + morph * 0.18) as f32,
                        scale_y: (1.0 - morph * 0.14) as f32,
                        rotation_deg: 0.0,
                        tilt_x_deg: 0.0,
                        tilt_y_deg: 0.0,
                        blur_radius: (morph * 16.0) as f32,
                        tracking: (morph * 10.0) as f32,
                        opacity: (1.0 - morph) as f32,
                        pill_bg: None,
                        underline: None,
                        z: 1.0,
                    });
                }
            }
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Editorial, TextWeight::Bold,
                (sh_col, sh_rad, sh_y), morph * (1.0 - ex),
                |wi, _p| {
                    let wave = (clock * 1.6 + wi as f64 * 0.45).sin() * 6.0 * eff_intensity;
                    (0.0, wave, 0.92 + morph * 0.08, 1.12 - morph * 0.12, 0.0, (1.0 - morph) * 14.0 + ex * 10.0)
                },
            );
        }
        MotionSystemID::Perspective3DTypography => {
            for layer in (1..=4).rev() {
                let d = layer as f64 * 7.0 * eff_intensity;
                draw.push(ScenePrimitive::Text {
                    text: full_text.clone(),
                    center: Point::new(cam_center.x - d * 0.8 + cam.yaw() * layer as f64 * 0.6, cam_center.y + d),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: TextWeight::Black,
                    color: accent_col.with_opacity((0.36 - layer as f64 * 0.07).max(0.06) * tl.presence_opacity()),
                    shadow_color: None,
                    shadow_radius: 0.0,
                    shadow_y: 0.0,
                    scale_x: (1.0 - layer as f64 * 0.02) as f32,
                    scale_y: (1.0 - layer as f64 * 0.02) as f32,
                    rotation_deg: cam.roll() as f32,
                    tilt_x_deg: cam.pitch() as f32,
                    tilt_y_deg: cam.yaw() as f32,
                    blur_radius: (layer as f32) * 0.8,
                    tracking: 0.0,
                    opacity: 0.55,
                    pill_bg: None,
                    underline: None,
                    z: 2.0 - layer as f32 * 0.25,
                });
            }
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Display, TextWeight::Black,
                (sh_col, sh_rad, sh_y), tl.presence_opacity(),
                |_wi, _p| (0.0, 0.0, 1.0 + pulse * 0.04, 1.0 + pulse * 0.04, cam.roll(), 0.0),
            );
        }
        MotionSystemID::WaveTypography => {
            let ribbon: Vec<Point> = (0..26)
                .map(|i| {
                    let t = i as f64 / 25.0;
                    let y = cam_center.y + (t * 8.0 + clock * 2.2).sin() * 34.0 * eff_intensity
                        + (t * 15.0 - clock * 1.6).cos() * 12.0;
                    Point::new(t * w, y)
                })
                .collect();
            draw.push(ScenePrimitive::Polyline {
                points: ribbon,
                color: accent_col.with_opacity(0.26),
                width: 2.0,
                closed: false,
                z: 0.5,
            });
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Display, TextWeight::Bold,
                (sh_col, sh_rad, sh_y), tl.presence_opacity(),
                |wi, _p| {
                    let ph = clock * 2.8 + wi as f64 * 0.72;
                    (0.0, ph.sin() * 24.0 * eff_intensity, 1.0, 1.0, ph.cos() * 7.5, 0.0)
                },
            );
        }
        MotionSystemID::CinematicReveal => {
            let op = tl.presence_opacity();
            draw.push(ScenePrimitive::Line {
                a: Point::new(w * 0.16, cam_center.y - min_dim * 0.16),
                b: Point::new(w * 0.16 + w * 0.68 * tl.enter_eased(), cam_center.y - min_dim * 0.16),
                color: accent_col.with_opacity(0.45 * op),
                width: 1.4,
                z: 1.0,
            });
            draw.push(ScenePrimitive::Text {
                text: full_text,
                center: Point::new(cam_center.x, cam_center.y + (1.0 - tl.enter_eased()) * 16.0),
                font_size: base_font as f32,
                font_role: MotionFontRole::Editorial,
                weight: TextWeight::Light,
                color: ctx.material.resolved_color(base_col, accent_col, sec_col, clock, true),
                shadow_color: Some(sh_col),
                shadow_radius: sh_rad as f32,
                shadow_y: sh_y as f32,
                scale_x: (0.96 + tl.raw_progress() * 0.08) as f32,
                scale_y: (0.96 + tl.raw_progress() * 0.08) as f32,
                rotation_deg: 0.0,
                tilt_x_deg: 0.0,
                tilt_y_deg: 0.0,
                blur_radius: ((1.0 - tl.enter_eased()) * 12.0 + tl.exit_eased() * 10.0) as f32,
                tracking: 2.2,
                opacity: op as f32,
                pill_bg: None,
                underline: None,
                z: 2.0,
            });
        }
        MotionSystemID::ShutterTypography => {
            let blades = 6;
            let open = tl.enter_eased() * (1.0 - tl.exit_eased());
            for bi in 0..blades {
                let bx = (bi as f64 / blades as f64) * w;
                let bw = (w / blades as f64) * (1.0 - open * 0.94);
                draw.push(ScenePrimitive::Rect {
                    rect: Rect::new(bx, 0.0, bw, h),
                    color: Color::BLACK.with_opacity(0.32 * (1.0 - open)),
                    corner_radius: 0.0,
                    stroke: Some((accent_col.with_opacity(0.28), 1.0)),
                    rotation_deg: 0.0,
                    z: 2.8,
                });
            }
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Display, TextWeight::Black,
                (sh_col, sh_rad, sh_y), open,
                |wi, _p| (0.0, (1.0 - open) * if wi % 2 == 0 { -22.0 } else { 22.0 }, 1.0, open.max(0.1), 0.0, 0.0),
            );
        }
        MotionSystemID::DepthExplosion => {
            let exp = tl.exit_expo() * 2.2 + (1.0 - tl.enter_eased()) * 0.6;
            for (wi, pos, _ww) in &layout {
                let dx = pos.x - cam_center.x;
                let dy = pos.y - cam_center.y;
                let z_mul = 1.0 + exp * (0.8 + seeded(seed, *wi as i64) * 1.4) * eff_intensity;
                let is_cur = active_idx == Some(*wi);
                draw.push(ScenePrimitive::Text {
                    text: words[*wi].text.clone(),
                    center: Point::new(cam_center.x + dx * z_mul, cam_center.y + dy * z_mul),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: TextWeight::Black,
                    color: ctx.material.resolved_color(base_col, accent_col, sec_col, clock, is_cur),
                    shadow_color: Some(accent_col.with_opacity(0.34)),
                    shadow_radius: 16.0,
                    shadow_y: 0.0,
                    scale_x: z_mul.min(2.6) as f32,
                    scale_y: z_mul.min(2.6) as f32,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: (exp * 9.0) as f32,
                    tracking: 0.0,
                    opacity: (tl.presence_opacity() * (1.0 - (exp * 0.4).min(0.85))) as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.0,
                });
            }
        }
        MotionSystemID::VolumetricLightSweep => {
            let sx = w * (0.12 + 0.76 * tl.raw_progress());
            draw.push(ScenePrimitive::RadialGlow {
                center: Point::new(sx, h * 0.44),
                radius: min_dim * 0.48,
                inner: accent_col.with_opacity(0.30 + pulse * 0.14),
                outer: Color::CLEAR,
                z: 0.8,
            });
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Editorial, TextWeight::Bold,
                (accent_col.with_opacity(0.45), 22.0, 0.0), tl.presence_opacity(),
                |_wi, p| {
                    let near = 1.0 - ((p.x - sx).abs() / (w * 0.32)).clamp(0.0, 1.0);
                    (0.0, 0.0, 1.0 + near * 0.08, 1.0 + near * 0.08, 0.0, (1.0 - near) * 2.4)
                },
            );
        }
        MotionSystemID::FilmGrainTypography => {
            for si in 0..8 {
                let sy = (si as f64 + 0.5) * (h / 8.0) - 10.0;
                draw.push(ScenePrimitive::Rect {
                    rect: Rect::new(14.0, sy, 14.0, 20.0),
                    color: base_col.with_opacity(0.24),
                    corner_radius: 3.0,
                    stroke: None,
                    rotation_deg: 0.0,
                    z: 3.0,
                });
                draw.push(ScenePrimitive::Rect {
                    rect: Rect::new(w - 28.0, sy, 14.0, 20.0),
                    color: base_col.with_opacity(0.24),
                    corner_radius: 3.0,
                    stroke: None,
                    rotation_deg: 0.0,
                    z: 3.0,
                });
            }
            let weave_x = (clock * 3.1).sin() * 2.2;
            let weave_y = (clock * 2.3).cos() * 1.8;
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Editorial, TextWeight::Medium,
                (Color::BLACK.with_opacity(0.5), 10.0, 3.0), tl.presence_opacity(),
                |_wi, _p| (weave_x, weave_y, 1.0, 1.0, 0.0, 0.0),
            );
        }
        MotionSystemID::ShatterTypography => {
            let ex = tl.exit_eased() * eff_intensity;
            for i in 0..14 {
                let ang = seeded(seed, i) * PI * 2.0;
                let r = min_dim * (0.10 + ex * 0.42 + seeded(seed + 13, i) * 0.24);
                let cx = cam_center.x + ang.cos() * r;
                let cy = cam_center.y + ang.sin() * r * 0.72;
                let sz = 10.0 + seeded(seed + 7, i) * 26.0;
                let tri = vec![
                    Point::new(cx, cy - sz * 0.6),
                    Point::new(cx + sz * 0.6, cy + sz * 0.4),
                    Point::new(cx - sz * 0.5, cy + sz * 0.5),
                ];
                draw.push(ScenePrimitive::Polygon {
                    points: tri,
                    fill: Some(accent_col.with_opacity(0.18 + ex * 0.28)),
                    stroke: Some((base_col.with_opacity(0.45), 1.0)),
                    z: 1.4,
                });
            }
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Display, TextWeight::Black,
                (sh_col, sh_rad, sh_y), tl.presence_opacity(),
                |wi, _p| {
                    let s = seeded(seed, wi as i64 * 5) - 0.5;
                    (s * ex * 110.0, ex * 90.0 * s.abs(), 1.0, 1.0, s * ex * 48.0, 0.0)
                },
            );
        }
        MotionSystemID::DigitalGlitch => {
            let burst = if (clock * 8.0).sin() > 0.62 || pulse > 0.5 { 1.0 } else { 0.25 } * eff_intensity;
            for (wi, pos, _ww) in &layout {
                let off = (seeded(*wi as i64, (clock * 22.0) as i64) - 0.5) * 24.0 * burst;
                let txt = &words[*wi].text;
                draw.push(ScenePrimitive::Text {
                    text: txt.clone(),
                    center: Point::new(pos.x + off - 5.0 * burst, pos.y),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Mono,
                    weight: TextWeight::Black,
                    color: Color::rgb(1.0, 0.14, 0.34).with_opacity(0.55),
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
                    opacity: 0.62,
                    pill_bg: None,
                    underline: None,
                    z: 1.6,
                });
                draw.push(ScenePrimitive::Text {
                    text: txt.clone(),
                    center: Point::new(pos.x - off + 5.0 * burst, pos.y),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Mono,
                    weight: TextWeight::Black,
                    color: Color::rgb(0.14, 0.92, 1.0).with_opacity(0.55),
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
                    opacity: 0.62,
                    pill_bg: None,
                    underline: None,
                    z: 1.7,
                });
                let is_cur = active_idx == Some(*wi);
                draw.push(ScenePrimitive::Text {
                    text: txt.clone(),
                    center: *pos,
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Mono,
                    weight: TextWeight::Black,
                    color: if is_cur { Color::WHITE } else { base_col },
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
        MotionSystemID::ParticleDissolve => {
            let ex = tl.exit_eased();
            let p_count = if rm { 10 } else { 42 };
            for i in 0..p_count {
                let life = (ex * 1.15 + seeded(seed, i) * 0.45).clamp(0.0, 1.0);
                let px = cam_center.x + (seeded(seed + 11, i) - 0.5) * w * 0.72 + life * 160.0 * (seeded(seed + 2, i) - 0.3);
                let py = cam_center.y + (seeded(seed + 5, i) - 0.5) * h * 0.30 - life * 140.0 * eff_intensity;
                draw.push(ScenePrimitive::Circle {
                    center: Point::new(px, py),
                    radius: (2.0 + seeded(seed + 9, i) * 3.2) * (1.0 - life * 0.45),
                    fill: Some(accent_col.with_opacity((0.25 + ex * 0.55) * (1.0 - life * 0.8))),
                    stroke: None,
                    z: 1.8,
                });
            }
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Editorial, TextWeight::Bold,
                (sh_col, sh_rad, sh_y), tl.presence_opacity(),
                |_wi, _p| (ex * 42.0, -ex * 36.0, 1.0, 1.0, 0.0, ex * 16.0),
            );
        }
        MotionSystemID::PixelSorting => {
            for col in 0..18 {
                let x = (col as f64 + 0.5) * (w / 18.0);
                let len = 40.0 + seeded(seed, col + (clock * 3.0) as i64) * h * 0.55 * eff_intensity;
                let y0 = h * 0.12 + seeded(seed + 9, col) * h * 0.3;
                draw.push(ScenePrimitive::Line {
                    a: Point::new(x, y0),
                    b: Point::new(x, y0 + len),
                    color: accent_col.with_opacity(0.24),
                    width: 2.0,
                    z: 0.7,
                });
            }
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Mono, TextWeight::Bold,
                (sh_col, sh_rad, sh_y), tl.presence_opacity(),
                |wi, _p| (0.0, (seeded(seed, wi as i64) - 0.5) * 14.0 * eff_intensity, 1.0, 1.0, 0.0, 0.0),
            );
        }
        MotionSystemID::TypographyExplosion => {
            let ex = tl.exit_expo();
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Display, TextWeight::Black,
                (accent_col.with_opacity(0.45), 18.0, 0.0), tl.presence_opacity(),
                |wi, _p| {
                    let ang = seeded(seed, wi as i64 * 13) * PI * 2.0;
                    let ent = 1.0 - tl.enter_back();
                    let dist = (ent * 180.0 + ex * 240.0) * eff_intensity;
                    (ang.cos() * dist, ang.sin() * dist, 1.0 + ex * 0.4, 1.0 + ex * 0.4, ent * 36.0 + ex * 52.0, 0.0)
                },
            );
        }
        MotionSystemID::ParticleConstellation => {
            let nodes: Vec<Point> = (0..18)
                .map(|i| {
                    let x = w * (0.08 + seeded(seed, i) * 0.84) + (clock * 0.4 + i as f64).sin() * 20.0;
                    let y = h * (0.12 + seeded(seed + 7, i) * 0.76) + (clock * 0.35 + i as f64).cos() * 18.0;
                    Point::new(x, y)
                })
                .collect();
            for i in 0..nodes.len() {
                for j in (i + 1)..nodes.len() {
                    let dx = nodes[i].x - nodes[j].x;
                    let dy = nodes[i].y - nodes[j].y;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist < min_dim * 0.30 {
                        draw.push(ScenePrimitive::Line {
                            a: nodes[i],
                            b: nodes[j],
                            color: accent_col.with_opacity((1.0 - dist / (min_dim * 0.30)) * 0.28),
                            width: 1.0,
                            z: 0.6,
                        });
                    }
                }
                draw.push(ScenePrimitive::Circle {
                    center: nodes[i],
                    radius: 2.8,
                    fill: Some(accent_col.with_opacity(0.65)),
                    stroke: None,
                    z: 0.7,
                });
            }
            if let Some(ai) = active_idx {
                if let Some((_, pos, _)) = layout.iter().find(|(wi, _, _)| *wi == ai) {
                    for n in nodes.iter().take(6) {
                        draw.push(ScenePrimitive::Line {
                            a: *pos,
                            b: *n,
                            color: base_col.with_opacity(0.28),
                            width: 1.2,
                            z: 0.8,
                        });
                    }
                }
            }
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Editorial, TextWeight::Semibold,
                (sh_col, sh_rad, sh_y), tl.presence_opacity(),
                |_wi, _p| (0.0, 0.0, 1.0, 1.0, 0.0, 0.0),
            );
        }
        MotionSystemID::FluidSimulation => {
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Display, TextWeight::Bold,
                (accent_col.with_opacity(0.45), 22.0, 0.0), tl.presence_opacity(),
                |wi, _p| {
                    let ph = clock * 1.4 + wi as f64 * 0.65;
                    (ph.sin() * 8.0 * eff_intensity, ph.cos() * 10.0 * eff_intensity, 1.0, 1.0, 0.0, 0.0)
                },
            );
        }
        MotionSystemID::ProceduralGeometryTunnel => {
            for r in 0..8 {
                let f = ((clock * 0.45 + r as f64 / 8.0) % 1.0).max(0.06);
                let rw = w * f * 0.96;
                let rh = h * f * 0.88;
                draw.push(ScenePrimitive::Rect {
                    rect: Rect::new(cam_center.x - rw * 0.5, cam_center.y - rh * 0.5, rw, rh),
                    color: Color::CLEAR,
                    corner_radius: 12.0,
                    stroke: Some((accent_col.with_opacity((1.0 - f) * 0.42), 1.6)),
                    rotation_deg: (f * 26.0) as f32,
                    z: 0.6,
                });
            }
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Display, TextWeight::Black,
                (accent_col.with_opacity(0.55), 18.0, 0.0), tl.presence_opacity(),
                |_wi, _p| {
                    let z = 0.94 + tl.raw_progress() * 0.14 + pulse * 0.06;
                    (0.0, 0.0, z, z, 0.0, 0.0)
                },
            );
        }
        MotionSystemID::RecursiveTypography => {
            for ring in (1..=4).rev() {
                let s = 1.0 + ring as f64 * 0.24;
                let op = (0.34 - ring as f64 * 0.07).max(0.06) * tl.presence_opacity();
                draw.push(ScenePrimitive::Text {
                    text: full_text.clone(),
                    center: Point::new(cam_center.x, cam_center.y + (clock * 0.9 + ring as f64).sin() * 8.0),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: TextWeight::Bold,
                    color: accent_col.with_opacity(op),
                    shadow_color: None,
                    shadow_radius: 0.0,
                    shadow_y: 0.0,
                    scale_x: s as f32,
                    scale_y: s as f32,
                    rotation_deg: ((clock * 10.0).sin() * ring as f64 * 1.4) as f32,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: (ring as f32) * 1.2,
                    tracking: 0.0,
                    opacity: op as f32,
                    pill_bg: None,
                    underline: None,
                    z: 1.0 - ring as f32 * 0.15,
                });
            }
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Display, TextWeight::Black,
                (sh_col, sh_rad, sh_y), tl.presence_opacity(),
                |_wi, _p| (0.0, 0.0, 1.0, 1.0, 0.0, 0.0),
            );
        }
        MotionSystemID::Waveform3DArchitecture => {
            let bw = (w * 0.78) / 16.0;
            for (bi, &band) in ctx.spectrum_bands.iter().enumerate() {
                let synth = 0.16 + 0.25 * (clock * 3.0 + bi as f64 * 0.55).sin().abs();
                let amp = (band as f64).max(synth * (0.6 + pulse * 0.5)).min(1.0);
                let bh = amp * h * 0.34;
                let bx = w * 0.11 + bi as f64 * bw;
                draw.push(ScenePrimitive::Rect {
                    rect: Rect::new(bx + 2.0, h * 0.78 - bh, bw - 4.0, bh),
                    color: accent_col.with_opacity(0.28 + amp * 0.42),
                    corner_radius: 3.0,
                    stroke: None,
                    rotation_deg: 0.0,
                    z: 0.6,
                });
            }
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Display, TextWeight::Heavy,
                (sh_col, sh_rad, sh_y), tl.presence_opacity(),
                |wi, _p| {
                    let b = ctx.spectrum_bands[wi % 16] as f64;
                    (0.0, -b * 28.0 * eff_intensity, 1.0, 1.0, 0.0, 0.0)
                },
            );
        }
        MotionSystemID::SwissGridTypography => {
            for gx in 1..4 {
                let x = w * (gx as f64 / 4.0);
                draw.push(ScenePrimitive::Line {
                    a: Point::new(x, h * 0.08),
                    b: Point::new(x, h * 0.92),
                    color: sec_col.with_opacity(0.18),
                    width: 1.0,
                    z: 0.4,
                });
            }
            draw.push(ScenePrimitive::Line {
                a: Point::new(w * 0.08, h * 0.5),
                b: Point::new(w * 0.92, h * 0.5),
                color: accent_col.with_opacity(0.45),
                width: 1.5,
                z: 0.45,
            });
            draw.push(ScenePrimitive::Text {
                text: format!("{:02}", line.index + 1),
                center: Point::new(w * 0.14, h * 0.24),
                font_size: (min_dim * 0.032).max(12.0) as f32,
                font_role: MotionFontRole::Mono,
                weight: TextWeight::Bold,
                color: accent_col,
                shadow_color: None,
                shadow_radius: 0.0,
                shadow_y: 0.0,
                scale_x: 1.0,
                scale_y: 1.0,
                rotation_deg: 0.0,
                tilt_x_deg: 0.0,
                tilt_y_deg: 0.0,
                blur_radius: 0.0,
                tracking: 2.0,
                opacity: tl.presence_opacity() as f32,
                pill_bg: None,
                underline: None,
                z: 1.5,
            });
            emit_words_styled(
                draw, &layout, words, active_idx, ctx.material, base_col, accent_col, sec_col,
                clock, base_font, MotionFontRole::Display, TextWeight::Bold,
                (Color::CLEAR, 0.0, 0.0), tl.presence_opacity(),
                |_wi, _p| (0.0, 0.0, 1.0, 1.0, 0.0, 0.0),
            );
        }
        MotionSystemID::BrutalistTypography => {
            draw.push(ScenePrimitive::Rect {
                rect: Rect::new(w * 0.05, h * 0.14, w * 0.90, h * 0.72),
                color: Color::CLEAR,
                corner_radius: 0.0,
                stroke: Some((base_col.with_opacity(0.32), 2.5)),
                rotation_deg: 0.0,
                z: 0.6,
            });
            draw.push(ScenePrimitive::Text {
                text: if cluster_safe { full_text } else { display_cased(&full_text, true) },
                center: cam_center,
                font_size: (base_font * 1.18).min(min_dim * 0.15) as f32,
                font_role: MotionFontRole::Display,
                weight: TextWeight::Black,
                color: ctx.material.resolved_color(base_col, accent_col, sec_col, clock, true),
                shadow_color: Some(accent_col.with_opacity(0.7)),
                shadow_radius: 0.0,
                shadow_y: 6.0,
                scale_x: (1.0 + pulse * 0.06) as f32,
                scale_y: (1.0 + pulse * 0.06) as f32,
                rotation_deg: 0.0,
                tilt_x_deg: 0.0,
                tilt_y_deg: 0.0,
                blur_radius: 0.0,
                tracking: -1.2,
                opacity: tl.presence_opacity() as f32,
                pill_bg: None,
                underline: None,
                z: 2.0,
            });
        }
        MotionSystemID::SplitScreenTypography => {
            let half = words.len().div_ceil(2);
            let left: String = words[..half].iter().map(|x| x.text.as_str()).collect::<Vec<_>>().join(" ");
            let right: String = words[half..].iter().map(|x| x.text.as_str()).collect::<Vec<_>>().join(" ");
            draw.push(ScenePrimitive::Rect {
                rect: Rect::new(0.0, 0.0, w * 0.5, h),
                color: accent_col.with_opacity(0.08),
                corner_radius: 0.0,
                stroke: None,
                rotation_deg: 0.0,
                z: 0.3,
            });
            draw.push(ScenePrimitive::Line {
                a: Point::new(w * 0.5, 0.0),
                b: Point::new(w * 0.5, h),
                color: accent_col.with_opacity(0.55),
                width: 2.0,
                z: 1.0,
            });
            let slide = (1.0 - tl.enter_eased()) * 64.0;
            draw.push(ScenePrimitive::Text {
                text: left,
                center: Point::new(w * 0.25 - slide, h * 0.5),
                font_size: (base_font * 0.90) as f32,
                font_role: MotionFontRole::Display,
                weight: TextWeight::Black,
                color: base_col,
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
                z: 2.0,
            });
            draw.push(ScenePrimitive::Text {
                text: right,
                center: Point::new(w * 0.75 + slide, h * 0.5),
                font_size: (base_font * 0.90) as f32,
                font_role: MotionFontRole::Display,
                weight: TextWeight::Black,
                color: accent_col,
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
                z: 2.0,
            });
        }
        MotionSystemID::TypographyCollage => {
            for (wi, pos, ww) in &layout {
                let rot = (seeded(seed, *wi as i64) - 0.5) * 14.0;
                let dy = (seeded(seed + 19, *wi as i64) - 0.5) * 28.0;
                let is_cur = active_idx == Some(*wi);
                draw.push(ScenePrimitive::Rect {
                    rect: Rect::new(pos.x - ww * 0.55, pos.y + dy - base_font * 0.56, ww * 1.1, base_font * 1.12),
                    color: if is_cur { accent_col.with_opacity(0.86) } else { base_col.with_opacity(0.14) },
                    corner_radius: 2.0,
                    stroke: Some((base_col.with_opacity(0.45), 1.0)),
                    rotation_deg: rot as f32,
                    z: 1.4,
                });
                draw.push(ScenePrimitive::Text {
                    text: words[*wi].text.clone(),
                    center: Point::new(pos.x, pos.y + dy),
                    font_size: base_font as f32,
                    font_role: if wi % 2 == 0 { MotionFontRole::Editorial } else { MotionFontRole::Display },
                    weight: TextWeight::Bold,
                    color: if is_cur { accent_col.readable_on() } else { base_col },
                    shadow_color: None,
                    shadow_radius: 0.0,
                    shadow_y: 0.0,
                    scale_x: 1.0,
                    scale_y: 1.0,
                    rotation_deg: rot as f32,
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
        MotionSystemID::NewspaperMotion => {
            draw.push(ScenePrimitive::Line {
                a: Point::new(w * 0.08, h * 0.16),
                b: Point::new(w * 0.92, h * 0.16),
                color: base_col.with_opacity(0.48),
                width: 2.0,
                z: 0.8,
            });
            draw.push(ScenePrimitive::Line {
                a: Point::new(w * 0.08, h * 0.175),
                b: Point::new(w * 0.92, h * 0.175),
                color: base_col.with_opacity(0.28),
                width: 1.0,
                z: 0.8,
            });
            draw.push(ScenePrimitive::Text {
                text: format!("{} — {}", stage.track_artist.to_uppercase(), stage.track_title),
                center: Point::new(w * 0.5, h * 0.12),
                font_size: (min_dim * 0.022).max(11.0) as f32,
                font_role: MotionFontRole::Editorial,
                weight: TextWeight::Bold,
                color: sec_col,
                shadow_color: None,
                shadow_radius: 0.0,
                shadow_y: 0.0,
                scale_x: 1.0,
                scale_y: 1.0,
                rotation_deg: 0.0,
                tilt_x_deg: 0.0,
                tilt_y_deg: 0.0,
                blur_radius: 0.0,
                tracking: 1.6,
                opacity: 0.82,
                pill_bg: None,
                underline: None,
                z: 1.2,
            });
            draw.push(ScenePrimitive::Text {
                text: full_text,
                center: cam_center,
                font_size: (base_font * 0.96) as f32,
                font_role: MotionFontRole::Editorial,
                weight: TextWeight::Heavy,
                color: base_col,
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
                underline: Some((accent_col.with_opacity(0.55), 2.0)),
                z: 2.0,
            });
        }
        MotionSystemID::AnamorphicTypography => {
            draw.push(ScenePrimitive::Line {
                a: Point::new(0.0, cam_center.y),
                b: Point::new(w, cam_center.y),
                color: accent_col.with_opacity(0.32),
                width: 3.0,
                z: 1.0,
            });
            draw.push(ScenePrimitive::RadialGlow {
                center: cam_center,
                radius: w * 0.42,
                inner: accent_col.with_opacity(0.24),
                outer: Color::CLEAR,
                z: 0.9,
            });
            draw.push(ScenePrimitive::Text {
                text: full_text,
                center: cam_center,
                font_size: (base_font * 0.92) as f32,
                font_role: MotionFontRole::Display,
                weight: TextWeight::Bold,
                color: ctx.material.resolved_color(base_col, accent_col, sec_col, clock, true),
                shadow_color: Some(accent_col.with_opacity(0.55)),
                shadow_radius: 26.0,
                shadow_y: 0.0,
                scale_x: (1.52 + 0.14 * (clock * 0.4).sin()) as f32,
                scale_y: 0.78,
                rotation_deg: 0.0,
                tilt_x_deg: 0.0,
                tilt_y_deg: 0.0,
                blur_radius: ((1.0 - tl.enter_eased()) * 8.0) as f32,
                tracking: 2.8,
                opacity: tl.presence_opacity() as f32,
                pill_bg: None,
                underline: None,
                z: 2.0,
            });
        }
        MotionSystemID::SlitScanTypography => {
            for slice in 0..5 {
                let offset = ((slice as f64 - 2.0) * 14.0 * (clock * 1.4).sin()) * eff_intensity;
                let op = if slice == 2 { 1.0 } else { 0.30 } * tl.presence_opacity();
                draw.push(ScenePrimitive::Text {
                    text: full_text.clone(),
                    center: Point::new(cam_center.x + offset, cam_center.y + (slice as f64 - 2.0) * 4.5),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: TextWeight::Bold,
                    color: if slice == 2 { base_col } else { accent_col },
                    shadow_color: None,
                    shadow_radius: 0.0,
                    shadow_y: 0.0,
                    scale_x: 1.0,
                    scale_y: 1.0,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: if slice == 2 { 0.0 } else { 2.0 },
                    tracking: 0.0,
                    opacity: op as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.0 - (slice as f32 - 2.0).abs() * 0.2,
                });
            }
        }
        MotionSystemID::HolographicTypography => {
            emit_words_styled(
                draw, &layout, words, active_idx, MotionMaterialID::Holographic,
                base_col, accent_col, sec_col, clock, base_font, MotionFontRole::Display,
                TextWeight::Black, (accent_col.with_opacity(0.45), 24.0, 0.0), tl.presence_opacity(),
                |wi, _p| (0.0, (clock * 1.8 + wi as f64).sin() * 6.0, 1.0 + pulse * 0.04, 1.0, 0.0, 0.0),
            );
        }
        MotionSystemID::InfiniteTypography => {
            let total = stage.lines.len().max(1);
            for offset in (-2_isize..=2).rev() {
                let idx = (line.index as isize + offset).rem_euclid(total as isize) as usize;
                let dist = offset.abs() as f64;
                let sc = (1.0 - dist * 0.24).max(0.32);
                let y = cam_center.y + offset as f64 * (h * 0.14) * sc;
                draw.push(ScenePrimitive::Text {
                    text: stage.lines[idx].text.clone(),
                    center: Point::new(cam_center.x, y),
                    font_size: base_font as f32,
                    font_role: MotionFontRole::Display,
                    weight: if offset == 0 { TextWeight::Black } else { TextWeight::Regular },
                    color: if offset == 0 { base_col } else { sec_col },
                    shadow_color: None,
                    shadow_radius: 0.0,
                    shadow_y: 0.0,
                    scale_x: sc as f32,
                    scale_y: sc as f32,
                    rotation_deg: 0.0,
                    tilt_x_deg: 0.0,
                    tilt_y_deg: 0.0,
                    blur_radius: (dist * 2.5) as f32,
                    tracking: 0.0,
                    opacity: ((1.0 - dist * 0.34).max(0.16) * tl.presence_opacity()) as f32,
                    pill_bg: None,
                    underline: None,
                    z: 2.0 - dist as f32 * 0.3,
                });
            }
        }
        MotionSystemID::LiquidChrome => {
            emit_words_styled(
                draw, &layout, words, active_idx, MotionMaterialID::Chrome,
                base_col, accent_col, sec_col, clock, base_font, MotionFontRole::Display,
                TextWeight::Black, (Color::BLACK.with_opacity(0.65), 18.0, 6.0), tl.presence_opacity(),
                |wi, _p| {
                    let ph = clock * 1.6 + wi as f64 * 0.6;
                    (0.0, ph.sin() * 5.0, 1.0, 1.0, 0.0, 0.0)
                },
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_words_styled<F>(
    draw: &mut DrawList,
    layout: &[(usize, Point, f64)],
    words: &[LyricWord],
    active_idx: Option<usize>,
    material: MotionMaterialID,
    base_col: Color,
    accent_col: Color,
    sec_col: Color,
    clock: f64,
    font_size: f64,
    font_role: MotionFontRole,
    weight: TextWeight,
    shadow: (Color, f64, f64),
    base_opacity: f64,
    transform_fn: F,
) where
    F: Fn(usize, Point) -> (f64, f64, f64, f64, f64, f64),
{
    for &(wi, pos, _ww) in layout {
        let is_cur = active_idx == Some(wi);
        let is_past = active_idx.map(|a| wi <= a).unwrap_or(true);
        let (dx, dy, sx, sy, rot, blur) = transform_fn(wi, pos);
        let color = material.resolved_color(base_col, accent_col, sec_col, clock + wi as f64 * 0.15, is_cur);
        let op = clamp01(base_opacity * if is_past || is_cur { 1.0 } else { 0.42 });
        draw.push(ScenePrimitive::Text {
            text: words[wi].text.clone(),
            center: Point::new(pos.x + dx, pos.y + dy),
            font_size: font_size as f32,
            font_role,
            weight: if is_cur { TextWeight::Black } else { weight },
            color,
            shadow_color: Some(shadow.0),
            shadow_radius: shadow.1 as f32,
            shadow_y: shadow.2 as f32,
            scale_x: sx as f32,
            scale_y: sy as f32,
            rotation_deg: rot as f32,
            tilt_x_deg: 0.0,
            tilt_y_deg: 0.0,
            blur_radius: blur as f32,
            tracking: 0.0,
            opacity: op as f32,
            pill_bg: None,
            underline: None,
            z: if is_cur { 2.5 } else { 2.0 },
        });
    }
}
