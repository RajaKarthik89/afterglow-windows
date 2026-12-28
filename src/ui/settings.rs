use egui::{RichText, ScrollArea, Window};

use crate::animations::kinetic_typography::{KineticFontWeightChoice, KineticTypographyPresetID};
use crate::animations::notification_flow::NotificationBackgroundStyle;
use crate::animations::primitives::{MotionCameraMode, MotionMaterialID};
use crate::animations::semantic_motion::{ArtDirectionProfile, CompositionMode};
use crate::app::application::AppController;
use crate::app::configuration::{CredentialStore, KEY_CIDER, KEY_MUSIXMATCH};
use crate::app::state::{DisplayChoice, PreferencesTab};
use crate::audio::audio_detection::{AudioCaptureBackend, AudioMonitoringMode};
use crate::graphics::backgrounds::{BackgroundMotionMode, BackgroundPosition, BackgroundSourceMode};
use crate::graphics::theme::AppThemeID;
use crate::utils::logging::DiagnosticsLog;

pub fn render_preferences_modal(ctx: &egui::Context, ctrl: &mut AppController) {
    let mut open = ctrl.state.show_preferences;
    Window::new("Afterglow Preferences")
        .open(&mut open)
        .default_size([720.0, 500.0])
        .resizable(true)
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for tab in PreferencesTab::ALL {
                    if ui
                        .selectable_label(ctrl.state.prefs_tab == tab, tab.label())
                        .clicked()
                    {
                        ctrl.state.prefs_tab = tab;
                    }
                }
            });
            ui.separator();
            ScrollArea::vertical().id_salt("prefs_body").show(ui, |ui| {
                let mut changed = false;
                match ctrl.state.prefs_tab {
                    PreferencesTab::Diagnostics => {
                        if let Some(report) = &ctrl.state.last_diagnostics {
                            ui.code(report.formatted_text());
                        } else {
                            ui.label("No track lookup has run yet. Play a track in Spotify, Apple Music, or browser.");
                        }
                        ui.separator();
                        ui.label(RichText::new("Recent runtime log").strong());
                        for line in DiagnosticsLog::shared().snapshot().into_iter().rev().take(40) {
                            ui.label(RichText::new(line).monospace().size(11.0));
                        }
                    }
                    PreferencesTab::Sources => {
                        ui.label("Audio Loopback Backend (local FFT only, zero recording)");
                        for b in [AudioCaptureBackend::WasapiLoopback, AudioCaptureBackend::Off] {
                            if ui.selectable_label(ctrl.state.prefs.audio_backend == b, b.label()).clicked() {
                                ctrl.state.prefs.audio_backend = b;
                                ctrl.audio.backend = b;
                                changed = true;
                            }
                        }
                        ui.separator();
                        for m in AudioMonitoringMode::ALL {
                            if ui.selectable_label(ctrl.state.prefs.audio_mode == m, m.label()).clicked() {
                                ctrl.state.prefs.audio_mode = m;
                                ctrl.audio.mode = m;
                                changed = true;
                            }
                        }
                        ui.separator();
                        ui.label(format!("Status: {}", ctrl.audio.status_note));
                        ui.label(format!(
                            "RMS {:.2} · Bass {:.2} · Mid {:.2} · High {:.2} · Beat {:.2}",
                            ctrl.state.audio_frame.rms,
                            ctrl.state.audio_frame.bass,
                            ctrl.state.audio_frame.mid,
                            ctrl.state.audio_frame.high,
                            ctrl.state.audio_frame.beat_intensity,
                        ));
                    }
                    PreferencesTab::Playground => {
                        changed |= ui.checkbox(&mut ctrl.state.prefs.auto_director, "Auto Director 2.0").changed();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.semantic_motion, "Semantic phrase motion").changed();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.music_aware_presets, "Music-aware presets").changed();
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.motion_speed, 0.4..=2.2).text("Speed")).changed();
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.motion_intensity, 0.25..=1.8).text("Intensity")).changed();
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.motion_depth, 0.0..=1.8).text("Depth")).changed();
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Material:");
                            for m in MotionMaterialID::ALL {
                                if ui.selectable_label(ctrl.state.prefs.material == m, m.label()).clicked() {
                                    ctrl.state.prefs.material = m;
                                    changed = true;
                                }
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Camera:");
                            for c in MotionCameraMode::ALL {
                                if ui.selectable_label(ctrl.state.prefs.camera_mode == c, c.label()).clicked() {
                                    ctrl.state.prefs.camera_mode = c;
                                    changed = true;
                                }
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Composition:");
                            for c in CompositionMode::ALL {
                                if ui.selectable_label(ctrl.state.prefs.composition == c, c.label()).clicked() {
                                    ctrl.state.prefs.composition = c;
                                    changed = true;
                                }
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Art Profile:");
                            for p in ArtDirectionProfile::ALL {
                                if ui.selectable_label(ctrl.state.prefs.art_profile == p, p.label()).clicked() {
                                    ctrl.state.prefs.art_profile = p;
                                    changed = true;
                                }
                            }
                        });
                    }
                    PreferencesTab::Typography => {
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.font_size, 24.0..=96.0).text("Base font size")).changed();
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.text_scale, 0.6..=1.8).text("Text scale")).changed();
                        ui.separator();
                        ui.label("Kinetic Pro Settings");
                        egui::ComboBox::from_id_salt("kp_preset")
                            .selected_text(ctrl.state.prefs.kinetic_settings.preset.label())
                            .show_ui(ui, |ui| {
                                for p in KineticTypographyPresetID::ALL {
                                    if ui.selectable_label(ctrl.state.prefs.kinetic_settings.preset == p, p.label()).clicked() {
                                        ctrl.state.prefs.kinetic_settings.preset = p;
                                        changed = true;
                                    }
                                }
                            });
                        ui.horizontal_wrapped(|ui| {
                            for w in KineticFontWeightChoice::ALL {
                                if ui.selectable_label(ctrl.state.prefs.kinetic_settings.font_weight == w, w.label()).clicked() {
                                    ctrl.state.prefs.kinetic_settings.font_weight = w;
                                    changed = true;
                                }
                            }
                        });
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.kinetic_settings.blur_strength, 0.0..=2.0).text("Blur strength")).changed();
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.kinetic_settings.glow_intensity, 0.0..=2.0).text("Glow intensity")).changed();
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.kinetic_settings.particle_density, 0.0..=1.6).text("Particle density")).changed();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.kinetic_settings.audio_reactive, "Audio-reactive").changed();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.kinetic_settings.chorus_escalation, "Chorus escalation").changed();
                    }
                    PreferencesTab::Notification => {
                        changed |= ui.checkbox(&mut ctrl.state.prefs.notification_settings.show_five_cards, "Show 5 stacked cards (off = 3 cards)").changed();
                        for style in NotificationBackgroundStyle::ALL {
                            if ui.selectable_label(ctrl.state.prefs.notification_settings.background_style == style, style.label()).clicked() {
                                ctrl.state.prefs.notification_settings.background_style = style;
                                changed = true;
                            }
                        }
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.notification_settings.card_corner_radius, 8.0..=42.0).text("Corner radius")).changed();
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.notification_settings.card_opacity, 0.2..=1.0).text("Card opacity")).changed();
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.notification_settings.glow_intensity, 0.0..=2.0).text("Glow intensity")).changed();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.notification_settings.word_illumination, "Active word illumination").changed();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.notification_settings.music_reactive_bounce, "Music-reactive bounce").changed();
                    }
                    PreferencesTab::Search => {
                        ui.label("Search lyrics across configured providers");
                        ui.text_edit_singleline(&mut ctrl.state.search_query);
                        ui.horizontal(|ui| {
                            if ui.button("Clear Results").clicked() {
                                ctrl.state.search_results.clear();
                            }
                            if ui.button("Open LRC Editor").clicked() {
                                ctrl.open_lrc_editor();
                            }
                        });
                        for doc in &ctrl.state.search_results {
                            ui.label(format!("{} — {} ({})", doc.artist, doc.title, doc.timing.label()));
                        }
                    }
                    PreferencesTab::Media => {
                        ui.label("Windows GlobalSystemMediaTransportControls (GSMTC)");
                        ui.label("Supports Spotify Desktop, Apple Music for Windows, Chrome, Edge, Firefox, VLC, and SMTC apps.");
                        ui.separator();
                        ui.label("BYO API keys (stored in Windows Credential Manager, never in settings.json):");
                        ui.horizontal(|ui| {
                            ui.label(format!(
                                "Musixmatch API key: {}",
                                if ctrl.state.musixmatch_key_present { "Stored" } else { "Not set" }
                            ));
                            if ctrl.state.musixmatch_key_present && ui.button("Clear").clicked() {
                                let _ = CredentialStore::delete(KEY_MUSIXMATCH);
                                ctrl.state.musixmatch_key_present = false;
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(format!(
                                "Cider Local token: {}",
                                if ctrl.state.cider_token_present { "Stored" } else { "Not set" }
                            ));
                            if ctrl.state.cider_token_present && ui.button("Clear").clicked() {
                                let _ = CredentialStore::delete(KEY_CIDER);
                                ctrl.state.cider_token_present = false;
                            }
                        });
                        ui.separator();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.lrclib_enabled, "LRCLIB (synced + word-synced)").changed();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.lyrics_ovh_enabled, "Lyrics.ovh (plain fallback)").changed();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.enrich_isrc, "MusicBrainz ISRC enrichment").changed();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.offline_only, "Offline-only mode").changed();
                    }
                    PreferencesTab::Appearance => {
                        ui.label("Studio Theme");
                        ui.horizontal_wrapped(|ui| {
                            for t in AppThemeID::ALL {
                                if ui.selectable_label(ctrl.state.prefs.theme == t, t.label()).clicked() {
                                    ctrl.state.prefs.theme = t;
                                    changed = true;
                                }
                            }
                        });
                        ui.separator();
                        ui.label("Background Image & Artwork");
                        ui.horizontal(|ui| {
                            if ui.button("Choose Background Image…").clicked() {
                                ctrl.pick_custom_background();
                            }
                            if ctrl.state.prefs.background.custom_image_path.is_some()
                                && ui.button("Remove Custom Image").clicked()
                            {
                                ctrl.clear_custom_background();
                            }
                        });
                        ui.horizontal(|ui| {
                            for m in BackgroundSourceMode::ALL {
                                if ui.selectable_label(ctrl.state.prefs.background.source_mode == m, m.label()).clicked() {
                                    ctrl.state.prefs.background.source_mode = m;
                                    changed = true;
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            for p in BackgroundPosition::ALL {
                                if ui.selectable_label(ctrl.state.prefs.background.position == p, p.label()).clicked() {
                                    ctrl.state.prefs.background.position = p;
                                    changed = true;
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            for m in BackgroundMotionMode::ALL {
                                if ui.selectable_label(ctrl.state.prefs.background.motion == m, m.label()).clicked() {
                                    ctrl.state.prefs.background.motion = m;
                                    changed = true;
                                }
                            }
                        });
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.background.blur_px, 0.0..=40.0).text("Blur (px)")).changed();
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.background.darkness, 0.0..=0.90).text("Darkness")).changed();
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.background.opacity, 0.05..=1.0).text("Opacity")).changed();
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.background.vignette, 0.0..=1.0).text("Vignette")).changed();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.background.show_film_grain, "Film grain overlay").changed();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.background.show_ambient_particles, "Ambient particles").changed();
                    }
                    PreferencesTab::Presentation => {
                        changed |= ui.checkbox(&mut ctrl.state.prefs.reduced_motion, "Reduced motion").changed();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.keep_display_awake, "Keep display awake during playback").changed();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.track_notifications, "Track change notifications").changed();
                        changed |= ui.checkbox(&mut ctrl.state.prefs.pin_floating_window, "Pin floating window on top").changed();
                        changed |= ui.add(egui::Slider::new(&mut ctrl.state.prefs.overlay_opacity, 0.2..=1.0).text("Overlay opacity")).changed();
                    }
                    PreferencesTab::Displays => {
                        ui.label("Fullscreen Monitor");
                        let mon_count = ctrl.state.available_monitors.len();
                        for i in 0..mon_count {
                            let choice = if i == 0 { DisplayChoice::Primary } else { DisplayChoice::Index(i) };
                            if ui
                                .selectable_label(ctrl.state.prefs.fullscreen_display == choice, &ctrl.state.available_monitors[i])
                                .clicked()
                            {
                                ctrl.state.prefs.fullscreen_display = choice;
                                changed = true;
                            }
                        }
                        ui.separator();
                        ui.label("Overlay Monitor");
                        if ui.selectable_label(ctrl.state.prefs.overlay_display == DisplayChoice::All, "All displays").clicked() {
                            ctrl.state.prefs.overlay_display = DisplayChoice::All;
                            changed = true;
                        }
                        if ui.selectable_label(ctrl.state.prefs.overlay_display == DisplayChoice::Primary, "Primary display").clicked() {
                            ctrl.state.prefs.overlay_display = DisplayChoice::Primary;
                            changed = true;
                        }
                    }
                    PreferencesTab::Library => {
                        ui.label(format!(
                            "Indexed local folder files: {} · Imported/edited: {}",
                            ctrl.state.local_library.len(),
                            ctrl.state.imported_lyrics.len()
                        ));
                        if let Some(dir) = &ctrl.state.prefs.lyrics_folder {
                            ui.label(RichText::new(dir).monospace().size(11.0));
                        }
                        ui.horizontal(|ui| {
                            if ui.button("Choose Lyrics Folder…").clicked() {
                                ctrl.pick_lyrics_folder();
                            }
                            if ui.button("Import Lyric File…").clicked() {
                                ctrl.import_lyrics_file();
                            }
                        });
                    }
                }
                if changed {
                    ctrl.state.mark_prefs_dirty(ctrl.uptime());
                }
            });
        });
    ctrl.state.show_preferences = open;
}

pub fn render_diagnostics_modal(ctx: &egui::Context, ctrl: &mut AppController) {
    let mut open = ctrl.state.show_diagnostics_sheet;
    Window::new("Lyrics Diagnostics")
        .open(&mut open)
        .default_size([560.0, 440.0])
        .show(ctx, |ui| {
            ScrollArea::vertical().id_salt("diag_modal").show(ui, |ui| {
                if let Some(report) = &ctrl.state.last_diagnostics {
                    ui.code(report.formatted_text());
                    if ui.button("Copy Report").clicked() {
                        ctx.copy_text(report.formatted_text());
                        ctrl.state.show_toast("Diagnostics copied", ctrl.uptime());
                    }
                } else {
                    ui.label("Play a track to generate diagnostics.");
                }
                ui.separator();
                for entry in DiagnosticsLog::shared().snapshot().into_iter().rev().take(60) {
                    ui.label(RichText::new(entry).monospace().size(11.0));
                }
            });
        });
    ctrl.state.show_diagnostics_sheet = open;
}

pub fn render_lrc_editor_modal(ctx: &egui::Context, ctrl: &mut AppController) {
    let mut open = ctrl.state.show_lrc_editor;
    Window::new("LRC Editor")
        .open(&mut open)
        .default_size([600.0, 460.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Insert Current Timestamp").clicked() {
                    let pos = ctrl.current_position().max(0.0);
                    let m = (pos / 60.0).floor() as u32;
                    let s = pos % 60.0;
                    ctrl.state.editor_draft.push_str(&format!("[{m:02}:{s:05.2}] "));
                }
                if ui.button("Save to Library").clicked() {
                    ctrl.save_lrc_editor();
                }
            });
            ui.separator();
            ScrollArea::vertical().id_salt("lrc_editor_scroll").show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut ctrl.state.editor_draft)
                        .desired_rows(20)
                        .desired_width(f32::INFINITY)
                        .font(egui::TextStyle::Monospace),
                );
            });
        });
    ctrl.state.show_lrc_editor = open;
}
