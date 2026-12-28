use crate::animations::rendering::{DrawList, ScenePrimitive};
use crate::utils::color::Color;
use crate::utils::math::{Point, Rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BackgroundPosition {
    Center,
    Top,
    Bottom,
}

impl BackgroundPosition {
    pub const ALL: [Self; 3] = [Self::Center, Self::Top, Self::Bottom];

    pub fn label(self) -> &'static str {
        match self {
            Self::Center => "Center",
            Self::Top => "Top",
            Self::Bottom => "Bottom",
        }
    }

    pub fn vertical_anchor(self) -> f64 {
        match self {
            Self::Center => 0.5,
            Self::Top => 0.0,
            Self::Bottom => 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BackgroundMotionMode {
    Static,
    SubtleMovement,
}

impl BackgroundMotionMode {
    pub const ALL: [Self; 2] = [Self::Static, Self::SubtleMovement];

    pub fn label(self) -> &'static str {
        match self {
            Self::Static => "Static",
            Self::SubtleMovement => "Subtle Movement",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BackgroundSourceMode {
    OriginalImage,
    ThemeColors,
}

impl BackgroundSourceMode {
    pub const ALL: [Self; 2] = [Self::OriginalImage, Self::ThemeColors];

    pub fn label(self) -> &'static str {
        match self {
            Self::OriginalImage => "Original Image",
            Self::ThemeColors => "Color Theme",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BackgroundAppearanceSettings {
    pub source_mode: BackgroundSourceMode,
    pub position: BackgroundPosition,
    pub motion: BackgroundMotionMode,
    pub blur_px: f32,
    pub darkness: f32,
    pub opacity: f32,
    pub vignette: f32,
    pub show_film_grain: bool,
    pub show_ambient_particles: bool,
    pub custom_image_path: Option<String>,
}

impl Default for BackgroundAppearanceSettings {
    fn default() -> Self {
        Self {
            source_mode: BackgroundSourceMode::OriginalImage,
            position: BackgroundPosition::Center,
            motion: BackgroundMotionMode::SubtleMovement,
            blur_px: 14.0,
            darkness: 0.42,
            opacity: 0.92,
            vignette: 0.45,
            show_film_grain: true,
            show_ambient_particles: true,
            custom_image_path: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UvRect {
    pub u_min: f32,
    pub v_min: f32,
    pub u_max: f32,
    pub v_max: f32,
}

pub fn compute_aspect_fill_uv(
    image_w: f64,
    image_h: f64,
    viewport_w: f64,
    viewport_h: f64,
    position: BackgroundPosition,
    blur_px: f64,
    zoom: f64,
    pan_x: f64,
    pan_y: f64,
) -> UvRect {
    if image_w <= 0.0 || image_h <= 0.0 || viewport_w <= 0.0 || viewport_h <= 0.0 {
        return UvRect {
            u_min: 0.0,
            v_min: 0.0,
            u_max: 1.0,
            v_max: 1.0,
        };
    }
    let img_aspect = image_w / image_h;
    let vp_aspect = viewport_w / viewport_h;
    let overscan = 1.0 + (blur_px / 180.0).clamp(0.0, 0.22);
    let eff_zoom = (zoom.max(1.0) * overscan).max(1.0);

    let (mut span_u, mut span_v) = if img_aspect > vp_aspect {
        (vp_aspect / img_aspect, 1.0)
    } else {
        (1.0, img_aspect / vp_aspect)
    };
    span_u = (span_u / eff_zoom).clamp(0.1, 1.0);
    span_v = (span_v / eff_zoom).clamp(0.1, 1.0);

    let slack_u = (1.0 - span_u).max(0.0);
    let slack_v = (1.0 - span_v).max(0.0);
    let anchor_v = position.vertical_anchor();
    let u_min = (slack_u * 0.5 + pan_x * slack_u * 0.5).clamp(0.0, slack_u);
    let v_min = (slack_v * anchor_v + pan_y * slack_v * 0.5).clamp(0.0, slack_v);

    UvRect {
        u_min: u_min as f32,
        v_min: v_min as f32,
        u_max: (u_min + span_u) as f32,
        v_max: (v_min + span_v) as f32,
    }
}

pub fn backdrop_motion_params(
    settings: &BackgroundAppearanceSettings,
    clock: f64,
    beat_pulse: f64,
    reduced_motion: bool,
) -> (f64, f64, f64) {
    if reduced_motion || settings.motion == BackgroundMotionMode::Static {
        return (1.0, 0.0, 0.0);
    }
    let zoom = 1.04 + (clock * 0.08).sin() * 0.025 + beat_pulse.clamp(0.0, 1.0) * 0.018;
    let pan_x = (clock * 0.065).sin() * 0.16;
    let pan_y = (clock * 0.048).cos() * 0.12;
    (zoom, pan_x, pan_y)
}

pub fn build_backdrop_primitives(
    width: f64,
    height: f64,
    stage_bg: Color,
    accent: Color,
    secondary: Color,
    clock: f64,
    settings: &BackgroundAppearanceSettings,
    draw: &mut DrawList,
) {
    draw.push(ScenePrimitive::Rect {
        rect: Rect::new(0.0, 0.0, width, height),
        color: stage_bg,
        corner_radius: 0.0,
        stroke: None,
        rotation_deg: 0.0,
        z: -20.0,
    });

    if settings.source_mode == BackgroundSourceMode::ThemeColors {
        let min_dim = width.min(height);
        draw.push(ScenePrimitive::RadialGlow {
            center: Point::new(
                width * (0.30 + 0.10 * (clock * 0.14).sin()),
                height * (0.34 + 0.08 * (clock * 0.11).cos()),
            ),
            radius: min_dim * 0.68,
            inner: accent.with_opacity(0.32),
            outer: Color::CLEAR,
            z: -18.0,
        });
        draw.push(ScenePrimitive::RadialGlow {
            center: Point::new(
                width * (0.72 - 0.08 * (clock * 0.12).cos()),
                height * (0.68 + 0.06 * (clock * 0.09).sin()),
            ),
            radius: min_dim * 0.56,
            inner: secondary.with_opacity(0.24),
            outer: Color::CLEAR,
            z: -17.5,
        });
    }

    if settings.darkness > 0.005 {
        draw.push(ScenePrimitive::Rect {
            rect: Rect::new(0.0, 0.0, width, height),
            color: Color::BLACK.with_opacity(settings.darkness.clamp(0.0, 0.92) as f64),
            corner_radius: 0.0,
            stroke: None,
            rotation_deg: 0.0,
            z: -12.0,
        });
    }

    if settings.vignette > 0.01 {
        let v = settings.vignette.clamp(0.0, 1.0) as f64;
        draw.push(ScenePrimitive::Rect {
            rect: Rect::new(0.0, 0.0, width, height * 0.14),
            color: Color::BLACK.with_opacity(v * 0.28),
            corner_radius: 0.0,
            stroke: None,
            rotation_deg: 0.0,
            z: -11.0,
        });
        draw.push(ScenePrimitive::Rect {
            rect: Rect::new(0.0, height * 0.86, width, height * 0.14),
            color: Color::BLACK.with_opacity(v * 0.36),
            corner_radius: 0.0,
            stroke: None,
            rotation_deg: 0.0,
            z: -11.0,
        });
    }
}
