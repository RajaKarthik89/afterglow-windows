use crate::animations::primitives::MotionFontRole;
use crate::utils::color::Color;
use crate::utils::math::{Point, Rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextWeight {
    Light,
    Regular,
    Medium,
    Semibold,
    Bold,
    Heavy,
    Black,
}

#[derive(Clone, Debug)]
pub enum ScenePrimitive {
    Rect {
        rect: Rect,
        color: Color,
        corner_radius: f32,
        stroke: Option<(Color, f32)>,
        rotation_deg: f32,
        z: f32,
    },
    Circle {
        center: Point,
        radius: f64,
        fill: Option<Color>,
        stroke: Option<(Color, f32)>,
        z: f32,
    },
    RadialGlow {
        center: Point,
        radius: f64,
        inner: Color,
        outer: Color,
        z: f32,
    },
    Line {
        a: Point,
        b: Point,
        color: Color,
        width: f32,
        z: f32,
    },
    Polyline {
        points: Vec<Point>,
        color: Color,
        width: f32,
        closed: bool,
        z: f32,
    },
    Polygon {
        points: Vec<Point>,
        fill: Option<Color>,
        stroke: Option<(Color, f32)>,
        z: f32,
    },
    GlassCard {
        rect: Rect,
        corner_radius: f32,
        tint: Color,
        accent: Color,
        border_intensity: f32,
        glow_intensity: f32,
        is_current: bool,
        rim_boost: f32,
        tilt_deg: f32,
        opacity: f32,
        z: f32,
    },
    Text {
        text: String,
        center: Point,
        font_size: f32,
        font_role: MotionFontRole,
        weight: TextWeight,
        color: Color,
        shadow_color: Option<Color>,
        shadow_radius: f32,
        shadow_y: f32,
        scale_x: f32,
        scale_y: f32,
        rotation_deg: f32,
        tilt_x_deg: f32,
        tilt_y_deg: f32,
        blur_radius: f32,
        tracking: f32,
        opacity: f32,
        pill_bg: Option<Color>,
        underline: Option<(Color, f32)>,
        z: f32,
    },
}

#[derive(Clone, Debug, Default)]
pub struct DrawList {
    pub primitives: Vec<ScenePrimitive>,
    pub shader_mode: Option<i32>,
}

impl DrawList {
    pub fn new() -> Self {
        Self {
            primitives: Vec::with_capacity(64),
            shader_mode: None,
        }
    }

    pub fn clear(&mut self) {
        self.primitives.clear();
        self.shader_mode = None;
    }

    pub fn push(&mut self, prim: ScenePrimitive) {
        self.primitives.push(prim);
    }

    pub fn len(&self) -> usize {
        self.primitives.len()
    }

    pub fn is_empty(&self) -> bool {
        self.primitives.is_empty()
    }

    pub fn sort_by_z(&mut self) {
        self.primitives.sort_by(|a, b| {
            prim_z(a)
                .partial_cmp(&prim_z(b))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }
}

fn prim_z(p: &ScenePrimitive) -> f32 {
    match p {
        ScenePrimitive::Rect { z, .. }
        | ScenePrimitive::Circle { z, .. }
        | ScenePrimitive::RadialGlow { z, .. }
        | ScenePrimitive::Line { z, .. }
        | ScenePrimitive::Polyline { z, .. }
        | ScenePrimitive::Polygon { z, .. }
        | ScenePrimitive::GlassCard { z, .. }
        | ScenePrimitive::Text { z, .. } => *z,
    }
}
