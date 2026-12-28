#[cfg(feature = "desktop")]
use std::sync::Arc;

#[cfg(feature = "desktop")]
use afterglow_windows::app::application::AppController;
#[cfg(feature = "desktop")]
use afterglow_windows::graphics::renderer::GpuRenderer;
#[cfg(feature = "desktop")]
use afterglow_windows::ui::fullscreen::{render_fullscreen_ui, FullscreenController};
#[cfg(feature = "desktop")]
use afterglow_windows::ui::home::render_studio_ui;
#[cfg(feature = "desktop")]
use afterglow_windows::utils::logging::{init_tracing, install_panic_hook};
use afterglow_windows::animations::classic_styles::StyleID;
use afterglow_windows::animations::kinetic_typography::KineticTypographyPresetID;
use afterglow_windows::animations::presets::AnimationPresetID;
use afterglow_windows::animations::semantic_motion::MotionSystemID;
use afterglow_windows::lyrics::multilingual::{LyricsLanguageDetector, TeluguTransliterator};

fn run_cli_mode(args: &[String]) -> bool {
    let Some(flag) = args.get(1).map(String::as_str) else {
        return false;
    };
    match flag {
        "--list-systems" => {
            println!("Motion 30 Systems ({}):", MotionSystemID::ALL.len());
            for (i, sys) in MotionSystemID::ALL.iter().enumerate() {
                let shader = sys
                    .shader_mode()
                    .map(|m| format!(" [WGSL mode {m}]"))
                    .unwrap_or_default();
                println!("  {:02}. {} ({}){shader}", i + 1, sys.label(), sys.category().label());
            }
            true
        }
        "--list-presets" => {
            println!("Presets ({}):", AnimationPresetID::ALL.len());
            for (i, p) in AnimationPresetID::ALL.iter().enumerate() {
                println!("  {:02}. {} ({})", i + 1, p.label(), p.category().label());
            }
            println!("\nKinetic Pro Presets ({}):", KineticTypographyPresetID::ALL.len());
            for (i, p) in KineticTypographyPresetID::ALL.iter().enumerate() {
                println!("  {:02}. {}", i + 1, p.label());
            }
            println!("\nClassic StyleID Scenes ({}):", StyleID::ALL.len());
            for (i, s) in StyleID::ALL.iter().enumerate() {
                println!("  {:02}. {} ({})", i + 1, s.label(), s.group().label());
            }
            true
        }
        "--diagnose-track" => {
            let title = args.get(2).map(String::as_str).unwrap_or("");
            let artist = args.get(3).map(String::as_str).unwrap_or("");
            let album = args.get(4).map(String::as_str).unwrap_or("");
            let duration = args.get(5).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
            let genre = args.get(6).map(String::as_str);
            let det = LyricsLanguageDetector::detect(title, artist, album, genre, None);
            println!("Track: {title}");
            println!("Artist: {artist}");
            println!("Album: {album}");
            println!("Duration: {duration:.1}s");
            println!("Detected Language: {} [{}]", det.language.display_label(), det.script.label());
            println!("Reason: {}", det.reason);
            let q = afterglow_windows::lyrics::models::LyricsSearchQuery {
                title: title.to_string(),
                artist: artist.to_string(),
                album: album.to_string(),
                duration: if duration > 0.0 { Some(duration) } else { None },
                isrc: None,
            };
            let variants = TeluguTransliterator::build_query_variants(&q, genre);
            println!("Query Variants ({}):", variants.len());
            for v in variants {
                println!("  - {}", v.display_string());
            }
            true
        }
        "--self-check" => {
            println!(
                "Afterglow self-check OK: {} Motion 30 systems, {} Presets, {} Kinetic Pro presets, {} Classic styles",
                MotionSystemID::ALL.len(),
                AnimationPresetID::ALL.len(),
                KineticTypographyPresetID::ALL.len(),
                StyleID::ALL.len(),
            );
            true
        }
        "--help" | "-h" => {
            println!("Afterglow Windows — Synchronized Lyrics & Motion Graphics Studio");
            println!("Flags:");
            println!("  --list-systems");
            println!("  --list-presets");
            println!("  --diagnose-track <title> <artist> [album] [duration_sec] [genre]");
            println!("  --self-check");
            true
        }
        _ => false,
    }
}

#[cfg(feature = "desktop")]
struct AfterglowApp {
    ctrl: AppController,
    window: Option<Arc<winit::window::Window>>,
    gpu: Option<GpuRenderer>,
    egui_ctx: egui::Context,
    egui_state: Option<egui_winit::State>,
    fullscreen: FullscreenController,
    window_configured_monitors: bool,
}

#[cfg(feature = "desktop")]
impl AfterglowApp {
    fn new(runtime: tokio::runtime::Handle) -> Self {
        Self {
            ctrl: AppController::new(runtime),
            window: None,
            gpu: None,
            egui_ctx: egui::Context::default(),
            egui_state: None,
            fullscreen: FullscreenController::default(),
            window_configured_monitors: false,
        }
    }

    fn apply_keyboard_shortcut(&mut self, event: &winit::event::KeyEvent) {
        use winit::keyboard::{Key, NamedKey};
        if event.state != winit::event::ElementState::Pressed {
            return;
        }
        let now = self.ctrl.uptime();
        match &event.logical_key {
            Key::Named(NamedKey::Escape) if self.fullscreen.is_active => {
                if let Some(w) = &self.window {
                    self.fullscreen.exit(w);
                    self.ctrl.state.is_fullscreen = false;
                }
            }
            Key::Named(NamedKey::Space) if !self.egui_ctx.wants_keyboard_input() => {
                self.ctrl.toggle_play_pause();
            }
            Key::Named(NamedKey::ArrowLeft) if self.fullscreen.is_active => {
                self.ctrl.state.cycle_visual(-1, now);
                self.fullscreen.notify_pointer_activity(now);
            }
            Key::Named(NamedKey::ArrowRight) if self.fullscreen.is_active => {
                self.ctrl.state.cycle_visual(1, now);
                self.fullscreen.notify_pointer_activity(now);
            }
            Key::Named(NamedKey::F11) => {
                if let Some(w) = &self.window {
                    self.fullscreen
                        .toggle(w, self.ctrl.state.prefs.fullscreen_display, now);
                    self.ctrl.state.is_fullscreen = self.fullscreen.is_active;
                }
            }
            Key::Character(s) if !self.egui_ctx.wants_keyboard_input() && s.eq_ignore_ascii_case("a") => {
                self.ctrl.state.prefs.auto_director = !self.ctrl.state.prefs.auto_director;
                self.ctrl.state.mark_prefs_dirty(now);
            }
            _ => {}
        }
    }
}

#[cfg(feature = "desktop")]
impl winit::application::ApplicationHandler for AfterglowApp {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = winit::window::Window::default_attributes()
            .with_title("Afterglow")
            .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 800.0))
            .with_min_inner_size(winit::dpi::LogicalSize::new(680.0, 500.0));
        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("Failed to create Afterglow window"),
        );

        let gpu = pollster_block_on(GpuRenderer::new(window.clone()))
            .expect("Failed to initialize wgpu renderer");
        let egui_state = egui_winit::State::new(
            self.egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            window.theme(),
            None,
        );

        if !self.window_configured_monitors {
            self.window_configured_monitors = true;
            let labels: Vec<String> = window
                .available_monitors()
                .enumerate()
                .map(|(i, m)| {
                    let name = m.name().unwrap_or_else(|| format!("Display {}", i + 1));
                    let sz = m.size();
                    format!("{name} ({}×{})", sz.width, sz.height)
                })
                .collect();
            if !labels.is_empty() {
                self.ctrl.state.available_monitors = labels;
            }
        }

        self.window = Some(window);
        self.gpu = Some(gpu);
        self.egui_state = Some(egui_state);
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        use winit::event::WindowEvent;

        if let (Some(w), Some(es)) = (&self.window, &mut self.egui_state) {
            let _ = es.on_window_event(w, &event);
        }

        match event {
            WindowEvent::CloseRequested => {
                self.ctrl.flush_prefs();
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(new_size.width, new_size.height);
                }
            }
            WindowEvent::KeyboardInput { ref event, .. } => {
                self.apply_keyboard_shortcut(event);
            }
            WindowEvent::CursorMoved { .. } if self.fullscreen.is_active => {
                self.fullscreen.notify_pointer_activity(self.ctrl.uptime());
            }
            WindowEvent::RedrawRequested => {
                self.ctrl.tick();
                let (Some(window), Some(gpu), Some(egui_state)) =
                    (self.window.clone(), &mut self.gpu, &mut self.egui_state)
                else {
                    return;
                };

                let raw_input = egui_state.take_egui_input(&window);
                let mut shader_pass = None;
                let mut toggle_fs = false;
                let mut toggle_float = false;
                let mut toggle_overlay = false;
                let mut exit_fs = false;

                let full_output = self.egui_ctx.run(raw_input, |ctx| {
                    if self.fullscreen.is_active {
                        let (sp, ex) =
                            render_fullscreen_ui(ctx, &mut self.ctrl, gpu, &mut self.fullscreen);
                        shader_pass = sp;
                        exit_fs = ex;
                    } else {
                        let res = render_studio_ui(ctx, &mut self.ctrl, gpu);
                        shader_pass = res.shader_pass;
                        toggle_fs = res.toggle_fullscreen;
                        toggle_float = res.toggle_floating;
                        toggle_overlay = res.toggle_overlay;
                    }
                });

                egui_state.handle_platform_output(&window, full_output.platform_output.clone());
                let clear = self.ctrl.state.resolved_theme().stage_bg;
                let _ = gpu.render_frame(&self.egui_ctx, full_output, &window, clear, shader_pass);

                let now = self.ctrl.uptime();
                if exit_fs {
                    self.fullscreen.exit(&window);
                    self.ctrl.state.is_fullscreen = false;
                } else if toggle_fs {
                    self.fullscreen
                        .toggle(&window, self.ctrl.state.prefs.fullscreen_display, now);
                    self.ctrl.state.is_fullscreen = self.fullscreen.is_active;
                }
                if toggle_float {
                    self.ctrl.state.is_floating_window = !self.ctrl.state.is_floating_window;
                    FullscreenController::apply_floating_mode(
                        &window,
                        self.ctrl.state.is_floating_window,
                        self.ctrl.state.prefs.pin_floating_window,
                    );
                }
                if toggle_overlay {
                    FullscreenController::apply_overlay_click_through(
                        &window,
                        self.ctrl.state.prefs.overlay_enabled,
                    );
                }

                window.request_redraw();
            }
            _ => {}
        }
    }
}

#[cfg(feature = "desktop")]
fn pollster_block_on<F: std::future::Future>(fut: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("Failed to create transient init runtime")
        .block_on(fut)
}

#[cfg(feature = "desktop")]
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if run_cli_mode(&args) {
        return;
    }

    install_panic_hook();
    init_tracing();

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("Failed to start Tokio runtime");

    let event_loop = winit::event_loop::EventLoop::new().expect("Failed to create EventLoop");
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);

    let mut app = AfterglowApp::new(runtime.handle().clone());
    if let Err(err) = event_loop.run_app(&mut app) {
        eprintln!("Afterglow event loop exited with error: {err}");
    }
}

#[cfg(not(feature = "desktop"))]
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if !run_cli_mode(&args) {
        eprintln!("Built without 'desktop' feature. Run with --self-check, --list-systems, --list-presets, or --diagnose-track.");
    }
}
