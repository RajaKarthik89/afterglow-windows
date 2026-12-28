use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl Size {
    pub const fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { x, y, width, height }
    }
    pub fn min_x(self) -> f64 { self.x }
    pub fn max_x(self) -> f64 { self.x + self.width }
    pub fn min_y(self) -> f64 { self.y }
    pub fn max_y(self) -> f64 { self.y + self.height }
    pub fn mid_x(self) -> f64 { self.x + self.width * 0.5 }
    pub fn mid_y(self) -> f64 { self.y + self.height * 0.5 }
    pub fn inset(self, dx: f64, dy: f64) -> Self {
        Self::new(self.x + dx, self.y + dy, (self.width - dx * 2.0).max(0.0), (self.height - dy * 2.0).max(0.0))
    }
    pub fn contains(self, p: Point) -> bool {
        p.x >= self.x && p.x <= self.max_x() && p.y >= self.y && p.y <= self.max_y()
    }
    pub fn intersects(self, other: Self) -> bool {
        self.min_x() < other.max_x() && self.max_x() > other.min_x()
            && self.min_y() < other.max_y() && self.max_y() > other.min_y()
    }
}

pub fn clamp(value: f64, lower: f64, upper: f64) -> f64 {
    value.clamp(lower, upper)
}

pub fn clamp01(value: f64) -> f64 {
    value.clamp(0.0, 1.0)
}

pub fn smoothstep(value: f64) -> f64 {
    let x = clamp01(value);
    x * x * (3.0 - 2.0 * x)
}

pub fn ease_out_quad(value: f64) -> f64 {
    let x = clamp01(value);
    1.0 - (1.0 - x) * (1.0 - x)
}

pub fn ease_out_cubic(value: f64) -> f64 {
    let x = clamp01(value);
    let inv = 1.0 - x;
    1.0 - inv * inv * inv
}

pub fn landing_kick(age: f64) -> f64 {
    if age < 0.0 {
        0.0
    } else {
        (-age / 0.16).exp() * (15.0 * age + PI).cos()
    }
}

pub fn constellation_kick(age: f64) -> f64 {
    if age < 0.0 {
        0.0
    } else {
        (-age / 0.30).exp() * (8.0 * age + PI).cos()
    }
}

pub fn seeded(a: i64, b: i64) -> f64 {
    let mut x = a
        .wrapping_mul(92821)
        .wrapping_add(b.wrapping_mul(68917))
        .wrapping_add(1) as u64;
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ceb9fe1a85ec53);
    x ^= x >> 33;
    (x % 1_000_000) as f64 / 1_000_000.0
}

pub fn stable_seed(text: &str) -> i64 {
    let mut hash: i64 = 5381;
    for byte in text.bytes() {
        hash = hash.wrapping_mul(33).wrapping_add(byte as i64);
    }
    hash
}

pub fn deterministic_uuid_string(seed: i64) -> String {
    let a = (seed.wrapping_mul(0x9E37_79B1).wrapping_add(1)) as u64;
    let b = (seed.wrapping_mul(0x85EB_CA77_u64 as i64).wrapping_add(7)) as u64;
    let b0 = ((a >> 56) & 0xff) as u8;
    let b1 = ((a >> 48) & 0xff) as u8;
    let b2 = ((a >> 40) & 0xff) as u8;
    let b3 = ((a >> 32) & 0xff) as u8;
    let b4 = ((a >> 24) & 0xff) as u8;
    let b5 = ((a >> 16) & 0xff) as u8;
    let b6 = (((a >> 8) & 0x0f) | 0x40) as u8;
    let b7 = (a & 0xff) as u8;
    let b8 = (((b >> 56) & 0x3f) | 0x80) as u8;
    let b9 = ((b >> 48) & 0xff) as u8;
    let b10 = ((b >> 40) & 0xff) as u8;
    let b11 = ((b >> 32) & 0xff) as u8;
    let b12 = ((b >> 24) & 0xff) as u8;
    let b13 = ((b >> 16) & 0xff) as u8;
    let b14 = ((b >> 8) & 0xff) as u8;
    let b15 = (b & 0xff) as u8;
    format!(
        "{b0:02x}{b1:02x}{b2:02x}{b3:02x}-{b4:02x}{b5:02x}-{b6:02x}{b7:02x}-{b8:02x}{b9:02x}-{b10:02x}{b11:02x}{b12:02x}{b13:02x}{b14:02x}{b15:02x}"
    )
}

pub fn partial_path(points: &[Point], from: f64, to: f64) -> Vec<Point> {
    if points.len() <= 1 || to <= from {
        return Vec::new();
    }
    let segments = (points.len() - 1) as f64;
    let mut out = Vec::new();
    out.push(point_on(points, from));
    let first = (clamp01(from) * segments).floor() as usize + 1;
    let last = ((clamp01(to) * segments).ceil() as isize - 1).max(0) as usize;
    if first <= last && first < points.len() {
        for corner in first..=last.min(points.len() - 1) {
            out.push(points[corner]);
        }
    }
    out.push(point_on(points, to));
    out
}

pub fn point_on(points: &[Point], t: f64) -> Point {
    if points.len() <= 1 {
        return points.first().copied().unwrap_or_default();
    }
    let scaled = clamp01(t) * (points.len() - 1) as f64;
    let idx = (scaled as usize).min(points.len() - 2);
    let frac = scaled - idx as f64;
    Point::new(
        points[idx].x + (points[idx + 1].x - points[idx].x) * frac,
        points[idx].y + (points[idx + 1].y - points[idx].y) * frac,
    )
}

pub fn segments_cross(a1: Point, a2: Point, b1: Point, b2: Point) -> bool {
    let side = |p: Point, q: Point, r: Point| (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x);
    let d1 = side(b1, b2, a1);
    let d2 = side(b1, b2, a2);
    let d3 = side(a1, a2, b1);
    let d4 = side(a1, a2, b2);
    ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0))
        && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0))
}

pub fn segment_hits_rect(p1: Point, p2: Point, rect: Rect) -> bool {
    if rect.contains(p1) || rect.contains(p2) {
        return true;
    }
    let corners = [
        Point::new(rect.min_x(), rect.min_y()),
        Point::new(rect.max_x(), rect.min_y()),
        Point::new(rect.max_x(), rect.max_y()),
        Point::new(rect.min_x(), rect.max_y()),
    ];
    for edge in 0..4 {
        if segments_cross(p1, p2, corners[edge], corners[(edge + 1) % 4]) {
            return true;
        }
    }
    false
}

pub fn star_points(center: Point, radius: f64, rotation: f64) -> Vec<Point> {
    let inner = radius * 0.34;
    (0..8)
        .map(|i| {
            let angle = rotation + i as f64 * PI / 4.0;
            let r = if i % 2 == 0 { radius } else { inner };
            Point::new(center.x + angle.cos() * r, center.y + angle.sin() * r)
        })
        .collect()
}

pub fn positive_rem(value: f64, period: f64) -> f64 {
    if period <= 0.0 {
        return 0.0;
    }
    let r = value % period;
    if r < 0.0 { r + period } else { r }
}
