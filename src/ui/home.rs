use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, Pos2, RichText, ScrollArea, Sense,
    Stroke, StrokeKind, Vec2,
};

use crate::animations::choreography::PreviewLyricsEngine;
use crate::animations::classic_styles::{AnimationEngineKind, StyleID};
use crate::animations::kinetic_typography::{KineticTypographyPresetID, LyricExperienceMode};
use crate::animations::presets::AnimationPresetID;
use crate::animations::semantic_motion::MotionSystemID;
use crate::app::application::{format_mm_ss, AppController};
use crate::app::state::PreferencesTab;
use crate::graphics::backgrounds::{build_backdrop_primitives, BackgroundSourceMode};
use crate::graphics::particles::emit_ambient_particles;
use crate::graphics::renderer::{
    paint_artwork_backdrop, paint_draw_list, paint_film_grain, to_color32, GpuRenderer,
};
use crate::graphics::shaders::ShaderUniforms;
use crate::graphics::theme::AppThemeID;
use crate::lyrics::models::LyricTiming;
use crate::ui::player::render_inspector;
use crate::ui::settings::{render_diagnostics_modal, render_lrc_editor_modal, render_preferences_modal};
use crate::utils::math::Size;

pub struct UiFrameResult {
    pub shader_pass: Option<(ShaderUniforms, [f32; 4])>,
    pub toggle_fullscreen: bool,
    pub toggle_floating: bool,
    pub toggle_overlay: bool,
}

pub fn render_studio_ui(
    ctx: &egui::Context,
    ctrl: &mut AppController,
    gpu: &mut GpuRenderer,
) -> UiFrameResult {
    let mut result = UiFrameResult {
        shader_pass: None,
        toggle_fullscreen: false,
        toggle_floating: false,
        toggle_overlay: false,
    };

    let theme = ctrl.state.resolved_theme();
    let total_w = ctx.screen_rect().width();
    let inline_sidebar = ctrl.state.prefs.show_sidebar && total_w >= 980.0;
    let inline_inspector = ctrl.state.prefs.show_inspector && total_w >= 1120.0;

    egui::TopBottomPanel::top("afterglow_header")
        .frame(
            Frame::new()
                .fill(to_color32(theme.chrome_bg))
                .inner_margin(Margin::symmetric(14, 8))
                .stroke(Stroke::new(1.0, to_color32(theme.border))),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("AFTERGLOW")
                        .strong()
                        .size(15.0)
                        .color(to_color32(theme.text_primary)),
                );
                ui.separator();

                let status_label = if ctrl.state.using_sample_preview {
                    "Preview"
                } else if ctrl.state.is_loading_lyrics {
                    "Searching…"
                } else if ctrl.state.is_instrumental {
                    "Instrumental"
                } else if let Some(doc) = ctrl.state.current_document() {
                    doc.timing.label()
                } else {
                    "No lyrics"
                };
                Frame::new()
                    .fill(to_color32(theme.accent_soft))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(status_label)
                                .size(11.5)
                                .color(to_color32(theme.accent)),
                        );
                    });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Preferences").clicked() {
                        ctrl.state.show_preferences = !ctrl.state.show_preferences;
                    }
                    if ui.button("Diagnostics").clicked() {
                        ctrl.state.show_diagnostics_sheet = !ctrl.state.show_diagnostics_sheet;
                    }
                    if ui
                        .selectable_label(ctrl.state.prefs.show_inspector, "Inspector")
                        .clicked()
                    {
                        ctrl.state.prefs.show_inspector = !ctrl.state.prefs.show_inspector;
                        ctrl.state.mark_prefs_dirty(ctrl.uptime());
                    }
                    if ui
                        .selectable_label(ctrl.state.is_fullscreen, "Fullscreen")
                        .clicked()
                    {
                        result.toggle_fullscreen = true;
                    }
                    if ui
                        .selectable_label(ctrl.state.is_floating_window, "Float")
                        .clicked()
                    {
                        result.toggle_floating = true;
                    }
                    if ui
                        .selectable_label(ctrl.state.prefs.overlay_enabled, "Overlay")
                        .clicked()
                    {
                        ctrl.state.prefs.overlay_enabled = !ctrl.state.prefs.overlay_enabled;
                        ctrl.state.mark_prefs_dirty(ctrl.uptime());
                        result.toggle_overlay = true;
                    }
                    egui::ComboBox::from_id_salt("theme_picker")
                        .selected_text(ctrl.state.prefs.theme.label())
                        .width(120.0)
                        .show_ui(ui, |ui| {
                            for t in AppThemeID::ALL {
                                if ui
                                    .selectable_label(ctrl.state.prefs.theme == t, t.label())
                                    .clicked()
                                {
                                    ctrl.state.prefs.theme = t;
                                    ctrl.state.mark_prefs_dirty(ctrl.uptime());
                                }
                            }
                        });
                });
            });
        });

    if inline_sidebar {
        egui::SidePanel::left("afterglow_sidebar")
            .exact_width(210.0)
            .frame(
                Frame::new()
                    .fill(to_color32(theme.panel_bg))
                    .inner_margin(Margin::symmetric(12, 12))
                    .stroke(Stroke::new(1.0, to_color32(theme.border))),
            )
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("EXPERIENCE")
                        .size(11.0)
                        .strong()
                        .color(to_color32(theme.text_secondary)),
                );
                ui.add_space(6.0);
                for mode in LyricExperienceMode::ALL {
                    if ui
                        .selectable_label(ctrl.state.prefs.experience_mode == mode, mode.label())
                        .clicked()
                    {
                        ctrl.state.prefs.experience_mode = mode;
                        ctrl.state.mark_prefs_dirty(ctrl.uptime());
                    }
                }
                ui.add_space(12.0);
                ui.label(
                    RichText::new("ENGINES")
                        .size(11.0)
                        .strong()
                        .color(to_color32(theme.text_secondary)),
                );
                ui.add_space(6.0);
                for eng in AnimationEngineKind::ALL {
                    let selected = ctrl.state.prefs.experience_mode == LyricExperienceMode::Engines
                        && ctrl.state.prefs.engine == eng;
                    if ui.selectable_label(selected, eng.label()).clicked() {
                        ctrl.state.prefs.experience_mode = LyricExperienceMode::Engines;
                        ctrl.state.prefs.engine = eng;
                        ctrl.state.mark_prefs_dirty(ctrl.uptime());
                    }
                }
                ui.add_space(14.0);
                ui.separator();
                ui.add_space(8.0);
                if ui.button("Open Playground").clicked() {
                    ctrl.state.prefs_tab = PreferencesTab::Playground;
                    ctrl.state.show_preferences = true;
                }
                if ui.button("Background Settings").clicked() {
                    ctrl.state.prefs_tab = PreferencesTab::Appearance;
                    ctrl.state.show_preferences = true;
                }
                if ui.button("Lyrics Library").clicked() {
                    ctrl.state.prefs_tab = PreferencesTab::Library;
                    ctrl.state.show_preferences = true;
                }
            });
    }

    if inline_inspector {
        egui::SidePanel::right("afterglow_inspector")
            .exact_width(290.0)
            .frame(
                Frame::new()
                    .fill(to_color32(theme.panel_bg))
                    .inner_margin(Margin::symmetric(12, 12))
                    .stroke(Stroke::new(1.0, to_color32(theme.border))),
            )
            .show(ctx, |ui| {
                render_inspector(ui, ctrl);
            });
    }

    egui::TopBottomPanel::bottom("afterglow_gallery")
        .frame(
            Frame::new()
                .fill(to_color32(theme.chrome_bg))
                .inner_margin(Margin::symmetric(12, 8))
                .stroke(Stroke::new(1.0, to_color32(theme.border))),
        )
        .show(ctx, |ui| {
            render_gallery_strip(ui, ctrl);
        });

    egui::CentralPanel::default()
        .frame(Frame::new().fill(to_color32(theme.window_bg)).inner_margin(Margin::same(12)))
        .show(ctx, |ui| {
            let avail = ui.available_size();
            let transport_h = 54.0;
            let stage_h = (avail.y - transport_h - 10.0).max(160.0);
            let (stage_rect, _) =
                ui.allocate_exact_size(Vec2::new(avail.x, stage_h), Sense::hover());

            result.shader_pass = render_stage_canvas(ctx, ui, ctrl, gpu, stage_rect, false);

            ui.add_space(10.0);
            render_transport_bar(ui, ctrl, transport_h);
        });

    if ctrl.state.show_preferences {
        render_preferences_modal(ctx, ctrl);
    }
    if ctrl.state.show_diagnostics_sheet {
        render_diagnostics_modal(ctx, ctrl);
    }
    if ctrl.state.show_lrc_editor {
        render_lrc_editor_modal(ctx, ctrl);
    }

    if let Some((msg, _)) = &ctrl.state.toast_message {
        egui::Area::new(egui::Id::new("afterglow_toast"))
            .anchor(egui::Align2::CENTER_TOP, Vec2::new(0.0, 56.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(to_color32(theme.card_bg))
                    .corner_radius(CornerRadius::same(16))
                    .stroke(Stroke::new(1.0, to_color32(theme.accent)))
                    .inner_margin(Margin::symmetric(14, 7))
                    .show(ui, |ui| {
                        ui.label(RichText::new(msg).color(to_color32(theme.text_primary)));
                    });
            });
    }

    result
}

pub fn render_stage_canvas(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    ctrl: &mut AppController,
    gpu: &mut GpuRenderer,
    stage_rect: egui::Rect,
    is_fullscreen: bool,
) -> Option<(ShaderUniforms, [f32; 4])> {
    let theme = ctrl.state.resolved_theme();
    let painter = ui.painter_at(stage_rect);
    let clock = ctrl.uptime();
    let width = stage_rect.width() as f64;
    let height = stage_rect.height() as f64;

    let mut draw = ctrl.render_stage_draw_list(Size::new(width, height));
    let shader_mode = ctrl.active_shader_mode(&draw);

    let bg_settings = ctrl.state.prefs.background.clone();
    let use_original_image = bg_settings.source_mode == BackgroundSourceMode::OriginalImage;
    let mut painted_artwork = false;

    if use_original_image {
        let backdrop_opt = ctrl
            .active_backdrop_source()
            .map(|(k, b)| (k, b.clone()));
        if let Some((key, raw_buf)) = backdrop_opt {
            let blurred = ctrl
                .artwork_cache
                .get_or_blur(&key, &raw_buf, bg_settings.blur_px)
                .clone();
            let tex_key = format!("{key}_{:.0}", bg_settings.blur_px.round());
            gpu.sync_artwork_texture(ctx, &tex_key, Some(&blurred));
            if let Some((_, dims, ref handle)) = gpu.artwork_texture {
                let pulse = ctrl.state.audio_frame.beat_intensity as f64;
                paint_artwork_backdrop(
                    &painter,
                    stage_rect,
                    handle,
                    dims,
                    &bg_settings,
                    clock,
                    pulse,
                    ctrl.state.prefs.reduced_motion,
                );
                painted_artwork = true;
            }
        }
    }

    let mut back_draw = crate::animations::rendering::DrawList::new();
    if !painted_artwork && shader_mode.is_none() {
        build_backdrop_primitives(
            width,
            height,
            theme.stage_bg,
            theme.accent,
            theme.stage_secondary,
            clock,
            &bg_settings,
            &mut back_draw,
        );
    } else if painted_artwork && bg_settings.darkness > 0.005 {
        back_draw.push(crate::animations::rendering::ScenePrimitive::Rect {
            rect: crate::utils::math::Rect::new(0.0, 0.0, width, height),
            color: crate::utils::color::Color::BLACK.with_opacity(bg_settings.darkness as f64),
            corner_radius: 0.0,
            stroke: None,
            rotation_deg: 0.0,
            z: -12.0,
        });
    }
    if bg_settings.show_ambient_particles {
        emit_ambient_particles(
            &mut back_draw,
            width,
            height,
            clock,
            theme.accent,
            if is_fullscreen { 32 } else { 18 },
            ctrl.state.prefs.reduced_motion,
        );
    }
    paint_draw_list(&painter, stage_rect.min, &mut back_draw);

    if !is_fullscreen {
        painter.rect_stroke(
            stage_rect,
            CornerRadius::same(12),
            Stroke::new(1.0, to_color32(theme.border)),
            StrokeKind::Inside,
        );
    }

    let doc_is_plain = ctrl
        .state
        .current_document()
        .map(|d| d.timing == LyricTiming::Plain)
        .unwrap_or(false);
    if !ctrl.state.using_sample_preview && ctrl.state.active_document.is_none() {
        let msg = if ctrl.state.is_loading_lyrics {
            "Searching synchronized lyrics…"
        } else if ctrl.state.is_instrumental {
            "Instrumental"
        } else {
            "Lyrics unavailable for this track"
        };
        painter.text(
            stage_rect.center(),
            egui::Align2::CENTER_CENTER,
            msg,
            egui::FontId::proportional(24.0),
            to_color32(theme.stage_secondary),
        );
    } else if doc_is_plain && !ctrl.state.using_sample_preview {
        if let Some(doc) = ctrl.state.active_document.clone() {
            let child_ui_rect = stage_rect.shrink2(Vec2::new(40.0, 28.0));
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(child_ui_rect), |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("UNSYNCHRONIZED LYRICS — No timestamps available")
                            .size(11.5)
                            .color(to_color32(theme.accent)),
                    );
                    ui.add_space(10.0);
                    ScrollArea::vertical().show(ui, |ui| {
                        for line in &doc.lines {
                            ui.label(
                                RichText::new(&line.text)
                                    .size((ctrl.state.prefs.font_size * 0.42).clamp(15.0, 28.0) as f32)
                                    .color(to_color32(theme.stage_text)),
                            );
                            ui.add_space(6.0);
                        }
                    });
                });
            });
        }
    } else {
        paint_draw_list(&painter, stage_rect.min, &mut draw);
    }

    if bg_settings.show_film_grain {
        let grain = gpu.ensure_grain_texture(ctx);
        paint_film_grain(&painter, stage_rect, grain, 128.0);
    }

    shader_mode.map(|mode| {
        let ppp = ctx.pixels_per_point();
        let vp = [
            stage_rect.min.x * ppp,
            stage_rect.min.y * ppp,
            stage_rect.width() * ppp,
            stage_rect.height() * ppp,
        ];
        let af = &ctrl.state.audio_frame;
        let uniforms = ShaderUniforms {
            time: clock as f32,
            resolution_x: vp[2].max(1.0),
            resolution_y: vp[3].max(1.0),
            bass: af.bass as f32,
            mid: af.mid as f32,
            high: af.high as f32,
            beat: af.beat_intensity as f32,
            intensity: ctrl.state.prefs.motion_intensity as f32,
            mode,
            accent_r: theme.accent.r,
            accent_g: theme.accent.g,
            accent_b: theme.accent.b,
            secondary_r: theme.stage_secondary.r,
            secondary_g: theme.stage_secondary.g,
            secondary_b: theme.stage_secondary.b,
            bg_r: theme.stage_bg.r,
            bg_g: theme.stage_bg.g,
            bg_b: theme.stage_bg.b,
            line_progress: 0.5,
            complexity: 1.0,
        };
        (uniforms, vp)
    })
}

fn render_transport_bar(ui: &mut egui::Ui, ctrl: &mut AppController, height: f32) {
    let theme = ctrl.state.resolved_theme();
    Frame::new()
        .fill(to_color32(theme.chrome_bg))
        .corner_radius(CornerRadius::same(12))
        .stroke(Stroke::new(1.0, to_color32(theme.border)))
        .inner_margin(Margin::symmetric(14, 8))
        .show(ui, |ui| {
            ui.set_min_height((height - 16.0).max(28.0));
            ui.horizontal(|ui| {
                if ui.button("⏮").clicked() {
                    ctrl.previous_track();
                }
                let play_label = if ctrl.state.using_sample_preview {
                    if ctrl.state.sample_playing { "⏸" } else { "▶" }
                } else if ctrl
                    .state
                    .active_snapshot
                    .as_ref()
                    .map(|s| s.is_playing)
                    .unwrap_or(false)
                {
                    "⏸"
                } else {
                    "▶"
                };
                if ui.button(play_label).clicked() {
                    ctrl.toggle_play_pause();
                }
                if ui.button("⏭").clicked() {
                    ctrl.next_track();
                }

                ui.add_space(8.0);
                let pos = ctrl.current_position();
                let dur = if ctrl.state.using_sample_preview {
                    PreviewLyricsEngine::LOOP_DURATION
                } else {
                    ctrl.state
                        .active_snapshot
                        .as_ref()
                        .map(|s| s.duration)
                        .unwrap_or(1.0)
                        .max(1.0)
                };
                ui.label(
                    RichText::new(format_mm_ss(pos))
                        .monospace()
                        .color(to_color32(theme.text_secondary)),
                );
                let mut seek_val = pos.clamp(0.0, dur);
                let slider = egui::Slider::new(&mut seek_val, 0.0..=dur).show_value(false);
                if ui.add_sized([ui.available_width() - 190.0, 18.0], slider).changed() {
                    ctrl.seek_to(seek_val);
                }
                ui.label(
                    RichText::new(format_mm_ss(dur))
                        .monospace()
                        .color(to_color32(theme.text_secondary)),
                );
                ui.separator();
                let sub = if ctrl.state.using_sample_preview {
                    "Preview Reel".to_string()
                } else {
                    ctrl.state
                        .active_snapshot
                        .as_ref()
                        .map(|s| format!("{} — {}", s.artist, s.title))
                        .unwrap_or_else(|| "Idle".to_string())
                };
                ui.label(
                    RichText::new(sub)
                        .size(12.0)
                        .color(Color32::from_rgb(
                            (theme.text_primary.r * 255.0) as u8,
                            (theme.text_primary.g * 255.0) as u8,
                            (theme.text_primary.b * 255.0) as u8,
                        )),
                );
                let _ = Pos2::ZERO;
            });
        });
}

fn render_gallery_strip(ui: &mut egui::Ui, ctrl: &mut AppController) {
    ScrollArea::horizontal().id_salt("gallery_strip").show(ui, |ui| {
        ui.horizontal(|ui| {
            match ctrl.state.prefs.experience_mode {
                LyricExperienceMode::KineticPro => {
                    for p in KineticTypographyPresetID::ALL {
                        if ui
                            .selectable_label(ctrl.state.prefs.kinetic_settings.preset == p, p.label())
                            .clicked()
                        {
                            ctrl.state.prefs.kinetic_settings.preset = p;
                            ctrl.state.mark_prefs_dirty(ctrl.uptime());
                        }
                    }
                }
                LyricExperienceMode::NotificationFlow => {
                    if ui
                        .selectable_label(!ctrl.state.prefs.notification_settings.show_five_cards, "3 Cards")
                        .clicked()
                    {
                        ctrl.state.prefs.notification_settings.show_five_cards = false;
                        ctrl.state.mark_prefs_dirty(ctrl.uptime());
                    }
                    if ui
                        .selectable_label(ctrl.state.prefs.notification_settings.show_five_cards, "5 Cards")
                        .clicked()
                    {
                        ctrl.state.prefs.notification_settings.show_five_cards = true;
                        ctrl.state.mark_prefs_dirty(ctrl.uptime());
                    }
                }
                LyricExperienceMode::Engines => match ctrl.state.prefs.engine {
                    AnimationEngineKind::Motion30 => {
                        for sys in MotionSystemID::ALL {
                            let sel = !ctrl.state.prefs.auto_director && ctrl.state.prefs.active_system == sys;
                            if ui.selectable_label(sel, sys.label()).clicked() {
                                ctrl.state.prefs.auto_director = false;
                                ctrl.state.prefs.active_system = sys;
                                ctrl.state.mark_prefs_dirty(ctrl.uptime());
                            }
                        }
                    }
                    AnimationEngineKind::Presets => {
                        for preset in AnimationPresetID::ALL {
                            if ui
                                .selectable_label(ctrl.state.prefs.active_preset == preset, preset.label())
                                .clicked()
                            {
                                ctrl.state.prefs.active_preset = preset;
                                ctrl.state.mark_prefs_dirty(ctrl.uptime());
                            }
                        }
                    }
                    AnimationEngineKind::Kinetic => {
                        for style in StyleID::ALL {
                            if ui
                                .selectable_label(ctrl.state.prefs.active_style == style, style.label())
                                .clicked()
                            {
                                ctrl.state.prefs.active_style = style;
                                ctrl.state.mark_prefs_dirty(ctrl.uptime());
                            }
                        }
                    }
                    other => {
                        ui.label(format!("{} engine active — use arrow keys or sidebar to switch", other.label()));
                    }
                },
            }
        });
    });
}
