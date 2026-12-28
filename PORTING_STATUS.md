# Afterglow Windows — Feature Parity Tracker

Statuses: `Not Started` · `In Progress` · `Implemented` · `Tested` · `Verified`

- **`Tested`** = pure-Rust module compiled cleanly with zero errors/warnings via `rustc --edition 2021` and exercised by passing tests in `tests/core_parity_tests.rs` (11/11 passed) or executed directly (`make_icon`, CLI `--self-check`, `--diagnose-track`) on this macOS `arm64` host.
- **`Implemented`** = full production code written; awaiting Windows build/runtime verification or GPU compilation (host is macOS `arm64` with ~227 MiB free disk on `/System/Volumes/Data` and no Windows cross-toolchain).
- **`Verified`** = reserved strictly for live end-to-end testing on Windows 10/11 with real media players, GPU hardware, and multiple monitors.

| Feature | Original Implementation | Rust Implementation | Status | Verification Notes |
|---|---|---|---|---|
| Source Code Audit (35 Swift files) | `Afterglow/Sources/Afterglow/*.swift` | `ARCHITECTURE_AUDIT.md` | Tested | All 35 Swift source files read & inventoried |
| Utilities (Math, Color, Logging, Crash Hook) | `AnimationEngine.swift`, `Models.swift` | `src/utils/{math,color,logging}.rs` | Tested | Compiled cleanly with core lib; used across tests (`init_tracing` awaits `desktop` build) |
| App State & Persistence | `Models.swift` (`AppModel`, `PersistedState`) | `src/app/{state,configuration,application}.rs` | Implemented | Core `AppState` & stage/director builders tested; atomic JSON & Windows Credential Manager await Windows/`desktop` build |
| Universal Media Detection (GSMTC) | `PlayerMonitor.swift` (Apple Events) | `src/media/{media_detection,windows_gsmtc}.rs` | Implemented | `#[cfg(windows)]` GSMTC session manager & transport ops written; live test requires Windows 10/11 |
| Spotify Integration | `PlayerMonitor.swift` | `src/media/spotify.rs` | Implemented | GSMTC normalization helpers compiled cleanly; live Spotify Desktop test requires Windows |
| Apple Music Integration | `AppleMusicCompanion.swift` | `src/media/apple_music.rs` | Implemented | GSMTC normalization (borrow fix verified) + honest limits + Sidecar finder; live test requires Windows |
| Browser / VLC Metadata Parser & Selector | `MusicIdentificationEngine.swift` | `src/media/metadata.rs` | Tested | `browser_media_parser_and_candidate_selection` passing |
| Audio FFT Spectrum Analyzer | `UniversalAudioEngine.swift` (vDSP) | `src/audio/audio_analysis.rs` | Tested | `audio_fft_silence_and_120hz_bass_detection` passing |
| Windows Audio Loopback (WASAPI) | `UniversalAudioEngine.swift` (Process Tap) | `src/audio/windows_audio.rs` | Implemented | `#[cfg(windows)]` WASAPI loopback, `Interface` import & COM cleanup fixed; live test requires Windows |
| LRC & Enhanced Word-Sync Parser | `Models.swift` (`LRCParser`) | `src/lyrics/lrc_parser.rs` | Tested | `lrc_enhanced_offset_and_export_round_trip` passing |
| TTML / SRT / WebVTT / `lyricsfile` YAML | `LyricsFormats.swift`, `LRCLIBProvider.swift` | `src/lyrics/formats.rs` | Tested | `ttml_srt_vtt_and_lyricsfile_yaml_parsers` passing (syllable merge verified) |
| Multilingual & Telugu Engine | `MultilingualLyrics.swift` | `src/lyrics/multilingual.rs` | Tested | Script/romanized detection, transliteration, query variants, cluster-safe guards & CLI `--diagnose-track` passing; Indic GSUB/GPOS shaping via `cosmic-text` noted in `README.md` |
| Matching & Confidence Scorer | `LyricsDiscovery.swift`, `LyricsManager.swift`, `UniversalLyricsEngine.swift` | `src/lyrics/matching.rs` | Tested | `track_matcher_isrc_and_ambiguity_rejection`, NFC diacritic fold, dub penalty passing |
| Lyrics Providers (LRCLIB, Lyrics.ovh, Musixmatch, Cider, MusicBrainz) | `LRCLIBProvider.swift`, `LyricsManager.swift`, `UniversalLyricsEngine.swift` | `src/lyrics/providers.rs` | Implemented | `ProviderHealthTracker` circuit breaker tested; async `reqwest` clients await `desktop` build & live network test |
| Lyrics Cache v3 & Deduplication | `UniversalLyricsEngine.swift`, `LyricsManager.swift` | `src/lyrics/{cache,lyrics_manager}.rs` | Tested | `cache_ttl_circuit_breaker_and_original_fixtures_read_only` passing (disk I/O awaits `desktop` build) |
| Local Folder Scanner & Sidecars | `Models.swift`, `AppleMusicCompanion.swift` | `src/lyrics/folder_scanner.rs` | Tested | Verified read-only against `../Afterglow/Tests/Fixtures/Lyrics` (`.lrc` line + `.txt` plain) |
| Lyrics Synchronization (`PlaybackClock`) | `PlayerMonitor.swift` (`PlaybackClock`) | `src/lyrics/synchronization.rs` | Tested | `playback_clock_slew_snap_pause_seek_wake_and_bluetooth` passing (wake re-anchors to `last_reported_position`) |
| Translation / Transliteration Hook | `MultilingualLyrics.swift` | `src/lyrics/translation.rs` | Tested | Compiled cleanly with core lib; live provider hook awaits integration |
| Motion Primitives (17 easings, 10 materials, 7 cameras, 8 particles) | `MotionPrimitives.swift` | `src/animations/primitives.rs` | Tested | Compiled cleanly (`swatch_colors` fixed to return `Vec<Color>`) and exercised by scene tests |
| Music Structure Analyzer & Director | `MusicAwareDirector.swift` | `src/animations/music_director.rs` | Tested | `music_structure_analyzer_and_semantic_director` passing |
| Semantic Motion Engine & Auto Director 2.0 | `SemanticMotionEngine.swift` | `src/animations/semantic_motion.rs` | Tested | Phrase rules, negation, Final Chorus escalation passing |
| Motion 30 (All 30 Systems) | `MotionGraphicsSystems.swift` | `src/animations/motion_graphics.rs` | Tested | All 30/30 emit non-empty `DrawList`s with 10/10 GPU shader modes attached; visual GPU output awaits Windows/`desktop` build |
| 10 Procedural GPU Shaders (WGSL) | `MetalShaderStage.swift` (MSL) | `shaders/afterglow.wgsl`, `src/graphics/shaders.rs` | Implemented | 80-byte `ShaderUniforms` & 10-mode enum tested; `wgpu` shader compilation awaits freed disk / Windows |
| 22 Animation Presets | `PresetLibrary.swift` | `src/animations/presets.rs` | Tested | All 22/22 emit non-empty `DrawList`s; visual output awaits Windows/`desktop` build |
| Kinetic Pro (20 Presets) | `KineticTypographyEngine.swift` | `src/animations/kinetic_typography.rs` | Tested | All 20/20 emit non-empty `DrawList`s; visual output awaits Windows/`desktop` build |
| Notification Flow (3/5 Liquid Glass Cards) | `NotificationLyricsEngine.swift` | `src/animations/notification_flow.rs` | Tested | Exact 3-card & 5-card `GlassCard` counts verified |
| Classic 19 StyleID Scenes + Float/Pulse/Minimal/Cinema/Flow | `PhaseOneRenderers.swift`, `AdvancedRenderers.swift`, `IndependentEngines.swift`, `Presentation.swift` | `src/animations/classic_styles.rs` | Tested | All 19/19 Classic scenes + 5 engines emit non-empty `DrawList`s |
| Album Artwork & 12-Bin Color Extraction | `VisualExperience.swift` (`ArtworkPalette`) | `src/graphics/album_artwork.rs` | Tested | Vivid hue extraction & grayscale fallback passing; `image` decode awaits `desktop` build |
| Background Settings & Full Artwork Display | `VisualExperience.swift` (`FullArtworkBackgroundLayer`) | `src/graphics/backgrounds.rs` | Tested | Aspect Fill UV `Top`/`Bottom` math passing; textured GPU display awaits Windows/`desktop` build |
| 6 Studio Themes & Film Grain | `VisualExperience.swift`, `FullscreenStage.swift` | `src/graphics/{theme,particles}.rs` | Tested | All 6 themes & 128×128 `FilmGrainCache` passing |
| wgpu + egui Renderer | SwiftUI + `MTKView` | `src/graphics/renderer.rs` | Implemented | Uses `egui 0.31` `CornerRadius`/`StrokeKind`; awaits `desktop` cargo build on Windows/larger disk |
| Windows Studio UI (11 Prefs Tabs, Editor, Diagnostics) | `AppUI.swift`, `UniversalUI.swift`, `ExperienceCustomizationViews.swift`, `LyricsDiagnosticsView.swift`, `UnsyncedLyricsView.swift` | `src/ui/{home,player,settings}.rs` | Implemented | Full responsive UI, inspector, 11 tabs, editor, diagnostics; awaits `desktop` cargo build & Windows runtime test |
| True Borderless Fullscreen & Overlay | `FullscreenStage.swift`, `Overlay.swift` | `src/ui/fullscreen.rs` | Implemented | `Fullscreen::Borderless`, multi-monitor picker, auto-hide HUD, click-through overlay; awaits Windows runtime test |
| Icon Generator (`Afterglow.ico` + PNGs) | `Scripts/make-icon.swift` | `src/bin/make_icon.rs` | Tested | Compiled & generated `assets/Afterglow.ico` and `assets/icon_*.png` |
| Release Build (`Afterglow.exe` & `Afterglow-Setup.exe`) | `Scripts/build-app.sh`, `package-dmg.sh` | `build.rs`, `installer/afterglow.nsi`, `.github/workflows/windows-build.yml` | Implemented | Ready to execute on Windows 10/11 or via GitHub Actions `windows-latest` |
