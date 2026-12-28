use std::sync::Arc;

use egui::{
    Color32, ColorImage, CornerRadius, FontId, Painter, Pos2, Rect as EguiRect, Shape, Stroke,
    StrokeKind, TextureHandle, TextureOptions, Vec2,
};
use winit::window::Window;

use crate::animations::primitives::MotionFontRole;
use crate::animations::rendering::{DrawList, ScenePrimitive, TextWeight};
use crate::graphics::album_artwork::RgbaImageBuffer;
use crate::graphics::backgrounds::{
    backdrop_motion_params, compute_aspect_fill_uv, BackgroundAppearanceSettings,
};
use crate::graphics::particles::FilmGrainCache;
use crate::graphics::shaders::{ShaderBackgroundPipeline, ShaderUniforms};
use crate::utils::color::Color;

pub struct GpuRenderer {
    pub instance: wgpu::Instance,
    pub surface: wgpu::Surface<'static>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
    pub shader_pipeline: ShaderBackgroundPipeline,
    pub egui_renderer: egui_wgpu::Renderer,
    pub artwork_texture: Option<(String, [usize; 2], TextureHandle)>,
    pub grain_texture: Option<TextureHandle>,
    grain_cache: FilmGrainCache,
}

impl GpuRenderer {
    pub async fn new(window: Arc<Window>) -> Result<Self, String> {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: if cfg!(windows) {
                wgpu::Backends::DX12 | wgpu::Backends::VULKAN
            } else {
                wgpu::Backends::all()
            },
            ..Default::default()
        });
        let surface = instance
            .create_surface(window)
            .map_err(|e| format!("Failed to create wgpu surface: {e}"))?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .ok_or_else(|| "No compatible GPU adapter found".to_string())?;
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("Afterglow Device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                    memory_hints: wgpu::MemoryHints::Performance,
                },
                None,
            )
            .await
            .map_err(|e| format!("Failed to request GPU device: {e}"))?;

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .or_else(|| caps.formats.first().copied())
            .ok_or_else(|| "Surface reported no texture formats".to_string())?;
        let present_mode = if caps.present_modes.contains(&wgpu::PresentMode::AutoVsync) {
            wgpu::PresentMode::AutoVsync
        } else {
            wgpu::PresentMode::Fifo
        };

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let shader_pipeline = ShaderBackgroundPipeline::new(&device, format);
        let egui_renderer = egui_wgpu::Renderer::new(&device, format, None, 1, false);

        Ok(Self {
            instance,
            surface,
            device,
            queue,
            config,
            shader_pipeline,
            egui_renderer,
            artwork_texture: None,
            grain_texture: None,
            grain_cache: FilmGrainCache::default(),
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }

    pub fn sync_artwork_texture(
        &mut self,
        ctx: &egui::Context,
        key: &str,
        buf: Option<&RgbaImageBuffer>,
    ) {
        let Some(img) = buf else {
            self.artwork_texture = None;
            return;
        };
        if let Some((cur_key, _, _)) = &self.artwork_texture {
            if cur_key == key {
                return;
            }
        }
        let color_img = ColorImage::from_rgba_unmultiplied([img.width, img.height], &img.pixels);
        let handle = ctx.load_texture(
            format!("artwork_{key}"),
            color_img,
            TextureOptions::LINEAR,
        );
        self.artwork_texture = Some((key.to_string(), [img.width, img.height], handle));
    }

    pub fn ensure_grain_texture(&mut self, ctx: &egui::Context) -> &TextureHandle {
        if self.grain_texture.is_none() {
            let sz = self.grain_cache.size;
            let color_img = ColorImage::from_rgba_unmultiplied([sz, sz], &self.grain_cache.rgba);
            let handle = ctx.load_texture(
                "afterglow_film_grain",
                color_img,
                TextureOptions::LINEAR_REPEAT,
            );
            self.grain_texture = Some(handle);
        }
        self.grain_texture.as_ref().expect("initialized")
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_frame(
        &mut self,
        egui_ctx: &egui::Context,
        full_output: egui::FullOutput,
        window: &Window,
        clear_color: Color,
        shader_pass: Option<(ShaderUniforms, [f32; 4])>,
    ) -> Result<(), String> {
        let output = match self.surface.get_current_texture() {
            Ok(t) => t,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                let sz = window.inner_size();
                self.resize(sz.width, sz.height);
                return Ok(());
            }
            Err(wgpu::SurfaceError::Timeout) => return Ok(()),
            Err(e) => return Err(format!("Surface error: {e}")),
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let pixels_per_point = egui_ctx.pixels_per_point();
        let screen_descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [self.config.width, self.config.height],
            pixels_per_point,
        };

        let clipped_primitives = egui_ctx.tessellate(full_output.shapes, pixels_per_point);
        for (id, delta) in &full_output.textures_delta.set {
            self.egui_renderer
                .update_texture(&self.device, &self.queue, *id, delta);
        }

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Afterglow Frame Encoder"),
            });

        let user_cmds = self.egui_renderer.update_buffers(
            &self.device,
            &self.queue,
            &mut encoder,
            &clipped_primitives,
            &screen_descriptor,
        );

        if let Some((uniforms, _)) = &shader_pass {
            self.shader_pipeline.update(&self.queue, uniforms);
        }

        {
            let rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Afterglow Main Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: clear_color.r as f64,
                            g: clear_color.g as f64,
                            b: clear_color.b as f64,
                            a: clear_color.a as f64,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            let mut rpass = rpass.forget_lifetime();
            if let Some((_, vp)) = shader_pass {
                let x = vp[0].max(0.0).min(self.config.width as f32);
                let y = vp[1].max(0.0).min(self.config.height as f32);
                let w = vp[2].max(1.0).min(self.config.width as f32 - x);
                let h = vp[3].max(1.0).min(self.config.height as f32 - y);
                self.shader_pipeline.render(&mut rpass, [x, y, w, h]);
            }
            self.egui_renderer
                .render(&mut rpass, &clipped_primitives, &screen_descriptor);
        }

        for id in &full_output.textures_delta.free {
            self.egui_renderer.free_texture(id);
        }

        let mut cmds = user_cmds;
        cmds.push(encoder.finish());
        self.queue.submit(cmds);
        output.present();
        Ok(())
    }
}

pub fn to_color32(c: Color) -> Color32 {
    let [r, g, b, a] = c.to_u8_rgba();
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

pub fn paint_artwork_backdrop(
    painter: &Painter,
    rect: EguiRect,
    texture: &TextureHandle,
    dims: [usize; 2],
    settings: &BackgroundAppearanceSettings,
    clock: f64,
    beat_pulse: f64,
    reduced_motion: bool,
) {
    let (zoom, pan_x, pan_y) = backdrop_motion_params(settings, clock, beat_pulse, reduced_motion);
    let uv = compute_aspect_fill_uv(
        dims[0] as f64,
        dims[1] as f64,
        rect.width() as f64,
        rect.height() as f64,
        settings.position,
        settings.blur_px as f64,
        zoom,
        pan_x,
        pan_y,
    );
    let uv_rect = EguiRect::from_min_max(Pos2::new(uv.u_min, uv.v_min), Pos2::new(uv.u_max, uv.v_max));
    let alpha = (settings.opacity.clamp(0.05, 1.0) * 255.0).round() as u8;
    painter.image(
        texture.id(),
        rect,
        uv_rect,
        Color32::from_white_alpha(alpha),
    );
}

pub fn paint_film_grain(painter: &Painter, rect: EguiRect, grain_tex: &TextureHandle, tile_px: f32) {
    let u = (rect.width() / tile_px.max(32.0)).max(1.0);
    let v = (rect.height() / tile_px.max(32.0)).max(1.0);
    painter.image(
        grain_tex.id(),
        rect,
        EguiRect::from_min_max(Pos2::ZERO, Pos2::new(u, v)),
        Color32::from_white_alpha(38),
    );
}

pub fn paint_draw_list(painter: &Painter, origin: Pos2, draw_list: &mut DrawList) {
    draw_list.sort_by_z();
    let ox = origin.x;
    let oy = origin.y;

    for prim in &draw_list.primitives {
        match prim {
            ScenePrimitive::Rect {
                rect,
                color,
                corner_radius,
                stroke,
                rotation_deg,
                ..
            } => {
                let er = EguiRect::from_min_size(
                    Pos2::new(ox + rect.x as f32, oy + rect.y as f32),
                    Vec2::new(rect.width as f32, rect.height as f32),
                );
                if rotation_deg.abs() > 0.05 {
                    let center = er.center();
                    let rad = rotation_deg.to_radians();
                    let (s, c) = rad.sin_cos();
                    let hw = er.width() * 0.5;
                    let hh = er.height() * 0.5;
                    let corners = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)]
                        .into_iter()
                        .map(|(dx, dy)| Pos2::new(center.x + dx * c - dy * s, center.y + dx * s + dy * c))
                        .collect();
                    let st = stroke
                        .map(|(sc, sw)| Stroke::new(sw, to_color32(sc)))
                        .unwrap_or(Stroke::NONE);
                    painter.add(Shape::convex_polygon(corners, to_color32(*color), st));
                } else {
                    let rounding = CornerRadius::same((*corner_radius).clamp(0.0, 255.0) as u8);
                    if color.a > 0.002 {
                        painter.rect_filled(er, rounding, to_color32(*color));
                    }
                    if let Some((sc, sw)) = stroke {
                        if *sw > 0.0 && sc.a > 0.002 {
                            painter.rect_stroke(
                                er,
                                rounding,
                                Stroke::new(*sw, to_color32(*sc)),
                                StrokeKind::Middle,
                            );
                        }
                    }
                }
            }
            ScenePrimitive::Circle {
                center,
                radius,
                fill,
                stroke,
                ..
            } => {
                let cp = Pos2::new(ox + center.x as f32, oy + center.y as f32);
                if let Some(fc) = fill {
                    if fc.a > 0.002 {
                        painter.circle_filled(cp, *radius as f32, to_color32(*fc));
                    }
                }
                if let Some((sc, sw)) = stroke {
                    if *sw > 0.0 && sc.a > 0.002 {
                        painter.circle_stroke(cp, *radius as f32, Stroke::new(*sw, to_color32(*sc)));
                    }
                }
            }
            ScenePrimitive::RadialGlow {
                center,
                radius,
                inner,
                ..
            } => {
                let cp = Pos2::new(ox + center.x as f32, oy + center.y as f32);
                let steps = 5;
                for si in 0..steps {
                    let frac = (steps - si) as f32 / steps as f32;
                    let r = (*radius as f32) * frac;
                    let a = (inner.a as f64) * (1.0 - frac as f64 * 0.72) * 0.36;
                    painter.circle_filled(cp, r, to_color32(inner.with_opacity(a)));
                }
            }
            ScenePrimitive::Line { a, b, color, width, .. } => {
                if color.a > 0.002 && *width > 0.0 {
                    painter.line_segment(
                        [
                            Pos2::new(ox + a.x as f32, oy + a.y as f32),
                            Pos2::new(ox + b.x as f32, oy + b.y as f32),
                        ],
                        Stroke::new(*width, to_color32(*color)),
                    );
                }
            }
            ScenePrimitive::Polyline {
                points,
                color,
                width,
                closed,
                ..
            } => {
                if points.len() >= 2 && color.a > 0.002 {
                    let mut pts: Vec<Pos2> = points
                        .iter()
                        .map(|p| Pos2::new(ox + p.x as f32, oy + p.y as f32))
                        .collect();
                    if *closed {
                        pts.push(pts[0]);
                    }
                    painter.add(Shape::line(pts, Stroke::new(*width, to_color32(*color))));
                }
            }
            ScenePrimitive::Polygon {
                points,
                fill,
                stroke,
                ..
            } => {
                if points.len() >= 3 {
                    let pts: Vec<Pos2> = points
                        .iter()
                        .map(|p| Pos2::new(ox + p.x as f32, oy + p.y as f32))
                        .collect();
                    let fc = fill.map(to_color32).unwrap_or(Color32::TRANSPARENT);
                    let st = stroke
                        .map(|(sc, sw)| Stroke::new(sw, to_color32(sc)))
                        .unwrap_or(Stroke::NONE);
                    painter.add(Shape::convex_polygon(pts, fc, st));
                }
            }
            ScenePrimitive::GlassCard {
                rect,
                corner_radius,
                tint,
                accent,
                border_intensity,
                glow_intensity,
                is_current,
                rim_boost,
                opacity,
                ..
            } => {
                let er = EguiRect::from_min_size(
                    Pos2::new(ox + rect.x as f32, oy + rect.y as f32),
                    Vec2::new(rect.width as f32, rect.height as f32),
                );
                let rounding = CornerRadius::same((*corner_radius).clamp(4.0, 255.0) as u8);
                if *is_current && *glow_intensity > 0.05 {
                    let glow_rect = er.expand(6.0 + glow_intensity * 4.0);
                    painter.rect_filled(
                        glow_rect,
                        CornerRadius::same((*corner_radius + 6.0).clamp(4.0, 255.0) as u8),
                        to_color32(accent.with_opacity((*glow_intensity * *opacity * 0.16) as f64)),
                    );
                }
                painter.rect_filled(
                    er,
                    rounding,
                    to_color32(tint.multiply_opacity(*opacity as f64)),
                );
                let sheen_h = (er.height() * 0.42).max(14.0);
                let sheen = EguiRect::from_min_size(er.min, Vec2::new(er.width(), sheen_h));
                painter.rect_filled(
                    sheen,
                    rounding,
                    to_color32(Color::WHITE.with_opacity((0.08 * *opacity + *rim_boost * 0.05) as f64)),
                );
                let rim_col = Color::WHITE
                    .blend(*accent, 0.35)
                    .with_opacity((*border_intensity * *opacity * 0.72) as f64);
                painter.rect_stroke(
                    er,
                    rounding,
                    Stroke::new(if *is_current { 1.4 } else { 0.9 }, to_color32(rim_col)),
                    StrokeKind::Inside,
                );
            }
            ScenePrimitive::Text {
                text,
                center,
                font_size,
                font_role,
                weight,
                color,
                shadow_color,
                shadow_radius,
                shadow_y,
                scale_x,
                scale_y,
                blur_radius,
                opacity,
                pill_bg,
                underline,
                ..
            } => {
                let op = (*opacity).clamp(0.0, 1.0);
                if op <= 0.01 || text.is_empty() {
                    continue;
                }
                let eff_scale = ((scale_x.abs() + scale_y.abs()) * 0.5).clamp(0.2, 3.0);
                let eff_size = (*font_size * eff_scale).clamp(8.0, 160.0);
                let family = match font_role {
                    MotionFontRole::Mono => egui::FontFamily::Monospace,
                    _ => egui::FontFamily::Proportional,
                };
                let font_id = FontId::new(eff_size, family);
                let pos = Pos2::new(ox + center.x as f32, oy + center.y as f32);
                let blur_fade = (1.0 - (*blur_radius / 30.0).clamp(0.0, 0.65)) as f64;
                let final_color = color.multiply_opacity(op as f64 * blur_fade);

                if let Some(pbg) = pill_bg {
                    let approx_w = (text.chars().count().max(1) as f32) * eff_size * 0.58 + 18.0;
                    let approx_h = eff_size * 1.38;
                    let pr = EguiRect::from_center_size(pos, Vec2::new(approx_w, approx_h));
                    painter.rect_filled(pr, CornerRadius::same(12), to_color32(pbg.multiply_opacity(op as f64)));
                }
                if let Some(sc) = shadow_color {
                    if sc.a > 0.02 && (*shadow_radius > 0.5 || shadow_y.abs() > 0.5) {
                        let spos = Pos2::new(pos.x, pos.y + *shadow_y);
                        let soff_alpha = sc.a as f64 * op as f64 * 0.58;
                        painter.text(
                            spos,
                            egui::Align2::CENTER_CENTER,
                            text,
                            font_id.clone(),
                            to_color32(sc.with_opacity(soff_alpha)),
                        );
                    }
                }
                let galley_pos = pos;
                painter.text(
                    galley_pos,
                    egui::Align2::CENTER_CENTER,
                    text,
                    font_id.clone(),
                    to_color32(final_color),
                );
                if matches!(weight, TextWeight::Bold | TextWeight::Heavy | TextWeight::Black) {
                    painter.text(
                        Pos2::new(pos.x + 0.6, pos.y),
                        egui::Align2::CENTER_CENTER,
                        text,
                        font_id,
                        to_color32(final_color),
                    );
                }
                if let Some((uc, uw)) = underline {
                    let half_w = (text.chars().count().max(1) as f32) * eff_size * 0.28;
                    let uy = pos.y + eff_size * 0.56;
                    painter.line_segment(
                        [Pos2::new(pos.x - half_w, uy), Pos2::new(pos.x + half_w, uy)],
                        Stroke::new(*uw, to_color32(uc.multiply_opacity(op as f64))),
                    );
                }
            }
        }
    }
}
