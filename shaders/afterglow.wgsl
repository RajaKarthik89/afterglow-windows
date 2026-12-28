struct Uniforms {
    time: f32,
    resolution_x: f32,
    resolution_y: f32,
    bass: f32,
    mid: f32,
    high: f32,
    beat: f32,
    intensity: f32,
    mode: i32,
    accent_r: f32,
    accent_g: f32,
    accent_b: f32,
    secondary_r: f32,
    secondary_g: f32,
    secondary_b: f32,
    bg_r: f32,
    bg_g: f32,
    bg_b: f32,
    line_progress: f32,
    complexity: f32,
};

@group(0) @binding(0)
var<uniform> u: Uniforms;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VertexOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    var out: VertexOut;
    let pos = positions[vid];
    out.position = vec4<f32>(pos, 0.0, 1.0);
    out.uv = pos * 0.5 + vec2<f32>(0.5, 0.5);
    return out;
}

fn hash21(p_in: vec2<f32>) -> f32 {
    var p = fract(p_in * vec2<f32>(123.34, 456.21));
    p = p + vec2<f32>(dot(p, p + vec2<f32>(45.32, 45.32)));
    return fract(p.x * p.y);
}

fn hash22(p: vec2<f32>) -> vec2<f32> {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p3 = p3 + vec3<f32>(dot(p3, p3.yzx + vec3<f32>(33.33, 33.33, 33.33)));
    return fract((p3.xx + p3.yz) * p3.zy);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let s = f * f * (vec2<f32>(3.0, 3.0) - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

fn fbm(p_in: vec2<f32>, octaves: i32) -> f32 {
    var sum = 0.0;
    var amp = 0.5;
    var p = p_in;
    let rot = mat2x2<f32>(0.80, 0.60, -0.60, 0.80);
    for (var i = 0; i < 6; i = i + 1) {
        if (i >= octaves) {
            break;
        }
        sum = sum + amp * vnoise(p);
        p = rot * p * 2.03 + vec2<f32>(1.7, 9.2);
        amp = amp * 0.5;
    }
    return sum;
}

fn voronoi_edge(x: vec2<f32>, t: f32) -> f32 {
    let n = floor(x);
    let f = fract(x);
    var md = 8.0;
    var mr = vec2<f32>(0.0, 0.0);
    var mg = vec2<f32>(0.0, 0.0);
    for (var j = -1; j <= 1; j = j + 1) {
        for (var i = -1; i <= 1; i = i + 1) {
            let g = vec2<f32>(f32(i), f32(j));
            var o = hash22(n + g);
            o = vec2<f32>(0.5, 0.5) + 0.42 * sin(vec2<f32>(t * 0.45) + 6.2831 * o);
            let r = g + o - f;
            let d = dot(r, r);
            if (d < md) {
                md = d;
                mr = r;
                mg = g;
            }
        }
    }
    var edge = 8.0;
    for (var j = -1; j <= 1; j = j + 1) {
        for (var i = -1; i <= 1; i = i + 1) {
            let g = mg + vec2<f32>(f32(i), f32(j));
            var o = hash22(n + g);
            o = vec2<f32>(0.5, 0.5) + 0.42 * sin(vec2<f32>(t * 0.45) + 6.2831 * o);
            let r = g + o - f;
            let diff = mr - r;
            if (dot(diff, diff) > 0.0001) {
                edge = min(edge, dot(0.5 * (mr + r), normalize(r - mr)));
            }
        }
    }
    return edge;
}

fn chrome_env(n: vec3<f32>, accent: vec3<f32>, secondary: vec3<f32>, t: f32) -> vec3<f32> {
    let refl = reflect(vec3<f32>(0.0, 0.0, -1.0), n);
    let horizon = smoothstep(-0.25, 0.25, refl.y);
    let band = pow(max(0.0, 1.0 - abs(refl.y - 0.18 * sin(t * 0.35 + refl.x * 2.5))), 6.0);
    var sky = mix(vec3<f32>(0.05, 0.055, 0.068), vec3<f32>(0.84, 0.87, 0.92), horizon);
    sky = sky + accent * band * 0.72;
    sky = sky + secondary * pow(max(0.0, refl.x * 0.5 + 0.5), 3.0) * 0.28;
    let ldir = normalize(vec3<f32>(0.55, 0.75, 0.45));
    let spec = pow(max(dot(refl, ldir), 0.0), 28.0);
    sky = sky + vec3<f32>(1.0, 1.0, 1.0) * spec * 1.1;
    return sky;
}

fn wgsl_mod(a: f32, b: f32) -> f32 {
    return a - b * floor(a / b);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let res = vec2<f32>(max(1.0, u.resolution_x), max(1.0, u.resolution_y));
    let uv = in.uv;
    let aspect = res.x / res.y;
    let p = (uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(aspect, 1.0);
    let t = u.time;
    let accent = vec3<f32>(u.accent_r, u.accent_g, u.accent_b);
    let secondary = vec3<f32>(u.secondary_r, u.secondary_g, u.secondary_b);
    let bg = vec3<f32>(u.bg_r, u.bg_g, u.bg_b);
    let oct = clamp(i32(round(3.0 + u.complexity * 1.8)), 3, 5);
    let energy = (0.45 + u.bass * 0.85 + u.beat * 0.55) * u.intensity;
    var col = bg;

    if (u.mode == 0) {
        let q = vec2<f32>(
            fbm(p * 1.65 + vec2<f32>(t * 0.13, -t * 0.07), oct),
            fbm(p * 1.65 + vec2<f32>(5.2, 1.3 + t * 0.09), oct),
        );
        let r = vec2<f32>(
            fbm(p * 2.1 + (2.0 + u.mid * 0.8) * q + vec2<f32>(1.7, 9.2 + t * 0.08), oct),
            fbm(p * 2.1 + (2.0 + u.mid * 0.8) * q + vec2<f32>(8.3, 2.8 - t * 0.06), oct),
        );
        let f = fbm(p * 1.5 + r * (1.25 + u.bass * 0.45), oct);
        let e = 0.015;
        let fx = fbm((p + vec2<f32>(e, 0.0)) * 1.5 + r * 1.25, 3);
        let fy = fbm((p + vec2<f32>(0.0, e)) * 1.5 + r * 1.25, 3);
        let n = normalize(vec3<f32>((f - fx) * 14.0, (f - fy) * 14.0, 1.0));
        let spec = pow(max(dot(n, normalize(vec3<f32>(0.4, 0.65, 0.65))), 0.0), 18.0);
        col = mix(bg, secondary * 0.42, smoothstep(0.22, 0.68, f));
        col = mix(col, accent * 0.55, smoothstep(0.52, 0.88, f) * (0.65 + u.bass * 0.35));
        col = col + vec3<f32>(0.96, 0.94, 0.90) * spec * (0.28 + u.high * 0.25) * u.intensity;
    } else if (u.mode == 1) {
        let eps = 0.012;
        var h0 = fbm(p * 2.1 + vec2<f32>(t * 0.14, -t * 0.11), oct);
        h0 = sin(h0 * 9.0 + length(p) * 3.8 - t * 0.95) * 0.5 + 0.5;
        let hx = sin(fbm((p + vec2<f32>(eps, 0.0)) * 2.1 + vec2<f32>(t * 0.14, -t * 0.11), oct) * 9.0 + length(p + vec2<f32>(eps, 0.0)) * 3.8 - t * 0.95) * 0.5 + 0.5;
        let hy = sin(fbm((p + vec2<f32>(0.0, eps)) * 2.1 + vec2<f32>(t * 0.14, -t * 0.11), oct) * 9.0 + length(p + vec2<f32>(0.0, eps)) * 3.8 - t * 0.95) * 0.5 + 0.5;
        let n = normalize(vec3<f32>((h0 - hx) * (16.0 + u.bass * 8.0), (h0 - hy) * (16.0 + u.bass * 8.0), 1.0));
        let env = chrome_env(n, accent, secondary, t);
        let fresnel = pow(1.0 - max(n.z, 0.0), 3.0);
        col = mix(bg, env * 0.72, 0.48 + 0.32 * fresnel);
        col = col + vec3<f32>(0.98, 0.98, 0.98) * pow(max(0.0, h0), 8.0) * (0.16 + u.high * 0.20);
    } else if (u.mode == 2) {
        let sweep = -0.85 + wgsl_mod(t * 0.22, 1.7);
        let src = vec2<f32>(sweep, 0.72);
        let d = p - src;
        let ang = atan2(d.y, d.x);
        let dx = p.x + (p.y - 0.5) * 0.58 - sweep * 0.85;
        let cone = exp(-(dx * 3.6) * (dx * 3.6));
        let rays = pow(max(0.0, sin(ang * 14.0 + fbm(p * 3.2 + vec2<f32>(t * 0.1, 0.0), 3) * 3.0)), 4.0);
        let dust = fbm(p * 8.5 + vec2<f32>(t * 0.06, -t * 0.12), 4);
        let core = exp(-(dx * 16.0) * (dx * 16.0));
        col = bg;
        col = col + accent * cone * (0.28 + 0.22 * rays) * (0.55 + 0.65 * dust) * energy;
        col = col + vec3<f32>(0.98, 0.95, 0.88) * core * (0.20 + u.beat * 0.22);
        col = col + secondary * smoothstep(0.62, 0.92, dust) * cone * 0.25;
    } else if (u.mode == 3) {
        let ang = atan2(p.y, p.x);
        let rad = max(0.04, length(p));
        let speed = t * (0.55 + u.bass * 0.75);
        let sides = 6.0;
        let sector = wgsl_mod(ang + 3.14159, 6.28318 / sides) - 3.14159 / sides;
        let poly_r = rad / max(0.35, cos(sector));
        let pz = 0.72 / max(0.04, poly_r) + speed;
        let rings = smoothstep(0.90, 0.985, abs(sin(pz * 3.14159)));
        let ribs = smoothstep(0.95, 0.996, abs(sin(ang * sides + t * 0.12)));
        let depth_fade = smoothstep(0.05, 0.85, rad) * (1.0 - smoothstep(0.85, 1.45, rad) * 0.35);
        let glow_core = exp(-rad * 5.2) * (0.45 + u.beat * 0.45);
        col = bg + accent * (rings * 0.42 + ribs * 0.24) * depth_fade * energy;
        col = col + secondary * glow_core * 0.65;
        col = col + vec3<f32>(0.96, 0.94, 0.90) * rings * depth_fade * (0.12 + u.high * 0.12);
    } else if (u.mode == 4) {
        let n = fbm(p * 2.4 + vec2<f32>(t * 0.08, -t * 0.06), oct);
        let grate = sin((p.x * 9.0 + p.y * 5.5) + n * 5.2 - t * 0.65);
        let fine = sin((p.x * 46.0 - p.y * 28.0) + t * 0.4) * 0.5 + 0.5;
        let irid = vec3<f32>(0.52) + 0.48 * cos(vec3<f32>(grate * 2.4) + vec3<f32>(0.0, 2.094, 4.188) + vec3<f32>(t * 0.22));
        let mask = smoothstep(-0.35, 0.85, sin(p.y * 2.2 + p.x * 1.1 + t * 0.32));
        col = bg + irid * (0.16 + u.mid * 0.14) * mask * (0.8 + 0.2 * fine) * u.intensity;
        col = col + accent * 0.06 * mask;
    } else if (u.mode == 5) {
        let slice_count = 28.0 + u.high * 22.0;
        let slice = floor(uv.y * slice_count);
        let phase = slice * 0.31 + t * 1.8;
        let shift = sin(phase) * (0.04 + u.mid * 0.09) * u.intensity;
        let wave = sin((uv.x + shift) * 14.0 + slice * 0.18 + t * 0.8);
        let band = smoothstep(0.55, 0.98, wave);
        let edge_r = smoothstep(0.55, 0.98, sin((uv.x + shift + 0.012) * 14.0 + slice * 0.18 + t * 0.8));
        let edge_b = smoothstep(0.55, 0.98, sin((uv.x + shift - 0.012) * 14.0 + slice * 0.18 + t * 0.8));
        col = bg + vec3<f32>(edge_r, band, edge_b) * accent * (0.20 + u.beat * 0.18);
        col = col + secondary * band * 0.08;
    } else if (u.mode == 6) {
        let cols = 84.0 + u.complexity * 24.0;
        let ci = floor(uv.x * cols);
        let seed = hash21(vec2<f32>(ci, floor(t * 1.5)));
        let threshold = 0.18 + 0.64 * seed;
        let stretch = smoothstep(threshold - 0.18, threshold + 0.32, 1.0 - uv.y + sin(t * 0.9 + ci * 0.13) * 0.18);
        let cd = (1.0 - uv.y - threshold) * 28.0;
        let cap = exp(-(cd * cd));
        col = bg + mix(secondary * 0.34, accent * 0.56, seed) * stretch * (0.32 + u.high * 0.25) * u.intensity;
        col = col + vec3<f32>(0.95, 0.95, 0.95) * cap * seed * 0.22;
    } else if (u.mode == 7) {
        let band_idx = floor(uv.y * 34.0);
        let burst = step(0.84, hash21(vec2<f32>(band_idx, floor(t * 11.0))));
        let shift = (hash21(vec2<f32>(band_idx, floor(t * 7.0))) - 0.5) * 0.18 * burst;
        let tear = step(0.93, hash21(vec2<f32>(floor(uv.y * 120.0), floor(t * 18.0))));
        let scan = 0.5 + 0.5 * sin(uv.y * res.y * 1.35);
        col = bg;
        col = col + vec3<f32>(0.95, 0.22, 0.26) * burst * smoothstep(0.3, 0.8, uv.x + shift) * 0.22;
        col = col + vec3<f32>(0.16, 0.82, 0.94) * burst * smoothstep(0.3, 0.8, 1.0 - uv.x - shift) * 0.22;
        col = col + vec3<f32>(0.95, 0.95, 0.95) * tear * 0.24 * (0.6 + u.beat);
        col = col + accent * scan * 0.045;
    } else if (u.mode == 8) {
        let e = voronoi_edge(p * (3.2 + u.complexity * 1.1), t);
        let crack = exp(-e * 24.0);
        let facet = smoothstep(0.0, 0.25, e);
        col = bg + secondary * (0.12 * facet) + accent * crack * (0.48 + u.beat * 0.35) * u.intensity;
        col = col + vec3<f32>(0.96, 0.96, 0.96) * pow(crack, 3.0) * 0.24;
    } else {
        let n1 = fbm(p * 1.8 + vec2<f32>(t * 0.07, -t * 0.05), oct);
        let n2 = fbm(p * 2.6 - vec2<f32>(t * 0.05, t * 0.08), oct);
        let caustic = pow(max(0.0, sin((n1 + n2) * 8.0 - t * 0.45) * 0.5 + 0.5), 3.0);
        col = bg + mix(secondary * 0.22, accent * 0.30, n1) + vec3<f32>(0.95, 0.94, 0.92) * caustic * 0.14;
    }

    let vig = 1.0 - smoothstep(0.46, 1.32, length(p));
    col = col * (0.72 + 0.28 * vig);
    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
