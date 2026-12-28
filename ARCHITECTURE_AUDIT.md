# Afterglow Windows — Phase 1 Architecture Audit & Migration Report

Date: 2026-12-28  
Original Source of Truth (read-only, untouched): `~/Desktop/afterglow windows/Afterglow`  
Target Directory: `~/Desktop/afterglow windows/afterglow-windows`  
Source Snapshot Audited: commit `01497db` (`Afterglow Universal` v1.0.0) — 35 Swift source files (~23,133 LOC), 1 test suite (`TestMain.swift`, 705 LOC), 2 scripts (`benchmark-lyrics.swift`, `make-icon.swift`), zero external Swift dependencies.

> **Environment note (verified on this host before coding):**  
> This audit and scaffolding are running on **macOS 26.7.2 (`arm64`, Apple Silicon)** with **Rust `1.100.1`** (`aarch64-apple-darwin` target only) and **~493 MiB free disk space** on `/System/Volumes/Data`.  
> Windows cross-compilers (`x86_64-pc-windows-msvc`, `cargo-xwin`, `mingw-w64`, `nsis`) are **not** installed, and the remaining disk space is insufficient for downloading and compiling `wgpu` + `egui` + `windows-rs` (~2.5–6 GB `target/`).  
> Therefore: (1) pure-Rust core modules are compiled and unit-tested directly with `rustc` (zero downloads, minimal temp output), (2) Windows-specific API integrations (`GSMTC`, `WASAPI`, Win32 borderless fullscreen, Credential Manager) and the `wgpu`/`egui` desktop app are implemented faithfully with zero placeholder fakes and paired with a `windows-latest` GitHub Actions workflow + NSIS script to build `Afterglow.exe` and `Afterglow-Setup.exe`, and (3) **no Windows runtime feature is marked `Verified`** until actually compiled and tested on Windows.

---

## 1. Original Project Architecture Report

`Afterglow Universal` is a 100% native macOS Swift 6 (Swift 5 language mode) / SwiftUI / AppKit / Core Text / Core Image / Accelerate vDSP / Metal lyric studio and music visualizer with **zero third-party dependencies**.

### Layer Breakdown

```
Afterglow/Sources/Afterglow/ (35 files, 23,133 lines)
├── Lifecycle & UI Shell (3,404 LOC)
│   ├── AfterglowApp.swift (997)             # NSApplicationDelegate, LSUIElement menu bar item, 8 CLI QA/diagnostic modes
│   ├── AppUI.swift (1,684)                  # MainView (responsive sidebar, header, stage, transport, gallery, inspector), 11-tab SettingsPanel, LRCEditorSheet
│   ├── UniversalUI.swift (471)              # AudioSourcesView (audio capture + spectrum + browser/Shazam probe), VisualPlaygroundView (52-item browser + Auto Director 2.0)
│   └── ExperienceCustomizationViews.swift (229) # Live-preview Kinetic Pro & Notification Flow editors
│
├── Media, Audio & Security (2,163 LOC)
│   ├── PlayerMonitor.swift (683)            # Apple Events polling (Music/Spotify), DistributedNotificationCenter fast sync, PlaybackClock, Bluetooth latency, artwork cache, transport controls
│   ├── AppleMusicCompanion.swift (508)      # CodeSigningInspector, MusicKit metadata/library/ApplicationMusicPlayer, SidecarLyricsFinder
│   ├── UniversalAudioEngine.swift (601)     # Accelerate vDSP FFT (1024-pt Hann, 16 log bands, RMS/peak/bass/mid/high/vocal/flux/transient/beat), Core Audio Process Tap + ScreenCaptureKit fallback
│   ├── MusicIdentificationEngine.swift (305)# Chromium/Safari tab parser + VLC Apple Events + ShazamKit fingerprint hook
│   └── KeychainStore.swift (61)             # macOS Keychain storage for BYO Musixmatch/Cider tokens
│
├── Lyrics, Multilingual & Sync (3,803 LOC)
│   ├── Models.swift (1,986)                 # AppModel (@MainActor ObservableObject), debounced UserDefaults persistence, StyleID/Group, LRCParser, LyricDocument, exportLRC, folder scanner
│   ├── LyricsManager.swift (586)            # TrackTextNormalizer (Unicode NFC, Indic marks, version/dub penalties), ProviderRateLimiter, ProviderHealthTracker circuit breaker, LyricsOvhProvider, LyricsManager dedupe actor
│   ├── UniversalLyricsEngine.swift (1,013)  # LyricsConfidenceScorer, HTTPRetryClient, UniversalLyricsCache (dual-key ISRC/identity LRU 320, v3 schema), MusicBrainzISRCEnricher, LRCLIB/Musixmatch/Cider providers, non-downgrading orchestrator
│   ├── LRCLIBProvider.swift (645)           # LRCLIB /api/get + /api/search client, LyricsFileParser (YAML word-sync syllable merger), legacy cache migration
│   ├── LyricsFormats.swift (246)            # TTMLParser (XMLParser + syllable merging), SubtitleLyricsParser (SRT & WebVTT)
│   ├── LyricsDiscovery.swift (189)          # LyricsSearchQuery, LocalLibraryLyricsProvider, TrackMatcher
│   ├── MultilingualLyrics.swift (1,074)     # LyricsLanguageDetector (script ratios + Telugu markers + NLLanguageRecognizer), TeluguTransliterator, query expansion, phonetic keys, cached TeluguTypography fonts/widths, ProviderAuditCatalog, LyricsDiagnosticsReport & Log
│   ├── LyricsDiagnosticsView.swift (294)    # Diagnostics sheet & embedded tab
│   └── UnsyncedLyricsView.swift (247)       # Scrolling unsynchronized reader & LyricsUnavailableView
│
├── Visual Themes, Artwork, Fullscreen & Overlays (1,746 LOC)
│   ├── VisualExperience.swift (664)         # 6 AppThemeID + StudioThemeTokens, 12-bin vivid hue ArtworkPalette extractor, FullArtworkBackgroundLayer, DynamicArtworkBackdrop, FloatingLyricsCoordinator, TrackNotificationManager
│   ├── FullscreenStage.swift (668)          # ArtworkTextureCache (Core Image blur), FilmGrainCache (128x128 tile), AmbientParticleField, LocalAudioTimelineSource (AVPlayer 60Hz), FullscreenVisualizerCoordinator (NSWindowDelegate state machine), FullscreenVisualizerView + auto-hiding HUD
│   ├── Overlay.swift (109)                  # Multi-display click-through desktop overlay NSPanel (unlocked Spaces only)
│   └── StyleStage.swift (305)               # Windowed stage router (unsynced/unavailable/Flow/Kinetic Pro/Notification Flow/8 engines)
│
└── Animation, Shaders & Motion Graphics Engine (8,844 LOC)
    ├── SemanticMotionEngine.swift (504)     # 6 categories, 30 MotionSystemID, 5 CompositionMode, 9 ArtDirectionProfile, 11 SemanticCue, 6 SemanticEmotion, phrase+negation classifier, 2 VisualSequences, MotionDirectorVariation, AnimationDirector (Auto Director 2.0)
    ├── MotionPrimitives.swift (715)         # 17 MotionEasing curves, 10 MotionMaterialID, 7 MotionCameraMode + MotionCameraRig, MotionPhaseTimeline, MotionTextSplitter, 8 ParticleBehavior + MotionParticleLayer, MotionDepthBackdrop, MotionTypography
    ├── MetalShaderStage.swift (433)         # Runtime-compiled MSL vertex+fragment shader pipeline with 10 procedural GPU modes
    ├── MotionGraphicsSystems.swift (2,315)  # MotionSystemStageHost + all 30 motion graphics systems
    ├── PresetLibrary.swift (1,340)          # 4 categories, 22 AnimationPresetID, PresetRenderContext, PresetStageHost + all 22 presets
    ├── KineticTypographyEngine.swift (777)  # 3 LyricExperienceMode, 6 weights, 20 KineticTypographyPresetID, WordRevealEngine, CharacterAnimationEngine, BlurTransitionEngine, AudioReactiveTypographySignals, ChorusVisualProfile
    ├── NotificationLyricsEngine.swift (491) # 3 NotificationBackgroundStyle, ArtworkColorExtractor, NotificationStackManager, CardTransitionEngine, MusicReactiveCardEngine, GlassMaterialRenderer, 3/5 stacked Liquid Glass cards
    ├── MusicAwareDirector.swift (234)       # 8 MusicalSection, MusicStructureAnalyzer (explicit tags, repeated chorus, real BPM, beatPulse), MusicAwareDirector
    ├── AnimationEngine.swift (465)          # PreviewLyricsEngine (36s 8-line sample reel), RenderChoreography, AnimationMath, WordIcons (CoreGlyphs + NLEmbedding), SpringWordIcon
    ├── IndependentEngines.swift (248)       # 8 AnimationEngineKind + Float, Pulse, Minimal, Cinema engines
    ├── Presentation.swift (183)             # FlowLyricsView (7-line river with word glow)
    ├── PhaseOneRenderers.swift (793)        # Ship, Fisheye, Constellation, Branches
    └── AdvancedRenderers.swift (1,070)      # Web, Codestyle, Silk, Butter, Wall, Slot Machine, Record, Magnetic Rose, Conversation, Money, Map, NotificationScene
```

*(Note: `AppUI.swift` also hosts `SettingsGroup`, `LyricsTimeline`, button styles. `AfterglowApp.swift` adds CLI flags `--diagnose-track`, `--render-telugu`, `--render-experiences-qa`, `--render-bg-qa`, `--render-qa`, `--render-systems`, `--render-presets`, `--render-all`, `--preview`.)*

### Data & Persistence Flow
- **Preferences**: `UserDefaults` (`afterglow.settings.v1`) holding JSON-encoded `PersistedState` (debounced 180 ms for sliders, flushed on quit).
- **Secrets**: `KeychainStore` (`app.afterglow.mac.credentials`) for BYO `musixmatch.apiKey` and `cider.appToken` (never in JSON prefs).
- **Imported/Edited Lyrics**: `~/Library/Application Support/Afterglow/lyrics.json` (atomic writes).
- **Remote Lyrics Cache**: `~/Library/Application Support/Afterglow/lyrics_cache_v2.json` (schema v3, bounded LRU 320 entries, dual-key ISRC + normalized identity/duration, 14d word / 7d line+plain+instrumental / 1h negative miss, max 500 ISRC map entries; migrates legacy `lrclib_cache.json`).
- **Custom Background Image**: `~/Library/Application Support/Afterglow/custom_background_<timestamp>.<ext>`.

### Key Architectural Strengths to Preserve
1. **Honest timing provenance** — Plain text is strictly labeled unsynchronized; word timestamps are never fabricated; external players are honestly labeled as interpolated clock.
2. **Cluster-safe Indic typography** — `TeluguTypography.needsClusterSafeAnimation()` switches character-split animations to word-unit animation for Telugu, Devanagari, Tamil, Kannada, Malayalam, Bengali/Oriya/Gurmukhi/Gujarati, Arabic, and Thai scripts, and disables forced upper/lowercasing, letter tracking, and fake italic.
3. **Dual-key caching + non-downgrading upgrade + circuit breaker** — `word > line > plain`; transient errors never poison the negative cache; 3 consecutive failures trigger a 45 s cooldown.
4. **Decoupled animation context** — `RenderStageData` + `MotionPhaseTimeline` + `PlaybackClock` share a single per-frame timestamp and reset cleanly via `trackEpoch`.

---

## 2. Complete Feature Inventory

| Domain | Feature | Original Behavior |
|---|---|---|
| **Media Detection** | Automatic / Spotify / Music selection | Prefers frontmost playing → any playing → frontmost paused → previous → first valid candidate |
| | Fast sync & polling | `DistributedNotificationCenter` payload fast-sync + 0.5 s adaptive poll + system wake handling |
| | Metadata extracted | Title, artist, album, position, duration, playing state, track ID, artwork URL/embedded bytes, BPM, genre, year, local file path, ISRC |
| | Transport controls | Play/Pause, Next, Previous, Seek, Refresh |
| | Browser / VLC fallback | Cleans YouTube, YouTube Music, SoundCloud, Apple Music Web, Spotify Web tab titles + VLC item name |
| | MusicKit companion | Authorization, library request (≤500), catalog search, ISRC/`hasLyrics`/artwork, `ApplicationMusicPlayer` in-app queue (honestly notes no lyric text API on macOS) |
| **Audio Analysis** | Local FFT capture | 1024-pt Hann-windowed FFT, RMS, peak, bass (0–250 Hz), mid (250–4000 Hz), high (4–16 kHz), vocal (300–3400 Hz), spectral flux, transient, beat intensity, 16 log-spaced bands, silence gating |
| | Process enumeration | Lists active audio client apps excluding self; Automatic / Specific App / System Audio modes |
| | Bluetooth latency | Detects default Bluetooth output and applies optional `+0.20s` compensation |
| **Lyrics Retrieval** | Local folder scanner | Recursive `.lrc`, `.ttml`, `.srt`, `.vtt`, `.txt`; skips hidden/packages/symlinks; 6,000 file cap, 1 MB/file, 50 MB total; prefers timed over plain on collision |
| | Adjacent sidecar finder | Looks up `<audio_stem>.{lrc,ttml,srt,vtt,txt}` next to local audio files |
| | Embedded lyrics check | Reads embedded lyrics tag (timestamped or plain) |
| | LRCLIB provider (priority 100) | `/api/get` (exact & cleaned) + up to 10 query variants on `/api/search`; `lyricsfile` YAML word-sync with syllable merging, enhanced LRC, synced LRC, plain, instrumental |
| | Lyrics.ovh provider (priority 70) | Plain-text fallback only; skipped when synced lyrics already found; `/v1/{artist}/{title}` + `/suggest/{q}` with ISRC |
| | Musixmatch API (priority 90, BYO) | Official `matcher.lyrics.get` with `track_isrc`; user-supplied key stored securely; strips commercial disclaimer |
| | Cider Local API (priority 110, BYO) | `127.0.0.1:10767/api/v1/amapi/run-v3` fetching `syllable-lyrics` / `lyrics` TTML |
| | MusicBrainz ISRC enricher | Public WS/2 recording lookup, 1.05 s spacing, negative miss cache (6 h), duration ±6 s filter |
| | Matching & confidence | ISRC exact (=1.0), cleaned/subtitle/compact/phonetic title matching, artist token set & initials normalization, album & duration scoring, version (`karaoke`/`cover`/`live`/`remix`/`sped`/`slowed`) & dub language (`hindi`/`tamil`/etc.) penalties |
| | Cache, rate limit, dedupe, circuit breaker | Dual-key cache (`lyrics_cache_v2.json`), per-provider min spacing, in-flight request deduplication, 3-fail 45 s cooldown, offline-only mode |
| | Manual import, search & LRC editor | File picker (`.lrc`/`.ttml`/`.srt`/`.vtt`/`.txt`), multi-provider search, built-in editor with one-click `[mm:ss.xx]` timestamp insertion & LRC export round-trip |
| **Multilingual** | Script & language detection | Telugu, Telugu (Romanized), Hindi, Tamil, Kannada, Malayalam, Japanese, Korean, English, Other, Unknown; script ratio statistics; 43 romanized markers & 41 known Telugu artists |
| | Telugu transliteration | Full consonant/vowel/matra/virama/sign/digit table, NFC normalization, Romanized spelling & compound variants, phonetic compact key |
| | Cluster-safe rendering | Disables per-character splits, uppercase/lowercase folding, tracking, and faux-italic on complex Indic/Arabic/Thai scripts; increases line spacing to `max(8, size*0.30)` |
| **Synchronization** | `PlaybackClock` | Monotonic anchor interpolation, drift slew (`0.12 < |d| ≤ 0.75` → `0.45×`), hard snap (`> 0.75s`), pause freeze, seek snap, wake re-anchor, per-track offset (±5 s), Bluetooth compensation |
| | Sample preview | Built-in 36.0 s looping 8-line word-synced demo (`Afterglow Studio — Preview Reel`) |
| **UI & Modes** | Responsive Studio | Min 680×500; auto-collapsing/drawer Sidebar (≥980px inline) & Inspector (≥1120px inline); header palette/Flow/Float/Fullscreen/Diagnostics/Prefs buttons |
| | 6 Studio themes | `Warm Paper`, `Midnight`, `Slate Studio`, `Nordic Mist`, `Sunset Ember`, `Match Artwork` |
| | 11 Preferences tabs | `Diagnostics`, `Sources`, `Playground`, `Typography`, `Notification`, `Search`, `MusicKit`, `Appearance`, `Presentation`, `Displays`, `Library` |
| | Fullscreen | Borderless/native full-display visualizer, auto-hiding HUD (2.8 s), `Esc`, `Space`, `←`/`→`, `A` shortcuts, strict lifecycle state machine |
| | Floating mini-window & Overlay | Always-on-top draggable mini-window; multi-display click-through desktop overlay (`Top`/`Center`/`Bottom`, opacity 0.2–1.0, keep display awake) |
| | Background & Artwork | Custom uploaded image (persisted) or live track art; `Original Image` / `Color Theme`; `Static` / `Subtle Movement`; `Center` / `Top` / `Bottom`; Blur (0–40 px), Darkness (0–90%), Opacity (5–100%); 12-bin vivid hue palette extraction; optional film grain & ambient particles |
| | Diagnostics & Notifications | Live Diagnostics sheet + copyable report + runtime log ring buffer (240 lines) + provider audit catalog + track-change notifications |

---

## 3. Complete Animation Inventory (91 Distinct Visuals + 10 GPU Shaders)

### A. 3 Experience Modes (`LyricExperienceMode`)
1. `Engines` (`standard`) — Routes to any of the 8 `AnimationEngineKind` engines.
2. `Kinetic Pro` (`kineticTypography`) — 20 customizable kinetic typography presets.
3. `Notification Flow` (`notificationFlow`) — 3- or 5-card stacked Liquid Glass lyrics over `Ambient Violet`, `Artwork Glow`, or `Original Artwork`.

### B. 8 Animation Engines (`AnimationEngineKind`)
1. `Motion 30` (`studio`) — 30 motion graphics systems + 10 GPU shaders + Auto Director 2.0
2. `Presets` (`presets`) — 22 modular presets + Music-Aware Director
3. `Kinetic` (`kinetic`) — 19 classic curated scenes (`StyleID`)
4. `Flow` (`flow`) — Centered 7-line synchronized lyric river with word illumination
5. `Cinema` (`cinema`) — Widescreen 5-line theatrical backdrop with depth blur
6. `Float` (`float`) — Weightless 3D drifting capsule phrases with per-word blur/lift
7. `Pulse` (`pulse`) — Timestamp-driven shockwave rings & spring word kicks
8. `Minimal` (`minimal`) — Editorial single-line view with next-line preview & progress bar

### C. All 30 Motion 30 Systems (`MotionSystemID`, 6 categories × 5)
- **Experimental Type (5):** `Liquid Typography` [GPU: frostedIridescent], `Elastic Typography`, `Typography Morph`, `3D Perspective Typography`, `Wave Typography`
- **Cinematic Type (5):** `Cinematic Reveal`, `Shutter Typography`, `Depth Explosion`, `Volumetric Light Sweep` [GPU: volumetricLightSweep], `Film Grain Typography`
- **Destruction (5):** `Shatter Typography` [GPU: shatterCaustics], `Digital Glitch` [GPU: digitalGlitch], `Particle Dissolve`, `Pixel Sorting` [GPU: pixelSorting], `Typography Explosion`
- **Generative (5):** `Particle Constellation`, `Fluid Simulation` [GPU: fluidSimulation], `Procedural Geometry Tunnel` [GPU: proceduralGeometryTunnel], `Recursive Typography`, `3D Waveform Architecture`
- **Editorial (5):** `Swiss Grid Typography`, `Brutalist Typography`, `Split-Screen Typography`, `Typography Collage`, `Newspaper Motion`
- **Immersive (5):** `Anamorphic Typography`, `Slit-Scan Typography` [GPU: slitScan], `Holographic Typography` [GPU: holographic], `Infinite Typography`, `Liquid Chrome` [GPU: liquidChrome]

*(Note: `usesMetalShader` flag is `true` for 8 systems, while `MotionSystemStageHost.shaderMode` attaches shaders for 10 systems including `shatterTypography` → `shatterCaustics` and `liquidTypography` → `frostedIridescent`.)*

### D. All 10 Fragment Shader Modes (`MetalShaderMode` → `shaders/afterglow.wgsl`)
0. `fluidSimulation` — 2-pass domain-warped FBM + finite-difference normal specular
1. `liquidChrome` — FBM ripple heightfield + sky/horizon/accent chrome environment map + Fresnel
2. `volumetricLightSweep` — Sweeping spotlight cone, angular rays, volumetric dust FBM, hot core
3. `proceduralGeometryTunnel` — Hexagonal polar tunnel rings, ribs, perspective speed & glow core
4. `holographic` — Thin-film cosine iridescence with diffraction grating & fine interference
5. `slitScan` — Horizontal slice phase shear with RGB edge dispersion
6. `pixelSorting` — 84+ column luminance threshold vertical streaks & bright caps
7. `digitalGlitch` — Stepped row burst tears, red/cyan channel split, scanlines
8. `shatterCaustics` — Animated Voronoi cellular edge cracks & facet highlights
9. `frostedIridescent` — Dual-FBM caustic interference wash + vignette

### E. Motion Primitives
- **17 Easing Curves (`MotionEasing`):** `clamp01`, `easeOutQuad`, `easeOutCubic`, `easeOutQuart`, `easeOutQuint`, `easeOutExpo`, `easeOutCirc`, `easeInQuad`, `easeInCubic`, `easeInQuart`, `easeInExpo`, `easeInOutCubic`, `easeInOutQuart`, `easeOutBack`, `easeInBack`, `anticipateAndLaunch`, `springSettle`, `dampedImpact` (+ `landingKick`, `constellationKick`, `smoothstep`).
- **10 Surface Materials (`MotionMaterialID`):** `Auto`, `Liquid Glass`, `Chrome`, `Holographic`, `Metallic`, `Matte`, `Neon`, `Frosted Glass`, `Iridescent`, `Emissive`.
- **7 Camera Modes (`MotionCameraMode`):** `Auto`, `Locked`, `Slow Drift`, `Dolly In`, `3D Orbit`, `Tracking`, `Handheld`.
- **8 Particle Behaviors (`ParticleBehavior`):** `Attraction`, `Repulsion`, `Gravity`, `Turbulence`, `Orbital`, `Trails`, `CollisionBounce`, `Dissolve`.
- **5 Composition Modes (`CompositionMode`):** `Immersive`, `Spatial`, `Editorial`, `Atmospheric`, `Experimental`.
- **9 Art Direction Profiles (`ArtDirectionProfile`):** `Auto`, `Rock`, `Romantic`, `Electronic`, `Hip-Hop`, `Classical`, `Ambient`, `Metal`, `Indie`.
- **Semantic Motion Engine:** 11 cues (`falling`, `broken`, `fire`, `fly`, `drowning`, `running`, `forever`, `explosion`, `love`, `darkness`, `neutral`), 11 phrase rules, negator context window, 6 emotions, 2 sequences (`Editorial Arc`, `Kinetic Arc`), anti-repetition variation across recent 6 lines, Final Chorus escalation (≥72% through song).

### F. All 22 Redesigned Presets (`AnimationPresetID`)
- **Kinetic (6):** `Word Slam`, `Elastic Pop`, `Letter Cascade`, `3D Flip`, `Kinetic Stack`, `Gravity Drop`
- **Cinematic (5):** `Cinematic Zoom`, `Blur Reveal`, `Depth Parallax`, `Spotlight Reveal`, `Vertical Shutter`
- **Experimental (6):** `Particle Formation`, `Liquid Morph`, `Glitch Distortion`, `Neon Flicker`, `Smoke & Embers`, `Scramble Decode`
- **Musical (5):** `Wave Typography`, `Radial Burst`, `Typewriter Reveal`, `Letter Squeeze`, `Echo Trail`

### G. All 20 Kinetic Pro Presets (`KineticTypographyPresetID`)
`Cinematic Reveal`, `Blur Emergence`, `Kinetic Flow`, `Word Explosion`, `Liquid Typography`, `Elastic Letters`, `Neon Pulse`, `Typewriter Pro`, `Floating Words`, `Particle Typography`, `Wave Typography`, `Glitch Reveal`, `Magnetic Words`, `Rotating Characters`, `Depth Typography`, `Smoke Reveal`, `Light Sweep`, `Chromatic Motion`, `Frequency Typography`, `Dynamic Chorus`.

### H. All 19 Classic StyleID Scenes (`StyleGroup` × `StyleID`)
- **Kinetic type (8):** `Ship`, `Fisheye`, `Visual`, `Fisheye Visual`, `Wall`, `Butter`, `Slot Machine`, `Silk`
- **Motion scenes (5):** `Codestyle`, `Codestyle Visual`, `Branches`, `Web`, `Constellation`
- **Magnetic (2):** `Record`, `Magnetic Rose`
- **Native scenes (4):** `Native Design`, `Native Design Money`, `Native Design Map`, `Native Design Notifications`

---

## 4. Swift-to-Rust Migration Map

| Swift File | Rust Module (`afterglow-windows/src/`) | Notes |
|---|---|---|
| `Models.swift` | `app/state.rs`, `app/configuration.rs`, `lyrics/models.rs`, `lyrics/lrc_parser.rs`, `lyrics/folder_scanner.rs` | `UserDefaults` → atomic `%APPDATA%\Afterglow\settings.json` |
| `KeychainStore.swift` | `app/configuration.rs` (`CredentialStore`) | macOS Keychain → Windows Credential Manager (`CredReadW`/`CredWriteW`/`CredDeleteW`) |
| `PlayerMonitor.swift` | `media/metadata.rs`, `media/media_detection.rs`, `media/windows_gsmtc.rs`, `media/spotify.rs` | Apple Events + `DistributedNotificationCenter` → Windows GSMTC `SessionsChanged` / `MediaPropertiesChanged` / `PlaybackInfoChanged` / `TimelinePropertiesChanged` + 0.5 s fallback poll |
| `AppleMusicCompanion.swift` | `media/apple_music.rs`, `lyrics/folder_scanner.rs` | Honest Windows capability table (Apple Music Windows exposes SMTC metadata/timeline/thumbnail; no lyric text API); `SidecarLyricsFinder` preserved |
| `UniversalAudioEngine.swift` | `audio/audio_detection.rs`, `audio/audio_analysis.rs`, `audio/windows_audio.rs` | Accelerate vDSP → pure-Rust radix-2 Cooley-Tukey FFT (`audio_analysis.rs`); Core Audio Process Tap → WASAPI Loopback + Process Loopback (`#[cfg(windows)]`) |
| `MusicIdentificationEngine.swift` | `media/metadata.rs` (`BrowserMediaParser`) + `media/windows_gsmtc.rs` | On Windows, Chrome/Edge/Firefox/VLC expose SMTC directly! `BrowserMediaParser` cleans YouTube/SoundCloud noise from SMTC titles |
| `LyricsManager.swift` | `lyrics/matching.rs`, `lyrics/providers.rs`, `lyrics/lyrics_manager.rs` | Exact Unicode NFC normalizer, version/dub penalty logic, circuit breaker, rate limiter, dedupe |
| `UniversalLyricsEngine.swift` | `lyrics/cache.rs`, `lyrics/providers.rs`, `lyrics/lyrics_manager.rs` | Dual-key LRU cache v3, MusicBrainz ISRC enricher, LRCLIB/Lyrics.ovh/Musixmatch/Cider |
| `LRCLIBProvider.swift` | `lyrics/formats.rs` (`parse_lyricsfile_yaml`), `lyrics/providers.rs` | Exact YAML syllable merging & multi-variant search |
| `LyricsFormats.swift` | `lyrics/formats.rs` | TTML, SRT, WebVTT parsers |
| `LyricsDiscovery.swift` | `lyrics/matching.rs` | `TrackMatcher`, `LocalLibraryLyricsProvider` |
| `MultilingualLyrics.swift` | `lyrics/multilingual.rs` | Exact Telugu script/marker detector, transliterator, query variants, phonetic keys, cluster-safe animation checks, Windows Indic font chain (`Nirmala UI`, `Gautami`, `Noto Sans Telugu`, `Segoe UI`) |
| `MusicAwareDirector.swift` | `animations/music_director.rs` | Exact 7-tag + repeated-chorus + real-BPM analyzer |
| `SemanticMotionEngine.swift` | `animations/semantic_motion.rs` | Exact 30 systems, 9 profiles, 5 compositions, 11 cues, 11 phrase rules, negation, Auto Director 2.0 |
| `MotionPrimitives.swift` | `animations/primitives.rs` | Exact 17 easings, 10 materials, 7 camera modes, phase timeline, text splitter, 8 particle behaviors |
| `MetalShaderStage.swift` | `shaders/afterglow.wgsl`, `graphics/shaders.rs` | Direct MSL → WGSL port of all 10 fragment shader modes (DX12 / Vulkan / Metal via `wgpu`) |
| `MotionGraphicsSystems.swift` | `animations/motion_graphics.rs` + `animations/rendering.rs` | All 30 systems emit structured `DrawList` primitives rendered by `wgpu` + `egui` |
| `PresetLibrary.swift` | `animations/presets.rs` | All 22 presets emit `DrawList` primitives |
| `KineticTypographyEngine.swift` | `animations/kinetic_typography.rs` | All 20 Kinetic Pro presets, `WordRevealEngine`, `ChorusVisualProfile` |
| `NotificationLyricsEngine.swift` | `animations/notification_flow.rs` | 3/5 stacked Liquid Glass cards, `NotificationStackManager`, `CardTransitionEngine` |
| `AnimationEngine.swift` | `animations/choreography.rs` | 36 s sample reel, honest `RenderChoreography`, deterministic UUIDs, keyword→icon map |
| `IndependentEngines.swift` | `animations/classic_styles.rs` | Float, Pulse, Minimal, Cinema + 8 `AnimationEngineKind` |
| `Presentation.swift` | `animations/classic_styles.rs` + `ui/home.rs` | 7-line Flow river |
| `PhaseOneRenderers.swift` & `AdvancedRenderers.swift` | `animations/classic_styles.rs` | All 19 `StyleID` classic scenes |
| `VisualExperience.swift` | `graphics/theme.rs`, `graphics/album_artwork.rs`, `graphics/backgrounds.rs` | 6 themes, 12-bin hue extractor, Aspect Fill background layer, toast notification trait |
| `FullscreenStage.swift` | `ui/fullscreen.rs`, `graphics/film_grain.rs`, `graphics/particles.rs` | True borderless fullscreen across selected monitor, DPI-aware, auto-hiding HUD |
| `Overlay.swift` | `ui/fullscreen.rs` | Multi-monitor click-through transparent desktop overlay (`WS_EX_LAYERED \| WS_EX_TRANSPARENT \| WS_EX_TOPMOST`) |
| `AppUI.swift`, `UniversalUI.swift`, `ExperienceCustomizationViews.swift`, `LyricsDiagnosticsView.swift`, `UnsyncedLyricsView.swift` | `ui/home.rs`, `ui/player.rs`, `ui/settings.rs` | Full responsive studio UI + all 11 Preferences tabs + Diagnostics + LRC editor + Unsynced/Unavailable views |
| `AfterglowApp.swift` | `src/main.rs` | `winit` + `wgpu` + `egui` event loop + CLI modes (`--diagnose-track`, `--list-systems`) + panic crash handler |
| `Scripts/make-icon.swift` | `src/bin/make_icon.rs` | Pure-Rust icon renderer generating `icon.png` + `Afterglow.ico` |

---

## 5. Windows Compatibility Assessment

| Capability | macOS Mechanism | Windows Mechanism | Parity & Known Limitations |
|---|---|---|---|
| **Media Detection (Spotify, Apple Music, Browsers, VLC)** | Apple Events + `DistributedNotificationCenter` | `GlobalSystemMediaTransportControlsSessionManager` (WinRT GSMTC) | **Better coverage than macOS** — works with Spotify Desktop, Apple Music for Windows, Chrome, Edge, Firefox, VLC, Tidal, Foobar2000 (with plugin), etc. Limitation: some apps omit `EndTime`/duration, `AlbumTitle`, or high-res thumbnails, and `Position` updates are event-driven + coarse (~0.25–1 s), so `PlaybackClock` interpolation remains essential. Note: `IsReadOnly` apps cannot be seeked if playback controls aren't enabled. |
| **Apple Music Windows** | Apple Events + MusicKit | GSMTC + `SidecarLyricsFinder` | Apple Music for Windows does **not** expose lyric text, timestamps, BPM, or local file paths via GSMTC. MusicKit is Apple-platform-only. Uses LRCLIB, Lyrics.ovh, local library, or BYO Musixmatch/Cider. |
| **Audio Spectrum Capture** | Core Audio Process Tap / ScreenCaptureKit | WASAPI Loopback (`IAudioClient` + `AUDCLNT_STREAMFLAGS_LOOPBACK`) and Windows 10 20348+ Process Loopback (`ActivateAudioInterfaceAsync` + `AUDIOCLNT_PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE`) | Full parity on Windows 10 21H1+ / Windows 11 with zero drivers. System-wide loopback works on all Windows 10/11. Per-app loopback requires Win 10 build 20348+. |
| **Bluetooth Output Latency** | CoreAudio `kAudioDevicePropertyTransportType` | WASAPI `IMMDeviceEnumerator` + `PKEY_AudioEndpoint_FormFactor` / container Bluetooth heuristic | Supported with user-toggleable `+0.20s` compensation. |
| **GPU Shaders** | Metal (`MTKView`, MSL) | `wgpu` (DX12 default on Windows, Vulkan fallback) with WGSL | Full 10-shader parity, 60–120+ FPS, hardware-accelerated across NVIDIA/AMD/Intel GPUs. |
| **Typography & Telugu Shaping** | Core Text (`Kohinoor Telugu`, `Telugu Sangam MN`) | DirectWrite / HarfBuzz (`cosmic-text` or `egui` + `Noto Sans Telugu` / `Nirmala UI`) | Windows ships **`Nirmala UI`** (Telugu, Devanagari, Tamil, Kannada, Malayalam, Bengali, etc.) built into Windows 10/11. Complex-script cluster shaping requires HarfBuzz/DirectWrite — **important:** standard `egui` default font renderer uses `ab_glyph` without full Indic GSUB/GPOS shaping! The `wgpu` app README documents wiring `cosmic-text` (HarfBuzz/rustybuzz) for production Telugu/Indic glyph shaping on Windows. |
| **True Borderless Fullscreen** | `.fullScreenPrimary` `NSWindow` | `winit::window::Fullscreen::Borderless(Some(monitor))` + `SetWindowPos` | True borderless full-display coverage across any monitor resolution and DPI scaling factor without titlebar or taskbar. |
| **Click-Through Overlay** | `NSPanel` `ignoresMouseEvents` | `winit` transparent borderless window + `set_cursor_hittest(false)` (`WS_EX_TRANSPARENT \| WS_EX_LAYERED`) | Full parity on unlocked Windows desktop (not secure lock screen / UAC prompt). |
| **BYO Credential Storage** | macOS Keychain | Windows Credential Manager (`CredWriteW` / `CredReadW` / `CredDeleteW`) | Full parity — secrets never written to `settings.json`. |
| **App Icon & Installer** | `.icns` + DMG | `build.rs` (`winres`) embedding `Afterglow.ico` + PE version info; NSIS (`installer/afterglow.nsi`) generating `Afterglow-Setup.exe` | Full parity; portable `Afterglow.exe` also supported. |
| **Word Icons** | macOS CoreGlyphs + `NLEmbedding` | Built-in compact keyword→vector symbol table (`animations/choreography.rs`) | Eliminates OS dependency; covers key lyric nouns with geometric icons. |
| **ShazamKit** | `SHManagedSession` | No built-in Windows equivalent | Honestly reported as unavailable on Windows unless a user supplies an authorized acoustic-fingerprint API. |

---

## 6. Rust Technology Stack Recommendation

| Layer | Crate | Rationale |
|---|---|---|
| Core Language | **Rust 2021 edition (MSRV 1.80+)** | Zero GC, memory safety, predictable 60–120+ FPS frame pacing |
| Windowing & Multi-Monitor | **`winit 0.30`** | Native Win32 windowing, true borderless fullscreen, monitor enumeration, DPI scale factors, keyboard/hover events, click-through hit testing |
| GPU Rendering & Shaders | **`wgpu 24`** | DirectX 12 primary on Windows, Vulkan fallback, Metal on macOS; compiles `shaders/afterglow.wgsl` natively |
| Native UI Controls & Layout | **`egui 0.31` + `egui-wgpu 0.31` + `egui-winit 0.31`** | Low-overhead immediate-mode Rust UI embedded directly over the same `wgpu` surface — zero Electron/WebView2/JS, fast responsive panes, 11 settings tabs, LRC editor |
| Async Runtime & HTTP | **`tokio 1` + `reqwest 0.12` (rustls)** | Non-blocking lyrics/ISRC/artwork requests, cancellation, retry backoff, no OpenSSL dependency on Windows |
| Serialization & Formats | **`serde 1`, `serde_json 1`, `quick-xml 0.37`, `regex 1`, `unicode-normalization 0.1`** | Safe config/cache JSON, TTML XML, LRC/SRT/VTT regex, Unicode NFC for Indic scripts |
| Image Decoding & Palette | **`image 0.25`** | Album artwork & custom background decoding (PNG/JPEG/WebP/TIFF/BMP) + CPU downscale/blur cache |
| Audio FFT | **Pure-Rust radix-2 FFT (`audio/audio_analysis.rs`)** | Zero extra C/DSP dependencies; fast 1024-pt real FFT in microseconds |
| Windows APIs (`cfg(windows)`) | **`windows 0.58`** | GSMTC (`Media_Control`), `Storage_Streams`, `Audio` (WASAPI loopback), `System_Threading`, `Security_Credentials`, `Win32_UI_WindowsAndMessaging` |
| File Picker & Paths | **`rfd 0.15`, `dirs 6`** | Native Win32 open/folder dialogs; `%APPDATA%\Afterglow` |
| Logging & Crash Handling | **`tracing 0.1`, `tracing-subscriber 0.3`, custom panic hook** | Structured rotating logs & crash dump report to `%APPDATA%\Afterglow\logs` |
| Binary Cast & Metadata | **`bytemuck 1`, `winres 0.1` (build-dep on Windows)** | Zero-copy GPU uniform upload; embedded `Afterglow.ico` & PE version resources |

*Indic Shaping Note:* For pixel-perfect Telugu conjunct shaping (`ప్రేమ`, `క్షమ`, `స్త్రీ`, `సామజవరగమన`) inside the lyric stage on Windows, pair `cosmic-text` (or `harfbuzz_rs` / DirectWrite) glyph shaping into the `wgpu` texture atlas in the next Windows-host verification pass, with automatic fallback to `Nirmala UI` / `Noto Sans Telugu`.

---

## 7. Phased Implementation Roadmap

1. **Phase 1 — Audit & Parity Spec (Complete):** Full read of all 35 Swift files, `ARCHITECTURE_AUDIT.md`, `PORTING_STATUS.md`.
2. **Phase 2 — Core Utilities, State, Config & Audio FFT (`Implemented` / core unit-tested):** `utils/`, `app/state.rs`, `app/configuration.rs`, `audio/audio_analysis.rs`, `audio/audio_detection.rs`.
3. **Phase 3 — Universal Lyrics, Multilingual & Sync (`Implemented` / core unit-tested):** LRC/enhanced-LRC/TTML/SRT/VTT/`lyricsfile` YAML parsers, Unicode NFC + Telugu detector/transliterator/query expansion, confidence scorer, `PlaybackClock`, folder scanner, dual-key cache, circuit breaker, LRCLIB/Lyrics.ovh/Musixmatch/Cider/MusicBrainz providers.
4. **Phase 4 — Media Detection & Windows Platform Adapters (`Implemented` / Windows-live test pending):** `MediaBackend` trait, GSMTC session monitor, Spotify & Apple Music Windows adapters, `BrowserMediaParser`, `SidecarLyricsFinder`, WASAPI loopback capture, Windows Credential Manager.
5. **Phase 5 — Animation & Motion Graphics Engine (`Implemented` / core unit-tested):** `MotionEasing`, `MotionMaterialID`, `MotionCameraRig`, `MotionPhaseTimeline`, `MotionParticleLayer`, `MusicStructureAnalyzer`, `SemanticMotionEngine`, `AnimationDirector` (Auto Director 2.0), `DrawList` IR, **all 30 Motion 30 systems**, **all 22 Presets**, **all 20 Kinetic Pro presets**, **all 19 Classic StyleID scenes**, **Float/Pulse/Minimal/Cinema/Flow**, **Notification Flow (3/5 Liquid Glass cards)**.
6. **Phase 6 — WGSL Shaders, Artwork, Backgrounds & Graphics Renderer (`Implemented` / GPU compile test pending on freed disk or Windows):** `shaders/afterglow.wgsl` (all 10 shader modes), `ArtworkPalette` 12-bin vivid extractor, `FullArtworkBackgroundLayer` (Aspect Fill preserving full image, positioning, blur, darkness, opacity, Ken Burns), `FilmGrainCache`, `wgpu` + `egui_wgpu` renderer.
7. **Phase 7 — Windows UI, Fullscreen & App Shell (`Implemented` / Windows runtime test pending):** Responsive main studio window, 6 themes, 11 Preferences tabs, LRC Editor, Diagnostics sheet, Unsynced/Unavailable views, true borderless fullscreen, multi-monitor overlay, auto-hiding HUD, shortcuts.
8. **Phase 8 — Packaging, CI & Windows Production Build (`Ready for Windows runner`):** `src/bin/make_icon.rs`, `build.rs`, `installer/afterglow.nsi`, `.github/workflows/windows-build.yml`, live Windows testing matrix with Spotify Desktop, Apple Music for Windows, Chrome/Edge, multiple monitors, and 60–120 FPS profiling.
