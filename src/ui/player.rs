use egui::{CornerRadius, Frame, Margin, RichText, ScrollArea, Stroke};

use crate::app::application::{format_mm_ss, AppController};
use crate::app::state::OverlayPlacement;
use crate::graphics::renderer::to_color32;
use crate::media::metadata::PlayerChoice;

pub fn render_inspector(ui: &mut egui::Ui, ctrl: &mut AppController) {
    let theme = ctrl.state.resolved_theme();
    ScrollArea::vertical().id_salt("inspector_scroll").show(ui, |ui| {
        ui.label(
            RichText::new("MEDIA SOURCE")
                .size(11.0)
                .strong()
                .color(to_color32(theme.text_secondary)),
        );
        ui.add_space(4.0);
        egui::ComboBox::from_id_salt("player_choice")
            .selected_text(ctrl.state.prefs.player_choice.label())
            .show_ui(ui, |ui| {
                for ch in PlayerChoice::SELECTABLE {
                    if ui
                        .selectable_label(ctrl.state.prefs.player_choice == ch, ch.label())
                        .clicked()
                    {
                        ctrl.state.prefs.player_choice = ch;
                        ctrl.state.mark_prefs_dirty(ctrl.uptime());
                    }
                }
            });
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "Spotify: {} · Apple Music: {}",
                ctrl.state.spotify_state.label(),
                ctrl.state.music_state.label()
            ))
            .size(11.0)
            .color(to_color32(theme.text_secondary)),
        );
        if let Some(note) = &ctrl.state.media_error_note {
            ui.label(RichText::new(note).size(10.5).color(to_color32(theme.accent)));
        }

        ui.add_space(10.0);
        Frame::new()
            .fill(to_color32(theme.card_bg))
            .corner_radius(CornerRadius::same(10))
            .stroke(Stroke::new(1.0, to_color32(theme.border)))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                if let Some(snap) = &ctrl.state.active_snapshot {
                    ui.label(RichText::new(&snap.title).strong().color(to_color32(theme.text_primary)));
                    ui.label(RichText::new(&snap.artist).size(12.0).color(to_color32(theme.text_secondary)));
                    if !snap.album.is_empty() {
                        ui.label(RichText::new(&snap.album).size(11.0).color(to_color32(theme.text_secondary)));
                    }
                    if let Some(bpm) = snap.track_bpm {
                        ui.label(RichText::new(format!("{bpm:.0} BPM")).size(11.0).color(to_color32(theme.accent)));
                    }
                } else {
                    ui.label(RichText::new("Preview Reel").strong().color(to_color32(theme.text_primary)));
                    ui.label(RichText::new("Afterglow Studio").size(12.0).color(to_color32(theme.text_secondary)));
                }
            });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Refresh").clicked() {
                ctrl.force_refresh_lyrics();
            }
            if ui.button("Import").clicked() {
                ctrl.import_lyrics_file();
            }
            if ui.button("Edit LRC").clicked() {
                ctrl.open_lrc_editor();
            }
        });
        if ui.button("Index Lyrics Folder…").clicked() {
            ctrl.pick_lyrics_folder();
        }

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(6.0);
        ui.label(
            RichText::new("SYNC OFFSET")
                .size(11.0)
                .strong()
                .color(to_color32(theme.text_secondary)),
        );
        let mut offset = ctrl.state.current_offset();
        if ui
            .add(egui::Slider::new(&mut offset, -5.0..=5.0).suffix(" s"))
            .changed()
        {
            ctrl.set_current_offset(offset, ctrl.uptime());
        }
        ui.checkbox(
            &mut ctrl.state.prefs.auto_bluetooth_delay,
            "Auto Bluetooth latency (+0.20 s)",
        );
        if ui
            .checkbox(&mut ctrl.state.prefs.keep_display_awake, "Keep display awake")
            .changed()
        {
            ctrl.state.mark_prefs_dirty(ctrl.uptime());
        }

        ui.add_space(8.0);
        ui.label(
            RichText::new("OVERLAY PLACEMENT")
                .size(11.0)
                .strong()
                .color(to_color32(theme.text_secondary)),
        );
        ui.horizontal(|ui| {
            for p in OverlayPlacement::ALL {
                if ui
                    .selectable_label(ctrl.state.prefs.overlay_placement == p, p.label())
                    .clicked()
                {
                    ctrl.state.prefs.overlay_placement = p;
                    ctrl.state.mark_prefs_dirty(ctrl.uptime());
                }
            }
        });

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(6.0);
        ui.label(
            RichText::new("LYRICS TIMELINE")
                .size(11.0)
                .strong()
                .color(to_color32(theme.text_secondary)),
        );
        ui.add_space(4.0);
        let cur_pos = ctrl.current_position();
        if let Some(doc) = ctrl.state.current_document().cloned() {
            for line in &doc.lines {
                let active = (cur_pos - line.start).abs() < 2.2 && cur_pos >= line.start - 0.1;
                let txt = format!("{}  {}", format_mm_ss(line.start), line.text);
                if ui
                    .selectable_label(
                        active,
                        RichText::new(txt).size(11.5).color(to_color32(if active {
                            theme.accent
                        } else {
                            theme.text_primary
                        })),
                    )
                    .clicked()
                {
                    ctrl.seek_to(line.start);
                }
            }
        } else {
            ui.label(RichText::new(&ctrl.state.lyrics_status).size(11.5).color(to_color32(theme.text_secondary)));
        }
    });
}
