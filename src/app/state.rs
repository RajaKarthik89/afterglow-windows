use std::collections::HashMap;

use crate::animations::choreography::{PreviewLyricsEngine, RenderChoreography, RenderStageData};
use crate::animations::classic_styles::{AnimationEngineKind, StyleID};
use crate::animations::kinetic_typography::{LyricExperienceMode, KineticTypographySettings};
use crate::animations::motion_graphics::MotionSystemContext;
use crate::animations::music_director::{MusicStructureAnalyzer, SectionAnalysis};
use crate::animations::notification_flow::NotificationFlowSettings;
use crate::animations::presets::AnimationPresetID;
use crate::animations::primitives::{MotionCameraMode, MotionMaterialID};
use crate::animations::semantic_motion::{
    AnimationDirector, ArtDirectionProfile, CompositionMode, MotionDirectorDecision,
    MotionSystemID, VisualSequence,
};
use crate::audio::audio_analysis::AudioAnalysisFrame;
use crate::audio::audio_detection::{AudioCaptureBackend, AudioMonitoringMode};
use crate::graphics::album_artwork::ArtworkPalette;
use crate::graphics::backgrounds::BackgroundAppearanceSettings;
use crate::graphics::theme::{AppThemeID, StudioThemeTokens};
use crate::lyrics::lyrics_manager::LyricsDiagnosticsReport;
use crate::lyrics::models::{LyricDocument, LyricTiming};
use crate::media::metadata::{MediaSessionState, PlaybackSnapshot, PlayerChoice};
use crate::utils::math::Size;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum OverlayPlacement {
    Top,
    Center,
    Bottom,
}

impl OverlayPlacement {
    pub const ALL: [Self; 3] = [Self::Top, Self::Center, Self::Bottom];

    pub fn label(self) -> &'static str {
        match self {
            Self::Top => "Top",
            Self::Center => "Center",
            Self::Bottom => "Bottom",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DisplayChoice {
    Primary,
    All,
    Index(usize),
}

impl DisplayChoice {
    pub fn label(self) -> String {
        match self {
            Self::Primary => "Primary display".to_string(),
            Self::All => "All displays".to_string(),
            Self::Index(i) => format!("Display {}", i + 1),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PreferencesTab {
    Diagnostics,
    Sources,
    Playground,
    Typography,
    Notification,
    Search,
    Media,
    Appearance,
    Presentation,
    Displays,
    Library,
}

impl PreferencesTab {
    pub const ALL: [Self; 11] = [
        Self::Diagnostics,
        Self::Sources,
        Self::Playground,
        Self::Typography,
        Self::Notification,
        Self::Search,
        Self::Media,
        Self::Appearance,
        Self::Presentation,
        Self::Displays,
        Self::Library,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Diagnostics => "Diagnostics",
            Self::Sources => "Sources",
            Self::Playground => "Playground",
            Self::Typography => "Typography",
            Self::Notification => "Notification",
            Self::Search => "Search",
            Self::Media => "Windows Media",
            Self::Appearance => "Appearance",
            Self::Presentation => "Presentation",
            Self::Displays => "Displays",
            Self::Library => "Library",
        }
    }
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AppPreferences {
    pub experience_mode: LyricExperienceMode,
    pub engine: AnimationEngineKind,
    pub active_system: MotionSystemID,
    pub active_preset: AnimationPresetID,
    pub active_style: StyleID,
    pub material: MotionMaterialID,
    pub camera_mode: MotionCameraMode,
    pub composition: CompositionMode,
    pub art_profile: ArtDirectionProfile,
    pub sequence_name: Option<String>,
    pub auto_director: bool,
    pub semantic_motion: bool,
    pub music_aware_presets: bool,
    pub motion_speed: f64,
    pub motion_intensity: f64,
    pub motion_depth: f64,
    pub kinetic_settings: KineticTypographySettings,
    pub notification_settings: NotificationFlowSettings,
    pub theme: AppThemeID,
    pub background: BackgroundAppearanceSettings,
    pub player_choice: PlayerChoice,
    pub font_size: f64,
    pub text_scale: f64,
    pub font_name: String,
    pub reduced_motion: bool,
    pub keep_display_awake: bool,
    pub auto_bluetooth_delay: bool,
    pub overlay_enabled: bool,
    pub overlay_placement: OverlayPlacement,
    pub overlay_opacity: f32,
    pub overlay_display: DisplayChoice,
    pub fullscreen_display: DisplayChoice,
    pub lrclib_enabled: bool,
    pub lyrics_ovh_enabled: bool,
    pub enrich_isrc: bool,
    pub offline_only: bool,
    pub show_sidebar: bool,
    pub show_inspector: bool,
    pub audio_backend: AudioCaptureBackend,
    pub audio_mode: AudioMonitoringMode,
    pub per_track_offsets: HashMap<String, f64>,
    pub lyrics_folder: Option<String>,
    pub track_notifications: bool,
    pub pin_floating_window: bool,
}

impl Default for AppPreferences {
    fn default() -> Self {
        Self {
            experience_mode: LyricExperienceMode::Engines,
            engine: AnimationEngineKind::Motion30,
            active_system: MotionSystemID::LiquidTypography,
            active_preset: AnimationPresetID::WordSlam,
            active_style: StyleID::Constellation,
            material: MotionMaterialID::Auto,
            camera_mode: MotionCameraMode::Auto,
            composition: CompositionMode::Immersive,
            art_profile: ArtDirectionProfile::Auto,
            sequence_name: None,
            auto_director: true,
            semantic_motion: true,
            music_aware_presets: true,
            motion_speed: 1.0,
            motion_intensity: 1.0,
            motion_depth: 1.0,
            kinetic_settings: KineticTypographySettings::default(),
            notification_settings: NotificationFlowSettings::default(),
            theme: AppThemeID::WarmPaper,
            background: BackgroundAppearanceSettings::default(),
            player_choice: PlayerChoice::Automatic,
            font_size: 52.0,
            text_scale: 1.0,
            font_name: "Segoe UI".to_string(),
            reduced_motion: false,
            keep_display_awake: true,
            auto_bluetooth_delay: true,
            overlay_enabled: false,
            overlay_placement: OverlayPlacement::Bottom,
            overlay_opacity: 0.90,
            overlay_display: DisplayChoice::Primary,
            fullscreen_display: DisplayChoice::Primary,
            lrclib_enabled: true,
            lyrics_ovh_enabled: true,
            enrich_isrc: true,
            offline_only: false,
            show_sidebar: true,
            show_inspector: true,
            audio_backend: AudioCaptureBackend::WasapiLoopback,
            audio_mode: AudioMonitoringMode::Automatic,
            per_track_offsets: HashMap::new(),
            lyrics_folder: None,
            track_notifications: false,
            pin_floating_window: false,
        }
    }
}

pub struct AppState {
    pub prefs: AppPreferences,
    pub dirty_prefs: bool,
    pub last_prefs_edit: f64,
    pub active_snapshot: Option<PlaybackSnapshot>,
    pub spotify_state: MediaSessionState,
    pub music_state: MediaSessionState,
    pub active_sessions_count: usize,
    pub media_error_note: Option<String>,
    pub active_document: Option<LyricDocument>,
    pub sample_document: LyricDocument,
    pub using_sample_preview: bool,
    pub is_instrumental: bool,
    pub is_loading_lyrics: bool,
    pub lyrics_status: String,
    pub local_library: Vec<LyricDocument>,
    pub imported_lyrics: Vec<LyricDocument>,
    pub search_query: String,
    pub search_results: Vec<LyricDocument>,
    pub is_searching: bool,
    pub track_epoch: u64,
    pub last_track_identity: String,
    pub sample_playing: bool,
    pub sample_position: f64,
    pub manual_position: Option<f64>,
    pub artwork_key: String,
    pub artwork_palette: Option<ArtworkPalette>,
    pub section_analysis: Option<SectionAnalysis>,
    pub recent_motion_systems: Vec<MotionSystemID>,
    pub last_director_decision: Option<MotionDirectorDecision>,
    pub last_diagnostics: Option<LyricsDiagnosticsReport>,
    pub audio_frame: AudioAnalysisFrame,
    pub is_bluetooth_output: bool,
    pub is_fullscreen: bool,
    pub is_floating_window: bool,
    pub show_preferences: bool,
    pub prefs_tab: PreferencesTab,
    pub show_diagnostics_sheet: bool,
    pub show_lrc_editor: bool,
    pub editor_draft: String,
    pub editor_message: Option<String>,
    pub toast_message: Option<(String, f64)>,
    pub available_monitors: Vec<String>,
    pub musixmatch_key_present: bool,
    pub cider_token_present: bool,
}

impl Default for AppState {
    fn default() -> Self {
        let sample = PreviewLyricsEngine::sample_document();
        let analysis = MusicStructureAnalyzer::analyze(&sample, None);
        Self {
            prefs: AppPreferences::default(),
            dirty_prefs: false,
            last_prefs_edit: 0.0,
            active_snapshot: None,
            spotify_state: MediaSessionState::NotRunning,
            music_state: MediaSessionState::NotRunning,
            active_sessions_count: 0,
            media_error_note: None,
            active_document: None,
            sample_document: sample,
            using_sample_preview: true,
            is_instrumental: false,
            is_loading_lyrics: false,
            lyrics_status: "Preview mode — play music in Spotify, Apple Music, or browser".to_string(),
            local_library: Vec::new(),
            imported_lyrics: Vec::new(),
            search_query: String::new(),
            search_results: Vec::new(),
            is_searching: false,
            track_epoch: 0,
            last_track_identity: String::new(),
            sample_playing: true,
            sample_position: 0.0,
            manual_position: None,
            artwork_key: String::new(),
            artwork_palette: None,
            section_analysis: Some(analysis),
            recent_motion_systems: Vec::new(),
            last_director_decision: None,
            last_diagnostics: None,
            audio_frame: AudioAnalysisFrame::silent(),
            is_bluetooth_output: false,
            is_fullscreen: false,
            is_floating_window: false,
            show_preferences: false,
            prefs_tab: PreferencesTab::Appearance,
            show_diagnostics_sheet: false,
            show_lrc_editor: false,
            editor_draft: String::new(),
            editor_message: None,
            toast_message: None,
            available_monitors: vec!["Primary display".to_string()],
            musixmatch_key_present: false,
            cider_token_present: false,
        }
    }
}

impl AppState {
    pub fn mark_prefs_dirty(&mut self, uptime: f64) {
        self.dirty_prefs = true;
        self.last_prefs_edit = uptime;
    }

    pub fn resolved_theme(&self) -> StudioThemeTokens {
        StudioThemeTokens::resolve(self.prefs.theme, self.artwork_palette.as_ref())
    }

    pub fn current_document(&self) -> Option<&LyricDocument> {
        if self.using_sample_preview {
            Some(&self.sample_document)
        } else {
            self.active_document.as_ref()
        }
    }

    pub fn current_offset(&self) -> f64 {
        let Some(snap) = &self.active_snapshot else {
            return 0.0;
        };
        self.prefs
            .per_track_offsets
            .get(&snap.identity())
            .copied()
            .unwrap_or(0.0)
    }

    pub fn set_current_offset(&mut self, offset: f64, uptime: f64) {
        if let Some(snap) = &self.active_snapshot {
            let clamped = offset.clamp(-5.0, 5.0);
            self.prefs.per_track_offsets.insert(snap.identity(), clamped);
            self.mark_prefs_dirty(uptime);
        }
    }

    pub fn build_stage_data(&self, position: f64, clock: f64, size: Size) -> RenderStageData {
        let theme = self.resolved_theme();
        let doc = self.current_document();
        let lines = doc.map(RenderChoreography::build_lines).unwrap_or_default();
        let is_plain = doc.map(|d| d.timing == LyricTiming::Plain).unwrap_or(false);
        let duration = if self.using_sample_preview {
            PreviewLyricsEngine::LOOP_DURATION
        } else {
            self.active_snapshot
                .as_ref()
                .map(|s| s.duration)
                .filter(|&d| d > 0.1)
                .or_else(|| lines.last().map(|l| l.end))
                .unwrap_or(1.0)
        };
        let (title, artist, source_label) = if self.using_sample_preview {
            (
                PreviewLyricsEngine::SAMPLE_TITLE.to_string(),
                PreviewLyricsEngine::SAMPLE_ARTIST.to_string(),
                "Built-in preview".to_string(),
            )
        } else if let Some(s) = &self.active_snapshot {
            (
                s.title.clone(),
                s.artist.clone(),
                doc.map(|d| d.source_name.clone()).unwrap_or_else(|| s.player.label().to_string()),
            )
        } else {
            ("No Track".to_string(), "Afterglow".to_string(), "Idle".to_string())
        };
        RenderStageData {
            lines,
            position,
            clock,
            size,
            font_size: self.prefs.font_size,
            text_scale: self.prefs.text_scale,
            font_name: self.prefs.font_name.clone(),
            text: theme.stage_text,
            accent: theme.accent,
            secondary: theme.stage_secondary,
            is_sample: self.using_sample_preview,
            is_plain,
            source_label,
            track_title: title,
            track_artist: artist,
            progress: (position / duration.max(1.0)).clamp(0.0, 1.0),
        }
    }

    pub fn build_motion_context(&mut self, stage: RenderStageData) -> MotionSystemContext {
        let beat_pulse = if let Some(analysis) = &self.section_analysis {
            let playing = self.using_sample_preview && self.sample_playing
                || self
                    .active_snapshot
                    .as_ref()
                    .map(|s| s.is_playing)
                    .unwrap_or(false);
            let lyric_pulse = MusicStructureAnalyzer::beat_pulse(
                stage.position,
                analysis.estimated_beat_interval,
                playing,
            );
            lyric_pulse.max(self.audio_frame.beat_intensity as f64)
        } else {
            self.audio_frame.beat_intensity as f64
        };

        let mut system = self.prefs.active_system;
        let mut secondary = None;
        let mut decision = None;

        if let Some(line) = stage.current_line() {
            let analysis = self.section_analysis.as_ref();
            let meta = analysis
                .map(|a| a.meta(line.index))
                .unwrap_or_else(|| crate::animations::music_director::AnalyzedLineMeta {
                    index: line.index,
                    section: crate::animations::music_director::MusicalSection::Unknown,
                    intensity: 0.55,
                    has_explicit_tag: false,
                    word_density: 2.0,
                    is_repeated: false,
                });
            let seq = self
                .prefs
                .sequence_name
                .as_deref()
                .and_then(VisualSequence::by_name);
            let upcoming = stage.lines.get(line.index + 1).map(|l| l.text.as_str());
            let d = AnimationDirector::decide(
                line,
                &meta,
                stage.lines.len(),
                self.prefs.art_profile,
                self.active_snapshot
                    .as_ref()
                    .and_then(|s| s.track_genre.as_deref()),
                self.prefs.active_system,
                self.prefs.auto_director,
                self.prefs.semantic_motion,
                seq.as_ref(),
                analysis.map(|a| a.has_confident_sections).unwrap_or(false),
                self.active_snapshot.as_ref().and_then(|s| s.track_bpm),
                (beat_pulse * 0.6 + self.audio_frame.rms as f64 * 0.4).clamp(0.0, 1.0),
                upcoming,
                &self.recent_motion_systems,
                self.prefs.composition,
            );
            if self.recent_motion_systems.last() != Some(&d.primary_system) {
                self.recent_motion_systems.push(d.primary_system);
                if self.recent_motion_systems.len() > 6 {
                    self.recent_motion_systems.remove(0);
                }
            }
            system = d.primary_system;
            secondary = d.secondary_system;
            decision = Some(d);
        }
        self.last_director_decision = decision.clone();

        MotionSystemContext {
            system,
            secondary_system: secondary,
            stage,
            material: self.prefs.material,
            camera_mode: self.prefs.camera_mode,
            composition: self.prefs.composition,
            profile: self.prefs.art_profile,
            speed: self.prefs.motion_speed,
            intensity: self.prefs.motion_intensity,
            depth: self.prefs.motion_depth,
            beat_pulse,
            spectrum_bands: self.audio_frame.spectrum.map(|v| v as f32),
            bass_energy: self.audio_frame.bass as f32,
            vocal_energy: self.audio_frame.vocal_presence as f32,
            reduced_motion: self.prefs.reduced_motion,
            director_decision: decision,
        }
    }

    pub fn cycle_visual(&mut self, delta: isize, uptime: f64) {
        match self.prefs.experience_mode {
            LyricExperienceMode::KineticPro => {
                self.prefs.kinetic_settings.preset =
                    self.prefs.kinetic_settings.preset.cycle(delta);
            }
            LyricExperienceMode::NotificationFlow => {
                self.prefs.notification_settings.show_five_cards =
                    !self.prefs.notification_settings.show_five_cards;
            }
            LyricExperienceMode::Engines => match self.prefs.engine {
                AnimationEngineKind::Motion30 => {
                    self.prefs.auto_director = false;
                    self.prefs.active_system = self.prefs.active_system.cycle(delta);
                }
                AnimationEngineKind::Presets => {
                    self.prefs.active_preset = self.prefs.active_preset.cycle(delta);
                }
                AnimationEngineKind::Kinetic => {
                    self.prefs.active_style = self.prefs.active_style.cycle(delta);
                }
                _ => {
                    let idx = AnimationEngineKind::ALL
                        .iter()
                        .position(|&e| e == self.prefs.engine)
                        .unwrap_or(0) as isize;
                    let len = AnimationEngineKind::ALL.len() as isize;
                    self.prefs.engine =
                        AnimationEngineKind::ALL[((idx + delta).rem_euclid(len)) as usize];
                }
            },
        }
        self.mark_prefs_dirty(uptime);
    }

    pub fn show_toast(&mut self, message: impl Into<String>, uptime: f64) {
        self.toast_message = Some((message.into(), uptime + 2.6));
    }
}
