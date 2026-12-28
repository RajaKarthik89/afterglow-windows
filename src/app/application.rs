use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::animations::choreography::PreviewLyricsEngine;
use crate::animations::classic_styles::{
    build_cinema_scene, build_classic_style_scene, build_float_scene, build_flow_scene,
    build_minimal_scene, build_pulse_scene, AnimationEngineKind,
};
use crate::animations::kinetic_typography::{
    build_kinetic_typography_scene, AudioReactiveTypographySignals, LyricExperienceMode,
};
use crate::animations::motion_graphics::build_motion_system_scene;
use crate::animations::music_director::{MusicStructureAnalyzer, MusicalSection};
use crate::animations::notification_flow::build_notification_flow_scene;
use crate::animations::presets::{build_preset_scene, PresetRenderContext};
use crate::animations::rendering::DrawList;
use crate::app::configuration::{save_imported_lyrics, save_preferences};
#[cfg(feature = "desktop")]
use crate::app::configuration::{
    app_data_dir, load_imported_lyrics, load_preferences, CredentialStore, KEY_CIDER,
    KEY_MUSIXMATCH,
};
use crate::app::state::AppState;
use crate::audio::windows_audio::WindowsAudioCapture;
#[cfg(feature = "desktop")]
use crate::graphics::album_artwork::ArtworkPalette;
use crate::graphics::album_artwork::{ArtworkTextureCache, RgbaImageBuffer};
use crate::lyrics::folder_scanner::load_sidecar_document;
#[cfg(feature = "desktop")]
use crate::lyrics::folder_scanner::read_lyrics_folder;
use crate::lyrics::lrc_parser::LrcParser;
#[cfg(feature = "desktop")]
use crate::lyrics::lyrics_manager::LyricsDiagnosticsReport;
use crate::lyrics::matching::TrackMatcher;
use crate::lyrics::models::{LyricDocument, LyricTiming};
#[cfg(feature = "desktop")]
use crate::lyrics::multilingual::LyricsLanguageDetector;
use crate::lyrics::synchronization::LyricsSynchronizer;
use crate::media::media_detection::MediaBackend;
use crate::media::metadata::PlaybackSnapshot;
use crate::media::windows_gsmtc::WindowsGsmtcBackend;
use crate::utils::logging::DiagnosticsLog;
use crate::utils::math::Size;

#[cfg(feature = "desktop")]
pub enum BgEvent {
    LyricsLoaded {
        track_epoch: u64,
        result: crate::lyrics::lyrics_manager::UniversalLyricsResult,
        report: LyricsDiagnosticsReport,
    },
    ArtworkLoaded {
        key: String,
        buffer: RgbaImageBuffer,
        palette: ArtworkPalette,
    },
    SearchFinished {
        query: String,
        results: Vec<LyricDocument>,
    },
}

pub struct AppController {
    pub state: AppState,
    pub sync: LyricsSynchronizer,
    pub media: WindowsGsmtcBackend,
    pub audio: WindowsAudioCapture,
    pub artwork_cache: ArtworkTextureCache,
    pub current_artwork: Option<RgbaImageBuffer>,
    pub custom_bg_image: Option<RgbaImageBuffer>,
    pub custom_bg_key: String,
    started_at: Instant,
    last_frame_at: Instant,
    last_poll_at: f64,
    #[cfg(feature = "desktop")]
    bg_rx: std::sync::mpsc::Receiver<BgEvent>,
    #[cfg(feature = "desktop")]
    bg_tx: std::sync::mpsc::Sender<BgEvent>,
    #[cfg(feature = "desktop")]
    runtime: tokio::runtime::Handle,
    #[cfg(feature = "desktop")]
    http: reqwest::Client,
    #[cfg(feature = "desktop")]
    lyrics_cache: std::sync::Arc<tokio::sync::Mutex<crate::lyrics::cache::UniversalLyricsCache>>,
    #[cfg(feature = "desktop")]
    provider_health: std::sync::Arc<tokio::sync::Mutex<crate::lyrics::providers::ProviderHealthTracker>>,
}

impl AppController {
    #[cfg(feature = "desktop")]
    pub fn new(runtime: tokio::runtime::Handle) -> Self {
        let mut state = AppState::default();
        state.prefs = load_preferences();
        state.imported_lyrics = load_imported_lyrics();
        state.musixmatch_key_present = CredentialStore::read(KEY_MUSIXMATCH).is_some();
        state.cider_token_present = CredentialStore::read(KEY_CIDER).is_some();
        if let Some(folder) = state.prefs.lyrics_folder.clone() {
            state.local_library = read_lyrics_folder(Path::new(&folder));
        }

        let mut custom_bg_image = None;
        let mut custom_bg_key = String::new();
        if let Some(path) = state.prefs.background.custom_image_path.clone() {
            if let Ok(bytes) = std::fs::read(&path) {
                if let Some(buf) = crate::graphics::album_artwork::decode_image_bytes(&bytes) {
                    custom_bg_image = Some(buf);
                    custom_bg_key = path;
                }
            }
        }

        let mut sync = LyricsSynchronizer::default();
        sync.auto_bluetooth_delay = state.prefs.auto_bluetooth_delay;
        let bt = WindowsAudioCapture::is_bluetooth_output();
        state.is_bluetooth_output = bt;
        sync.refresh_latency(bt);

        let mut audio = WindowsAudioCapture::new();
        audio.backend = state.prefs.audio_backend;
        audio.mode = state.prefs.audio_mode;
        if cfg!(windows) {
            audio.start();
        }

        let (bg_tx, bg_rx) = std::sync::mpsc::channel();
        let http = reqwest::Client::builder()
            .user_agent("AfterglowWindows/1.0 (+https://github.com/afterglow)")
            .timeout(std::time::Duration::from_secs(12))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        let cache = crate::lyrics::cache::UniversalLyricsCache::load_from_disk(
            &crate::app::configuration::lyrics_cache_path(),
        );
        let now = Instant::now();
        Self {
            state,
            sync,
            media: WindowsGsmtcBackend::new(),
            audio,
            artwork_cache: ArtworkTextureCache::default(),
            current_artwork: None,
            custom_bg_image,
            custom_bg_key,
            started_at: now,
            last_frame_at: now,
            last_poll_at: -10.0,
            bg_rx,
            bg_tx,
            runtime,
            http,
            lyrics_cache: std::sync::Arc::new(tokio::sync::Mutex::new(cache)),
            provider_health: std::sync::Arc::new(tokio::sync::Mutex::new(
                crate::lyrics::providers::ProviderHealthTracker::default(),
            )),
        }
    }

    pub fn uptime(&self) -> f64 {
        self.started_at.elapsed().as_secs_f64()
    }

    pub fn tick(&mut self) {
        let now_inst = Instant::now();
        let dt = (now_inst - self.last_frame_at).as_secs_f64().clamp(0.0, 0.1);
        self.last_frame_at = now_inst;
        let uptime = self.uptime();

        if self.state.using_sample_preview && self.state.sample_playing {
            self.state.sample_position =
                PreviewLyricsEngine::looped_position(self.state.sample_position + dt);
        }

        self.state.audio_frame = self.audio.mailbox.read();

        if let Some((_, expires)) = &self.state.toast_message {
            if uptime >= *expires {
                self.state.toast_message = None;
            }
        }

        #[cfg(feature = "desktop")]
        self.drain_bg_events();

        if uptime - self.last_poll_at >= 0.5 {
            self.last_poll_at = uptime;
            self.poll_media(uptime);
        }

        if self.state.dirty_prefs && uptime - self.state.last_prefs_edit >= 0.18 {
            self.state.dirty_prefs = false;
            if let Err(err) = save_preferences(&self.state.prefs) {
                DiagnosticsLog::shared().record(format!("Settings save error: {err}"));
            }
        }
    }

    fn poll_media(&mut self, uptime: f64) {
        let prev = self.state.active_snapshot.as_ref().map(|s| s.player);
        let result = self.media.poll_sessions(self.state.prefs.player_choice, prev);
        self.state.spotify_state = result.spotify_state;
        self.state.music_state = result.music_state;
        self.state.active_sessions_count = result.active_sessions_count;
        self.state.media_error_note = result.error_note;

        let Some(snap) = result.snapshot else {
            return;
        };

        let id = snap.identity();
        let changed = id != self.state.last_track_identity;
        self.sync.auto_bluetooth_delay = self.state.prefs.auto_bluetooth_delay;
        self.sync.sync_snapshot(&snap, uptime);
        self.state.active_snapshot = Some(snap.clone());
        self.state.using_sample_preview = false;

        if changed {
            self.state.last_track_identity = id.clone();
            self.state.track_epoch = self.state.track_epoch.wrapping_add(1);
            self.state.manual_position = None;
            self.state.active_document = None;
            self.state.is_instrumental = false;
            self.state.recent_motion_systems.clear();
            DiagnosticsLog::shared().record(format!(
                "Track changed: {} — {} ({})",
                snap.artist,
                snap.title,
                snap.player.label()
            ));
            self.load_artwork_for(&snap);
            self.resolve_lyrics_for(&snap);
        }
    }

    fn load_artwork_for(&mut self, snap: &PlaybackSnapshot) {
        let key = format!("{}:{}", snap.player.label(), snap.identity());
        self.state.artwork_key = key.clone();

        #[cfg(feature = "desktop")]
        if let Some(bytes) = snap.artwork_bytes.clone() {
            let tx = self.bg_tx.clone();
            self.runtime.spawn_blocking(move || {
                if let Some(buf) = crate::graphics::album_artwork::decode_image_bytes(&bytes) {
                    let pal = ArtworkPalette::extract_from_rgba(&buf.pixels, buf.width, buf.height);
                    let _ = tx.send(BgEvent::ArtworkLoaded {
                        key,
                        buffer: buf,
                        palette: pal,
                    });
                }
            });
            return;
        }
        #[cfg(feature = "desktop")]
        if let Some(url) = snap.artwork_url.clone() {
            if url.starts_with("http") {
                let client = self.http.clone();
                let tx = self.bg_tx.clone();
                self.runtime.spawn(async move {
                    if let Ok(resp) = client.get(&url).send().await {
                        if let Ok(bytes) = resp.bytes().await {
                            if let Some(buf) =
                                crate::graphics::album_artwork::decode_image_bytes(&bytes)
                            {
                                let pal = ArtworkPalette::extract_from_rgba(
                                    &buf.pixels,
                                    buf.width,
                                    buf.height,
                                );
                                let _ = tx.send(BgEvent::ArtworkLoaded {
                                    key,
                                    buffer: buf,
                                    palette: pal,
                                });
                            }
                        }
                    }
                });
            }
        }
    }

    pub fn resolve_lyrics_for(&mut self, snap: &PlaybackSnapshot) {
        let mut local_candidate = None;
        #[cfg(feature = "desktop")]
        let mut sidecar_status = "No local audio file path".to_string();
        if let Some(file_path) = snap.local_file_path.as_deref() {
            if let Some(doc) = load_sidecar_document(Path::new(file_path), snap) {
                #[cfg(feature = "desktop")]
                {
                    sidecar_status = format!("Found sidecar ({})", doc.timing.label());
                }
                local_candidate = Some(doc);
            } else {
                #[cfg(feature = "desktop")]
                {
                    sidecar_status = "No adjacent sidecar file".to_string();
                }
            }
        }

        let mut all_local = Vec::new();
        all_local.extend(self.state.imported_lyrics.iter().cloned());
        all_local.extend(self.state.local_library.iter().cloned());
        #[cfg(feature = "desktop")]
        let mut local_library_status = "No match in local library".to_string();
        if let Some(lib_match) = TrackMatcher::match_track(snap, &all_local).cloned() {
            #[cfg(feature = "desktop")]
            {
                local_library_status = format!("Matched local ({})", lib_match.timing.label());
            }
            if local_candidate
                .as_ref()
                .map(|c| lib_match.timing.rank() > c.timing.rank())
                .unwrap_or(true)
            {
                local_candidate = Some(lib_match);
            }
        }

        if let Some(ref doc) = local_candidate {
            self.state.active_document = Some(doc.clone());
            self.state.section_analysis =
                Some(MusicStructureAnalyzer::analyze(doc, snap.track_bpm));
            self.state.lyrics_status = format!("{} · {}", doc.source_name, doc.timing.label());
        } else {
            self.state.lyrics_status = "Searching providers…".to_string();
        }

        #[cfg(feature = "desktop")]
        {
            self.state.is_loading_lyrics = true;
            let track_epoch = self.state.track_epoch;
            let client = self.http.clone();
            let cache = self.lyrics_cache.clone();
            let health = self.provider_health.clone();
            let track = snap.clone();
            let lrclib_on = self.state.prefs.lrclib_enabled;
            let ovh_on = self.state.prefs.lyrics_ovh_enabled;
            let enrich = self.state.prefs.enrich_isrc;
            let offline = self.state.prefs.offline_only;
            let mx_key = CredentialStore::read(KEY_MUSIXMATCH).unwrap_or_default();
            let cider_tok = CredentialStore::read(KEY_CIDER).unwrap_or_default();
            let tx = self.bg_tx.clone();
            let lang = LyricsLanguageDetector::detect(&snap.title, &snap.artist, &snap.album, snap.track_genre.as_deref(), None);

            self.runtime.spawn(async move {
                let res = crate::lyrics::lyrics_manager::resolve_remote_lyrics(
                    &client,
                    &cache,
                    &health,
                    &track,
                    local_candidate,
                    lrclib_on,
                    ovh_on,
                    &mx_key,
                    &cider_tok,
                    enrich,
                    offline,
                    false,
                )
                .await;
                let _ = cache
                    .lock()
                    .await
                    .save_to_disk(&crate::app::configuration::lyrics_cache_path());
                let doc = res.document.as_ref();
                let report = LyricsDiagnosticsReport {
                    source_app: track.player.label().to_string(),
                    title: track.title.clone(),
                    artist: track.artist.clone(),
                    album: track.album.clone(),
                    genre: track.track_genre.clone(),
                    duration: track.duration,
                    isrc: res.diagnostics.resolved_isrc.clone(),
                    isrc_source: res.diagnostics.isrc_source.clone(),
                    detected_language: lang,
                    sidecar_status,
                    local_library_status,
                    cache_status: res.diagnostics.cache_status.clone(),
                    providers_queried: res.diagnostics.attempted_providers.clone(),
                    attempts: res.diagnostics.attempts.clone(),
                    winning_provider: res.diagnostics.winning_provider.clone(),
                    winning_source_name: doc.map(|d| d.source_name.clone()),
                    lyrics_available: doc.is_some(),
                    lyrics_script: doc.map(|d| {
                        LyricsLanguageDetector::detect_script(
                            &d.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" "),
                        )
                    }),
                    line_count: doc.map(|d| d.lines.len()).unwrap_or(0),
                    word_mark_count: doc
                        .map(|d| d.lines.iter().map(|l| l.words.len()).sum())
                        .unwrap_or(0),
                    timestamp_status: doc
                        .map(|d| d.timing.label().to_string())
                        .unwrap_or_else(|| "None".to_string()),
                    confidence: res.diagnostics.confidence,
                    confidence_summary: res.diagnostics.confidence_summary.clone(),
                    final_result: if res.instrumental {
                        "Instrumental".to_string()
                    } else if let Some(d) = doc {
                        format!("Loaded {} ({})", d.timing.label(), d.source_name)
                    } else {
                        "Unavailable".to_string()
                    },
                    failure_reason: res.diagnostics.failure_reason.clone(),
                };
                let _ = tx.send(BgEvent::LyricsLoaded {
                    track_epoch,
                    result: res,
                    report,
                });
            });
        }
    }

    #[cfg(feature = "desktop")]
    fn drain_bg_events(&mut self) {
        while let Ok(ev) = self.bg_rx.try_recv() {
            match ev {
                BgEvent::LyricsLoaded {
                    track_epoch,
                    result,
                    report,
                } => {
                    if track_epoch != self.state.track_epoch {
                        continue;
                    }
                    self.state.is_loading_lyrics = false;
                    self.state.is_instrumental = result.instrumental;
                    self.state.last_diagnostics = Some(report);
                    if let Some(doc) = result.document {
                        let bpm = self.state.active_snapshot.as_ref().and_then(|s| s.track_bpm);
                        self.state.section_analysis =
                            Some(MusicStructureAnalyzer::analyze(&doc, bpm));
                        self.state.lyrics_status = format!("{} · {}", doc.source_name, doc.timing.label());
                        self.state.active_document = Some(doc);
                    } else if result.instrumental {
                        self.state.lyrics_status = "Instrumental track".to_string();
                    } else {
                        self.state.lyrics_status = result
                            .diagnostics
                            .failure_reason
                            .unwrap_or_else(|| "Lyrics unavailable".to_string());
                    }
                }
                BgEvent::ArtworkLoaded {
                    key,
                    buffer,
                    palette,
                } => {
                    if key == self.state.artwork_key {
                        self.current_artwork = Some(buffer);
                        self.state.artwork_palette = Some(palette);
                    }
                }
                BgEvent::SearchFinished { query, results } => {
                    if query == self.state.search_query {
                        self.state.search_results = results;
                        self.state.is_searching = false;
                    }
                }
            }
        }
    }

    pub fn active_backdrop_source(&self) -> Option<(String, &RgbaImageBuffer)> {
        if let Some(ref bg) = self.custom_bg_image {
            return Some((self.custom_bg_key.clone(), bg));
        }
        if let Some(ref art) = self.current_artwork {
            return Some((self.state.artwork_key.clone(), art));
        }
        None
    }

    pub fn current_position(&self) -> f64 {
        if let Some(m) = self.state.manual_position {
            return m;
        }
        if self.state.using_sample_preview {
            self.state.sample_position
        } else {
            self.sync
                .position_at(self.uptime(), self.state.current_offset())
        }
    }

    pub fn render_stage_draw_list(&mut self, size: Size) -> DrawList {
        let pos = self.current_position();
        let clock = self.uptime();
        let stage = self.state.build_stage_data(pos, clock, size);
        let mut draw = DrawList::new();
        let rm = self.state.prefs.reduced_motion;

        match self.state.prefs.experience_mode {
            LyricExperienceMode::KineticPro => {
                let is_chorus = self
                    .state
                    .section_analysis
                    .as_ref()
                    .and_then(|a| stage.current_line_index().map(|i| a.meta(i).section == MusicalSection::Chorus))
                    .unwrap_or(false);
                let audio_sig = AudioReactiveTypographySignals {
                    rms: self.state.audio_frame.rms as f32,
                    bass: self.state.audio_frame.bass as f32,
                    mid: self.state.audio_frame.mid as f32,
                    high: self.state.audio_frame.high as f32,
                    vocal: self.state.audio_frame.vocal_presence as f32,
                    beat_pulse: self.state.audio_frame.beat_intensity as f32,
                };
                build_kinetic_typography_scene(
                    &stage,
                    &self.state.prefs.kinetic_settings,
                    audio_sig,
                    is_chorus,
                    rm,
                    &mut draw,
                );
            }
            LyricExperienceMode::NotificationFlow => {
                build_notification_flow_scene(
                    &stage,
                    &self.state.prefs.notification_settings,
                    self.state.audio_frame.beat_intensity,
                    self.state.audio_frame.bass as f32,
                    rm,
                    &mut draw,
                );
            }
            LyricExperienceMode::Engines => match self.state.prefs.engine {
                AnimationEngineKind::Motion30 => {
                    let ctx = self.state.build_motion_context(stage);
                    build_motion_system_scene(&ctx, &mut draw);
                }
                AnimationEngineKind::Presets => {
                    let beat_pulse = self
                        .state
                        .section_analysis
                        .as_ref()
                        .map(|a| {
                            MusicStructureAnalyzer::beat_pulse(
                                stage.position,
                                a.estimated_beat_interval,
                                true,
                            )
                        })
                        .unwrap_or(0.0)
                        .max(self.state.audio_frame.beat_intensity as f64);
                    let ctx = PresetRenderContext {
                        preset: self.state.prefs.active_preset,
                        stage,
                        music_aware: self.state.prefs.music_aware_presets,
                        section_analysis: self.state.section_analysis.clone(),
                        beat_pulse,
                        speed_multiplier: self.state.prefs.motion_speed,
                        intensity: self.state.prefs.motion_intensity,
                        reduced_motion: rm,
                    };
                    build_preset_scene(&ctx, &mut draw);
                }
                AnimationEngineKind::Kinetic => {
                    build_classic_style_scene(self.state.prefs.active_style, &stage, &mut draw);
                }
                AnimationEngineKind::Flow => build_flow_scene(&stage, &mut draw),
                AnimationEngineKind::Cinema => build_cinema_scene(&stage, &mut draw),
                AnimationEngineKind::Float => build_float_scene(&stage, &mut draw),
                AnimationEngineKind::Pulse => build_pulse_scene(&stage, &mut draw),
                AnimationEngineKind::Minimal => build_minimal_scene(&stage, &mut draw),
            },
        }
        draw
    }

    pub fn toggle_play_pause(&mut self) {
        if self.state.using_sample_preview {
            self.state.sample_playing = !self.state.sample_playing;
        } else {
            let target = self
                .state
                .active_snapshot
                .as_ref()
                .map(|s| s.player)
                .unwrap_or(self.state.prefs.player_choice);
            self.media.toggle_play_pause(target);
        }
    }

    pub fn next_track(&mut self) {
        if !self.state.using_sample_preview {
            let target = self
                .state
                .active_snapshot
                .as_ref()
                .map(|s| s.player)
                .unwrap_or(self.state.prefs.player_choice);
            self.media.next_track(target);
        }
    }

    pub fn previous_track(&mut self) {
        if !self.state.using_sample_preview {
            let target = self
                .state
                .active_snapshot
                .as_ref()
                .map(|s| s.player)
                .unwrap_or(self.state.prefs.player_choice);
            self.media.previous_track(target);
        }
    }

    pub fn seek_to(&mut self, seconds: f64) {
        let pos = seconds.max(0.0);
        if self.state.using_sample_preview {
            self.state.sample_position = PreviewLyricsEngine::looped_position(pos);
        } else {
            let target = self
                .state
                .active_snapshot
                .as_ref()
                .map(|s| s.player)
                .unwrap_or(self.state.prefs.player_choice);
            self.sync.apply_seek(pos, self.uptime());
            self.media.seek(target, pos);
        }
    }

    pub fn force_refresh_lyrics(&mut self) {
        if let Some(snap) = self.state.active_snapshot.clone() {
            self.resolve_lyrics_for(&snap);
            self.state.show_toast("Refreshing lyrics…", self.uptime());
        }
    }

    pub fn open_lrc_editor(&mut self) {
        let draft = self
            .state
            .current_document()
            .map(|d| d.export_lrc())
            .unwrap_or_else(|| "[00:00.00] New lyric line\n".to_string());
        self.state.editor_draft = draft;
        self.state.editor_message = None;
        self.state.show_lrc_editor = true;
    }

    pub fn save_lrc_editor(&mut self) {
        let (title, artist, album) = if let Some(s) = &self.state.active_snapshot {
            (s.title.clone(), s.artist.clone(), Some(s.album.clone()))
        } else {
            ("Edited Track".to_string(), "Unknown".to_string(), None)
        };
        let doc = LrcParser::parse(&self.state.editor_draft, &title, &artist, "Edited")
            .with_metadata(album, None, None, None);
        let bpm = self.state.active_snapshot.as_ref().and_then(|s| s.track_bpm);
        self.state.section_analysis = Some(MusicStructureAnalyzer::analyze(&doc, bpm));
        self.state.active_document = Some(doc.clone());
        self.state.using_sample_preview = false;
        self.state.imported_lyrics.push(doc);
        let _ = save_imported_lyrics(&self.state.imported_lyrics);
        self.state.editor_message = Some("Saved to local library".to_string());
        self.state.show_lrc_editor = false;
        self.state.show_toast("Lyrics updated", self.uptime());
    }

    #[cfg(feature = "desktop")]
    pub fn pick_custom_background(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"])
            .pick_file()
        {
            if let Ok(bytes) = std::fs::read(&path) {
                if let Some(buf) = crate::graphics::album_artwork::decode_image_bytes(&bytes) {
                    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("png");
                    let dest_dir = app_data_dir();
                    let _ = std::fs::create_dir_all(&dest_dir);
                    let dest = dest_dir.join(format!("custom_background.{ext}"));
                    let _ = std::fs::write(&dest, &bytes);
                    let dest_s = dest.to_string_lossy().to_string();
                    self.custom_bg_image = Some(buf);
                    self.custom_bg_key = dest_s.clone();
                    self.state.prefs.background.custom_image_path = Some(dest_s);
                    self.state.prefs.background.source_mode =
                        crate::graphics::backgrounds::BackgroundSourceMode::OriginalImage;
                    self.state.mark_prefs_dirty(self.uptime());
                    self.state.show_toast("Background image updated", self.uptime());
                }
            }
        }
    }

    pub fn clear_custom_background(&mut self) {
        if let Some(old) = self.state.prefs.background.custom_image_path.take() {
            let _ = std::fs::remove_file(PathBuf::from(old));
        }
        self.custom_bg_image = None;
        self.custom_bg_key.clear();
        self.state.mark_prefs_dirty(self.uptime());
    }

    #[cfg(feature = "desktop")]
    pub fn pick_lyrics_folder(&mut self) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            let docs = read_lyrics_folder(&folder);
            let count = docs.len();
            self.state.local_library = docs;
            self.state.prefs.lyrics_folder = Some(folder.to_string_lossy().to_string());
            self.state.mark_prefs_dirty(self.uptime());
            self.state.show_toast(format!("Indexed {count} lyric files"), self.uptime());
        }
    }

    #[cfg(feature = "desktop")]
    pub fn import_lyrics_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Lyrics", &["lrc", "ttml", "srt", "vtt", "txt"])
            .pick_file()
        {
            let snap = PlaybackSnapshot {
                player: crate::media::metadata::PlayerChoice::Automatic,
                source_app_id: None,
                title: path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Imported")
                    .to_string(),
                artist: "Unknown".to_string(),
                album: String::new(),
                position: 0.0,
                duration: 0.0,
                is_playing: false,
                track_identifier: None,
                isrc: None,
                artwork_url: None,
                artwork_bytes: None,
                track_bpm: None,
                track_genre: None,
                track_year: None,
                local_file_path: Some(path.to_string_lossy().to_string()),
                updated_at: 0.0,
            };
            if let Some(doc) = load_sidecar_document(&path, &snap) {
                self.state.active_document = Some(doc.clone());
                self.state.using_sample_preview = false;
                self.state.imported_lyrics.push(doc);
                let _ = save_imported_lyrics(&self.state.imported_lyrics);
                self.state.show_toast("Imported lyric file", self.uptime());
            }
        }
    }

    pub fn flush_prefs(&mut self) {
        if self.state.dirty_prefs {
            self.state.dirty_prefs = false;
            let _ = save_preferences(&self.state.prefs);
        }
    }

    pub fn active_shader_mode(&self, draw: &DrawList) -> Option<i32> {
        if self.state.prefs.background.source_mode
            == crate::graphics::backgrounds::BackgroundSourceMode::OriginalImage
            && self.active_backdrop_source().is_some()
        {
            return None;
        }
        draw.shader_mode
    }
}

pub fn format_mm_ss(seconds: f64) -> String {
    let clamped = seconds.max(0.0).floor() as u64;
    let m = clamped / 60;
    let s = clamped % 60;
    format!("{m:02}:{s:02}")
}

pub fn timing_is_synced(doc: Option<&LyricDocument>) -> bool {
    doc.map(|d| d.timing != LyricTiming::Plain).unwrap_or(false)
}
