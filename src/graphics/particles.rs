use std::f64::consts::PI;

use crate::animations::primitives::ParticleBehavior;
use crate::animations::rendering::{DrawList, ScenePrimitive};
use crate::utils::color::Color;
use crate::utils::math::{seeded, Point};

#[derive(Clone, Debug)]
pub struct FilmGrainCache {
    pub size: usize,
    pub rgba: Vec<u8>,
}

impl Default for FilmGrainCache {
    fn default() -> Self {
        Self::generate(128, 0xAF7E_6109_2026)
    }
}

impl FilmGrainCache {
    pub fn generate(size: usize, seed: u64) -> Self {
        let sz = size.max(16);
        let mut state = seed;
        let mut rgba = Vec::with_capacity(sz * sz * 4);
        for _ in 0..(sz * sz) {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let lum = ((state >> 56) & 0xFF) as u8;
            let alpha = if lum > 140 { (lum - 140) / 4 } else { 0 };
            rgba.push(lum);
            rgba.push(lum);
            rgba.push(lum);
            rgba.push(alpha);
        }
        Self { size: sz, rgba }
    }
}

pub fn emit_ambient_particles(
    draw: &mut DrawList,
    width: f64,
    height: f64,
    clock: f64,
    accent: Color,
    count: usize,
    reduced_motion: bool,
) {
    if reduced_motion || count == 0 {
        return;
    }
    let n = count.min(64);
    for i in 0..n {
        let seed_i = i as i64 + 101;
        let speed = 0.04 + seeded(seed_i, 3) * 0.08;
        let px = ((seeded(seed_i, 1) + clock * speed * (seeded(seed_i, 7) - 0.5)) % 1.0 + 1.0) % 1.0 * width;
        let py = ((seeded(seed_i, 2) - clock * speed * 0.7) % 1.0 + 1.0) % 1.0 * height;
        let r = 1.2 + seeded(seed_i, 5) * 2.2;
        let tw = 0.35 + 0.65 * (clock * (0.9 + seeded(seed_i, 9) * 1.4) + i as f64).sin().abs();
        draw.push(ScenePrimitive::Circle {
            center: Point::new(px, py),
            radius: r,
            fill: Some(accent.with_opacity(0.14 * tw)),
            stroke: None,
            z: -8.0,
        });
    }
}

#[allow(clippy::too_many_arguments)]
pub fn emit_motion_particles(
    draw: &mut DrawList,
    behavior: ParticleBehavior,
    center: Point,
    width: f64,
    height: f64,
    clock: f64,
    progress: f64,
    seed: i64,
    color: Color,
    count: usize,
) {
    let n = count.min(72);
    let min_dim = width.min(height);
    for i in 0..n {
        let id = seed + i as i64 * 17;
        let r_base = seeded(id, 1);
        let a_base = seeded(id, 2) * PI * 2.0;
        let (x, y, rad, alpha) = match behavior {
            ParticleBehavior::Attraction => {
                let d = (1.0 - progress) * min_dim * (0.12 + r_base * 0.34);
                (center.x + a_base.cos() * d, center.y + a_base.sin() * d, 2.2 + r_base * 2.2, 0.55)
            }
            ParticleBehavior::Repulsion => {
                let d = progress * min_dim * (0.15 + r_base * 0.38);
                (center.x + a_base.cos() * d, center.y + a_base.sin() * d, 2.0 + r_base * 2.0, (1.0 - progress * 0.8) * 0.62)
            }
            ParticleBehavior::Gravity => {
                let x = width * (0.1 + seeded(id, 3) * 0.8);
                let y = (height * (seeded(id, 4) + progress * 0.9)) % height;
                (x, y, 1.8 + r_base * 2.8, 0.48)
            }
            ParticleBehavior::Turbulence => {
                let x = center.x + (clock * 1.1 + a_base).sin() * min_dim * (0.12 + r_base * 0.30);
                let y = center.y + (clock * 1.6 + a_base * 1.3).cos() * min_dim * (0.08 + r_base * 0.24);
                (x, y, 2.2 + r_base * 2.4, 0.46)
            }
            ParticleBehavior::Orbital => {
                let a = a_base + clock * (0.6 + r_base * 0.8);
                let r = min_dim * (0.18 + r_base * 0.24);
                (center.x + a.cos() * r, center.y + a.sin() * r * 0.62, 2.4 + r_base * 1.8, 0.58)
            }
            ParticleBehavior::Trails => {
                let px = width * ((clock * (0.18 + r_base * 0.22) + seeded(id, 5)) % 1.0);
                let py = height * (0.15 + seeded(id, 6) * 0.7);
                draw.push(ScenePrimitive::Line {
                    a: Point::new(px - 26.0, py),
                    b: Point::new(px, py),
                    color: color.with_opacity(0.32),
                    width: 1.6,
                    z: -2.0,
                });
                (px, py, 2.0, 0.58)
            }
            ParticleBehavior::CollisionBounce => {
                let ph = (clock * (0.8 + r_base) + seeded(id, 8)) % 2.0;
                let y_norm = if ph < 1.0 { ph } else { 2.0 - ph };
                let x = width * (0.12 + seeded(id, 9) * 0.76);
                let y = height * (0.20 + y_norm * y_norm * 0.64);
                (x, y, 2.6 + r_base * 2.0, 0.54)
            }
            ParticleBehavior::Dissolve => {
                let life = (progress + r_base * 0.35).clamp(0.0, 1.0);
                let x = center.x + (seeded(id, 10) - 0.5) * width * 0.72 + life * 70.0;
                let y = center.y + (seeded(id, 11) - 0.5) * height * 0.36 - life * 120.0;
                (x, y, (3.2 * (1.0 - life * 0.5)).max(0.8), (1.0 - life) * 0.65)
            }
        };
        draw.push(ScenePrimitive::Circle {
            center: Point::new(x, y),
            radius: rad,
            fill: Some(color.with_opacity(alpha)),
            stroke: None,
            z: -2.0,
        });
    }
}
