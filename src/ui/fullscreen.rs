use egui::{CornerRadius, Frame, Margin, RichText, Stroke, Vec2};
use winit::monitor::MonitorHandle;
use winit::window::{Fullscreen, Window};

use crate::app::application::AppController;
use crate::app::state::DisplayChoice;
use crate::graphics::renderer::{to_color32, GpuRenderer};
use crate::graphics::shaders::ShaderUniforms;
use crate::ui::home::render_stage_canvas;

pub struct FullscreenController {
    pub is_active: bool,
    pub last_mouse_move: f64,
    hud_timeout_secs: f64,
}

impl Default for FullscreenController {
    fn default() -> Self {
        Self {
            is_active: false,
            last_mouse_move: 0.0,
            hud_timeout_secs: 2.8,
        }
    }
}

impl FullscreenController {
    pub fn pick_monitor(window: &Window, choice: DisplayChoice) -> Option<MonitorHandle> {
        let monitors: Vec<MonitorHandle> = window.available_monitors().collect();
        if monitors.is_empty() {
            return window.current_monitor();
        }
        match choice {
            DisplayChoice::Index(i) => monitors.get(i).cloned().or_else(|| monitors.first().cloned()),
            DisplayChoice::Primary | DisplayChoice::All => {
                window.primary_monitor().or_else(|| monitors.first().cloned())
            }
        }
    }

    pub fn enter(&mut self, window: &Window, choice: DisplayChoice, now: f64) {
        let monitor = Self::pick_monitor(window, choice);
        window.set_fullscreen(Some(Fullscreen::Borderless(monitor)));
        self.is_active = true;
        self.last_mouse_move = now;
    }

    pub fn exit(&mut self, window: &Window) {
        window.set_fullscreen(None);
        self.is_active = false;
    }

    pub fn toggle(&mut self, window: &Window, choice: DisplayChoice, now: f64) {
        if self.is_active {
            self.exit(window);
        } else {
            self.enter(window, choice, now);
        }
    }

    pub fn notify_pointer_activity(&mut self, now: f64) {
        self.last_mouse_move = now;
    }

    pub fn hud_visible(&self, now: f64) -> bool {
        (now - self.last_mouse_move) <= self.hud_timeout_secs
    }

    pub fn apply_floating_mode(window: &Window, enabled: bool, pinned: bool) {
        window.set_decorations(!enabled);
        window.set_window_level(if enabled || pinned {
            winit::window::WindowLevel::AlwaysOnTop
        } else {
            winit::window::WindowLevel::Normal
        });
    }

    pub fn apply_overlay_click_through(window: &Window, enabled: bool) {
        let _ = window.set_cursor_hittest(!enabled);
        window.set_decorations(!enabled);
        window.set_transparent(enabled);
        window.set_window_level(if enabled {
            winit::window::WindowLevel::AlwaysOnTop
        } else {
            winit::window::WindowLevel::Normal
        });
    }
}

pub fn render_fullscreen_ui(
    ctx: &egui::Context,
    ctrl: &mut AppController,
    gpu: &mut GpuRenderer,
    fs: &mut FullscreenController,
) -> (Option<(ShaderUniforms, [f32; 4])>, bool) {
    let mut exit_requested = false;
    let now = ctrl.uptime();
    if ctx.input(|i| i.pointer.delta().length_sq() > 1.0) {
        fs.notify_pointer_activity(now);
    }

    let mut shader_pass = None;
    let theme = ctrl.state.resolved_theme();

    egui::CentralPanel::default()
        .frame(Frame::new().fill(to_color32(theme.stage_bg)).inner_margin(Margin::ZERO))
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            shader_pass = render_stage_canvas(ctx, ui, ctrl, gpu, rect, true);
        });

    if fs.hud_visible(now) {
        egui::Area::new(egui::Id::new("fullscreen_hud"))
            .anchor(egui::Align2::CENTER_BOTTOM, Vec2::new(0.0, -28.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(to_color32(theme.chrome_bg.with_opacity(0.84)))
                    .corner_radius(CornerRadius::same(20))
                    .stroke(Stroke::new(1.0, to_color32(theme.border)))
                    .inner_margin(Margin::symmetric(18, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui.button("← Prev Visual").clicked() {
                                ctrl.state.cycle_visual(-1, now);
                            }
                            if ui.button("Play / Pause").clicked() {
                                ctrl.toggle_play_pause();
                            }
                            if ui.button("Next Visual →").clicked() {
                                ctrl.state.cycle_visual(1, now);
                            }
                            let auto_lbl = if ctrl.state.prefs.auto_director {
                                "Auto: ON"
                            } else {
                                "Auto: OFF"
                            };
                            if ui.button(auto_lbl).clicked() {
                                ctrl.state.prefs.auto_director = !ctrl.state.prefs.auto_director;
                                ctrl.state.mark_prefs_dirty(now);
                            }
                            if ui.button(RichText::new("Exit (Esc)").strong()).clicked() {
                                exit_requested = true;
                            }
                        });
                    });
            });
    }

    (shader_pass, exit_requested)
}
