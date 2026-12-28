# Afterglow Windows

Native Rust reconstruction of **Afterglow macOS** (`Afterglow Universal`), built with Rust, `winit`, `wgpu`, `egui`, `tokio`, `reqwest` (rustls), and `windows-rs`. No Electron, React, Node.js, or JavaScript frontend.

> Original macOS source (`../Afterglow`) is preserved untouched as the read-only source of truth.

## Features

- **Universal Windows Media Detection (`src/media/`)**: `GlobalSystemMediaTransportControlsSessionManager` (GSMTC) integration for Spotify Desktop, Apple Music for Windows, Chrome/Edge/Firefox, VLC, and SMTC players, plus `BrowserMediaParser` cleanup and `PlaybackClock` drift-slew/snap interpolation.
- **Universal Lyrics Engine (`src/lyrics/`)**: LRC, enhanced word-tag LRC, TTML (syllable merge), SRT, WebVTT, `lyricsfile` YAML (syllable merge), adjacent sidecar lookup, recursive folder indexing (6,000-file / 1 MB / 50 MB / no-symlink caps), LRCLIB, Lyrics.ovh, BYO Musixmatch API, BYO Cider Local API, MusicBrainz ISRC enrichment, dual-key LRU cache v3, provider health circuit breaker, and Telugu/multilingual script detection + transliteration + cluster-safe animation guards.
- **Motion Graphics Engine (`src/animations/` + `shaders/afterglow.wgsl`)**:
  - **Motion 30**: All 30 procedural systems + Auto Director 2.0 + Semantic Phrase & Negation Engine + 10 GPU WGSL shader modes.
  - **Presets**: All 22 modular presets + Music-Aware Director (explicit section tags, repeated chorus detection, BPM beat pulse).
  - **Kinetic Pro**: All 20 customizable kinetic typography presets with chorus escalation & audio reactivity.
  - **Notification Flow**: 3- or 5-card stacked Liquid Glass lyrics over Ambient Violet, Artwork Glow, or Original Artwork.
  - **Classic 19 + Engines**: All 19 `StyleID` scenes plus `Flow`, `Cinema`, `Float`, `Pulse`, and `Minimal`.
- **Album Artwork & Backgrounds (`src/graphics/`)**: Full-image Aspect Fill background rendering preserving the original image with `Center`/`Top`/`Bottom` positioning, blur overscan, darkness, opacity, vignette, subtle Ken Burns drift, film grain tile, ambient particles, 12-bin vivid hue palette extraction, and 6 Studio themes (`Warm Paper`, `Midnight`, `Slate Studio`, `Nordic Mist`, `Sunset Ember`, `Match Artwork`).
- **WASAPI Audio Spectrum (`src/audio/`)**: Pure-Rust 1024-pt Hann radix-2 Cooley-Tukey FFT (`AudioSpectrumAnalyzer`) with 16 log bands, bass/mid/high/vocal energy, spectral flux, transient/beat detection, and Bluetooth output latency heuristic.
- **Native Windows Desktop UI (`src/ui/`)**: Responsive studio shell, inspector, 11-tab Preferences modal, Diagnostics sheet, LRC editor, true borderless fullscreen (`winit::window::Fullscreen::Borderless`), multi-monitor picker, auto-hiding HUD (2.8 s), floating always-on-top mini-window, and click-through desktop overlay.
- **Credential Safety**: BYO Musixmatch and Cider API keys are stored via Windows Credential Manager (`CredWriteW`/`CredReadW`/`CredDeleteW`) — never written to `settings.json`.

## Building on Windows (`Afterglow.exe` & `Afterglow-Setup.exe`)

Prerequisites on Windows 10/11 (x64):
- Rust toolchain (`rustup`, MSVC target `x86_64-pc-windows-msvc`, Visual Studio Build Tools with C++ workload).
- Optional for installer: [NSIS](https://nsis.sourceforge.io/) (`makensis`).

```powershell
cd afterglow-windows
cargo build --release
.\target\release\Afterglow.exe
```

Optional NSIS installer:
```powershell
makensis installer\afterglow.nsi
# Produces target\release\Afterglow-Setup.exe
```

Or trigger the GitHub Actions workflow in `.github/workflows/windows-build.yml` on `windows-latest` to build and archive both `Afterglow.exe` and `Afterglow-Setup.exe`.

### CLI Modes

```powershell
.\target\release\Afterglow.exe --self-check
.\target\release\Afterglow.exe --list-systems
.\target\release\Afterglow.exe --list-presets
.\target\release\Afterglow.exe --diagnose-track "Samajavaragamana" "Sid Sriram" "Ala Vaikunthapurramuloo" 220 Telugu
```

## Pure-Core Tests (Zero-Dependency `rustc`)

Core modules (`animations`, `audio::audio_analysis`, `graphics::album_artwork/backgrounds/particles/shaders/theme`, `lyrics`, `media::metadata`, `utils`) compile cleanly with zero external crates:

```sh
rustc --edition 2021 --crate-type lib src/lib.rs -o /tmp/libafterglow.rlib
rustc --edition 2021 --test tests/core_parity_tests.rs --extern afterglow_windows=/tmp/libafterglow.rlib -o /tmp/core_parity_tests
/tmp/core_parity_tests
```

## Known Platform & Shaping Notes

- **Complex Indic / Telugu Shaping**: Windows ships `Nirmala UI` (covering Telugu, Devanagari, Tamil, Kannada, Malayalam, Bengali, etc.). `needs_cluster_safe_animation` protects grapheme clusters from character-splitting, forced casing, tracking, and faux italic. However, default `egui` text rendering (`ab_glyph`) does not run full HarfBuzz/DirectWrite GSUB/GPOS conjunct shaping. Wiring `cosmic-text` (or DirectWrite) glyph shaping into the `wgpu` stage text pass is recommended for pixel-accurate Telugu conjuncts on Windows.
- **Apple Music for Windows**: Exposes SMTC metadata, timeline, and thumbnail; it does not expose lyric text, BPM, or local file paths via GSMTC.
- **ShazamKit**: Not available on Windows; honestly reported as unavailable rather than mocked.
- **Cross-host status**: Core modules and `make_icon` were compiled and verified on macOS `arm64`; Windows GSMTC, WASAPI loopback, Win32 borderless fullscreen, Windows Credential Manager, GPU `wgpu` rendering, `Afterglow.exe`, and `Afterglow-Setup.exe` must be built and live-tested on a Windows 10/11 host (or via `.github/workflows/windows-build.yml`). See [PORTING_STATUS.md](PORTING_STATUS.md).
