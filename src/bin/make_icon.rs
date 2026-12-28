use std::fs;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "assets".to_string());
    let dir = Path::new(&out_dir);
    fs::create_dir_all(dir)?;

    let sizes: &[u32] = &[16, 32, 48, 64, 128, 256];
    let mut png_blobs: Vec<(u32, Vec<u8>)> = Vec::with_capacity(sizes.len());

    for &size in sizes {
        let rgba = render_icon(size);
        let png = encode_png_rgba(size, size, &rgba);
        let name = format!("icon_{size}x{size}.png");
        fs::write(dir.join(&name), &png)?;
        png_blobs.push((size, png));
    }

    let ico = encode_ico(&png_blobs);
    fs::write(dir.join("Afterglow.ico"), ico)?;
    println!("Generated Afterglow.ico and PNG icons in {}", dir.display());
    Ok(())
}

fn render_icon(size: u32) -> Vec<u8> {
    let mut buf = vec![0u8; (size * size * 4) as usize];
    let s = 1024.0_f64 / size as f64;
    let bg = (0.075, 0.105, 0.110);
    let lime = (0.73, 0.95, 0.42);
    let cream = (0.95, 0.94, 0.88);
    let bars: &[(f64, f64, bool)] = &[
        (286.0, 369.0, false),
        (403.0, 493.0, false),
        (520.0, 305.0, true),
        (637.0, 432.0, false),
        (754.0, 271.0, false),
    ];

    let mut orbit_pts = Vec::with_capacity(240);
    for i in 0..=240 {
        let t = i as f64 / 240.0;
        let mt = 1.0 - t;
        let x = mt * mt * mt * 210.0
            + 3.0 * mt * mt * t * 350.0
            + 3.0 * mt * t * t * 717.0
            + t * t * t * 797.0;
        let y = mt * mt * mt * 316.0
            + 3.0 * mt * mt * t * 122.0
            + 3.0 * mt * t * t * 880.0
            + t * t * t * 665.0;
        orbit_pts.push((x, y));
    }

    for py in 0..size {
        for px in 0..size {
            let mut r_acc = 0.0;
            let mut g_acc = 0.0;
            let mut b_acc = 0.0;
            let mut a_acc = 0.0;
            let samples = 2_u32;
            for sy in 0..samples {
                for sx in 0..samples {
                    let x = (px as f64 + (sx as f64 + 0.5) / samples as f64) * s;
                    let y = (py as f64 + (sy as f64 + 0.5) / samples as f64) * s;
                    let y_flip = 1024.0 - y;

                    let bg_sd = rounded_rect_sdf(x - 512.0, y_flip - 512.0, 512.0, 512.0, 230.0);
                    if bg_sd > 1.0 {
                        continue;
                    }
                    let mut col = bg;
                    let alpha = (0.5 - bg_sd).clamp(0.0, 1.0);

                    let mut min_d = f64::MAX;
                    for &(ox, oy) in &orbit_pts {
                        let d = (x - ox).hypot(y_flip - oy);
                        if d < min_d {
                            min_d = d;
                        }
                    }
                    if min_d < 10.5 {
                        let k = ((10.5 - min_d) / 1.5).clamp(0.0, 1.0);
                        col = mix3(col, lime, k);
                    }

                    for &(bx, bh, is_cream) in bars {
                        let sd = rounded_rect_sdf(x - (bx + 23.0), y_flip - 512.0, 23.0, bh * 0.5, 23.0);
                        if sd < 1.0 {
                            let k = (0.5 - sd).clamp(0.0, 1.0);
                            col = mix3(col, if is_cream { cream } else { lime }, k);
                        }
                    }

                    let orb_d = (x - 512.0).hypot(y_flip - 512.0) - 27.0;
                    if orb_d < 1.0 {
                        let k = (0.5 - orb_d).clamp(0.0, 1.0);
                        col = mix3(col, cream, k);
                    }

                    r_acc += col.0 * alpha;
                    g_acc += col.1 * alpha;
                    b_acc += col.2 * alpha;
                    a_acc += alpha;
                }
            }
            let n = (samples * samples) as f64;
            let a = (a_acc / n).clamp(0.0, 1.0);
            let idx = ((py * size + px) * 4) as usize;
            if a > 0.001 {
                buf[idx] = ((r_acc / a_acc).clamp(0.0, 1.0) * 255.0).round() as u8;
                buf[idx + 1] = ((g_acc / a_acc).clamp(0.0, 1.0) * 255.0).round() as u8;
                buf[idx + 2] = ((b_acc / a_acc).clamp(0.0, 1.0) * 255.0).round() as u8;
                buf[idx + 3] = (a * 255.0).round() as u8;
            }
        }
    }
    buf
}

fn rounded_rect_sdf(px: f64, py: f64, hx: f64, hy: f64, r: f64) -> f64 {
    let qx = px.abs() - (hx - r);
    let qy = py.abs() - (hy - r);
    let outside = qx.max(0.0).hypot(qy.max(0.0));
    let inside = qx.max(qy).min(0.0);
    outside + inside - r
}

fn mix3(a: (f64, f64, f64), b: (f64, f64, f64), t: f64) -> (f64, f64, f64) {
    (
        a.0 + (b.0 - a.0) * t,
        a.1 + (b.1 - a.1) * t,
        a.2 + (b.2 - a.2) * t,
    )
}

fn encode_png_rgba(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(((width * 4 + 1) * height) as usize);
    let stride = (width * 4) as usize;
    for y in 0..height as usize {
        raw.push(0);
        raw.extend_from_slice(&rgba[y * stride..(y + 1) * stride]);
    }
    let zlib = zlib_store(&raw);

    let mut out = Vec::with_capacity(zlib.len() + 64);
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.push(8);
    ihdr.push(6);
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
    write_chunk(&mut out, b"IHDR", &ihdr);
    write_chunk(&mut out, b"IDAT", &zlib);
    write_chunk(&mut out, b"IEND", &[]);
    out
}

fn zlib_store(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + (data.len() / 65535 + 1) * 5 + 6);
    out.push(0x78);
    out.push(0x01);
    let mut pos = 0;
    while pos < data.len() {
        let len = (data.len() - pos).min(65535);
        let is_last = pos + len == data.len();
        out.push(if is_last { 0x01 } else { 0x00 });
        let l = len as u16;
        out.extend_from_slice(&l.to_le_bytes());
        out.extend_from_slice(&(!l).to_le_bytes());
        out.extend_from_slice(&data[pos..pos + len]);
        pos += len;
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn adler32(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn write_chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut payload = Vec::with_capacity(4 + data.len());
    payload.extend_from_slice(tag);
    payload.extend_from_slice(data);
    out.extend_from_slice(&payload);
    out.extend_from_slice(&crc32(&payload).to_be_bytes());
}

fn encode_ico(images: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let count = images.len() as u16;
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());

    let mut offset = 6u32 + images.len() as u32 * 16;
    for (size, png) in images {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        out.push(dim);
        out.push(dim);
        out.push(0);
        out.push(0);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(png.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += png.len() as u32;
    }
    for (_, png) in images {
        out.extend_from_slice(png);
    }
    out
}
