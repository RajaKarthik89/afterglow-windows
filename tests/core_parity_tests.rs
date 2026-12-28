use std::f32::consts::PI;
use std::path::Path;
use std::time::{Duration, Instant};

use afterglow_windows::animations::choreography::{PreviewLyricsEngine, RenderChoreography};
use afterglow_windows::animations::classic_styles::{
    build_cinema_scene, build_classic_style_scene, build_float_scene, build_flow_scene,
    build_minimal_scene, build_pulse_scene, AnimationEngineKind, StyleID,
};
use afterglow_windows::animations::kinetic_typography::{
    build_kinetic_typography_scene, AudioReactiveTypographySignals, KineticTypographyPresetID,
    KineticTypographySettings,
};
use afterglow_windows::animations::motion_graphics::{
    build_motion_system_scene, MotionSystemContext,
};
use afterglow_windows::animations::music_director::{MusicStructureAnalyzer, MusicalSection};
use afterglow_windows::animations::notification_flow::{
    build_notification_flow_scene, NotificationBackgroundStyle, NotificationFlowSettings,
};
use afterglow_windows::animations::presets::{
    build_preset_scene, AnimationPresetID, PresetRenderContext,
};
use afterglow_windows::animations::rendering::{DrawList, ScenePrimitive};
use afterglow_windows::animations::semantic_motion::{
    AnimationDirector, ArtDirectionProfile, CompositionMode, MotionSystemID, SemanticCue,
    SemanticMotionEngine,
};
use afterglow_windows::app::state::AppState;
use afterglow_windows::audio::audio_analysis::AudioSpectrumAnalyzer;
use afterglow_windows::graphics::album_artwork::ArtworkPalette;
use afterglow_windows::graphics::backgrounds::{compute_aspect_fill_uv, BackgroundPosition};
use afterglow_windows::graphics::particles::FilmGrainCache;
use afterglow_windows::graphics::shaders::{AfterglowShaderMode, ShaderUniforms};
use afterglow_windows::graphics::theme::{AppThemeID, StudioThemeTokens};
use afterglow_windows::lyrics::cache::{CacheEntry, UniversalLyricsCache};
use afterglow_windows::lyrics::folder_scanner::read_lyrics_folder;
use afterglow_windows::lyrics::formats::{parse_lyricsfile_yaml, parse_srt, parse_ttml, parse_vtt};
use afterglow_windows::lyrics::lrc_parser::LrcParser;
use afterglow_windows::lyrics::matching::{
    LyricsConfidenceScorer, TrackMatcher, TrackTextNormalizer,
};
use afterglow_windows::lyrics::models::{LyricDocument, LyricLine, LyricTiming, LyricsSearchQuery};
use afterglow_windows::lyrics::multilingual::{
    display_cased, line_spacing, needs_cluster_safe_animation, LyricsLanguageDetector,
    TeluguTransliterator,
};
use afterglow_windows::lyrics::providers::ProviderHealthTracker;
use afterglow_windows::media::metadata::{
    select_candidate, BrowserMediaParser, PlaybackClock, PlaybackSnapshot, PlayerChoice,
};
use afterglow_windows::utils::math::Size;

fn sample_stage(position: f64) -> afterglow_windows::animations::choreography::RenderStageData {
    let mut state = AppState::default();
    state.sample_position = position;
    state.build_stage_data(position, position + 1.25, Size::new(1280.0, 720.0))
}

fn make_snapshot(title: &str, artist: &str, album: &str, duration: f64) -> PlaybackSnapshot {
    PlaybackSnapshot {
        player: PlayerChoice::Spotify,
        title: title.to_string(),
        artist: artist.to_string(),
        album: album.to_string(),
        duration,
        is_playing: true,
        ..PlaybackSnapshot::default()
    }
}

#[test]
fn lrc_enhanced_offset_and_export_round_trip() {
    let raw = "\
[ti:Night Harbor]
[ar:Afterglow]
[al:Waves]
[offset:500]
[00:01.00]<00:01.00>We <00:01.50>sail <00:02.00>away
[00:04.00][00:12.00]Into the glow
";
    let doc = LrcParser::parse(raw, "Fallback", "Unknown", "Test");
    assert_eq!(doc.title, "Night Harbor");
    assert_eq!(doc.artist, "Afterglow");
    assert_eq!(doc.timing, LyricTiming::Word);
    assert_eq!(doc.lines.len(), 3);
    assert!((doc.lines[0].start - 1.5).abs() < 0.05);
    assert_eq!(doc.lines[0].words.len(), 3);
    let exported = doc.export_lrc();
    let reparsed = LrcParser::parse(&exported, "Fallback", "Unknown", "ReTest");
    assert_eq!(reparsed.lines.len(), 3);
    assert_eq!(reparsed.lines[0].text, doc.lines[0].text);
}

#[test]
fn ttml_srt_vtt_and_lyricsfile_yaml_parsers() {
    let ttml = r#"
<tt><body><div>
  <p begin="00:00:01.000" end="00:00:03.000">
    <span begin="00:00:01.000" end="00:00:01.400">Hel</span><span begin="00:00:01.400" end="00:00:01.900">lo</span>
    <span begin="00:00:02.000" end="00:00:02.800">world</span>
  </p>
</div></body></tt>"#;
    let doc = parse_ttml(ttml, "T", "A", "TTML", None);
    assert_eq!(doc.timing, LyricTiming::Word);
    assert_eq!(doc.lines.len(), 1);
    assert_eq!(doc.lines[0].words.len(), 2);
    assert_eq!(doc.lines[0].words[0].text, "Hello");

    let srt = "1\n00:00:01,200 --> 00:00:03,400\nFirst line\n\n2\n00:00:04,000 --> 00:00:06,000\nSecond line\n";
    let sdoc = parse_srt(srt, "S", "A", "SRT");
    assert_eq!(sdoc.timing, LyricTiming::Line);
    assert_eq!(sdoc.lines.len(), 2);

    let vtt = "WEBVTT\n\n00:00:02.000 --> 00:00:04.000\nVTT phrase\n";
    let vdoc = parse_vtt(vtt, "V", "A", "VTT");
    assert_eq!(vdoc.lines.len(), 1);

    let yaml = "\
lines:
- text: Starlight tonight
  start_ms: 1000
  end_ms: 2500
  words:
  - text: Star
    start_ms: 1000
    end_ms: 1300
  - text: light
    start_ms: 1300
    end_ms: 1800
  - text: \" tonight\"
    start_ms: 1900
    end_ms: 2500
";
    let ydoc = parse_lyricsfile_yaml(yaml, "Y", "A", "YAML", None, None).expect("yaml lyrics");
    assert_eq!(ydoc.timing, LyricTiming::Word);
    assert_eq!(ydoc.lines.len(), 1);
    assert_eq!(ydoc.lines[0].words.len(), 2);
}

#[test]
fn multilingual_telugu_detection_transliteration_and_cluster_safety() {
    let det = LyricsLanguageDetector::detect(
        "సామజవరగమన",
        "Sid Sriram",
        "Ala Vaikunthapurramuloo",
        Some("Telugu"),
        None,
    );
    assert!(det.language.is_telugu());
    assert!(needs_cluster_safe_animation("సామజవరగమన"));
    assert!(!needs_cluster_safe_animation("Afterglow"));
    assert_eq!(display_cased("సామజవరగమన", true), "సామజవరగమన");
    assert!(line_spacing(48.0, "సామజవరగమన") > line_spacing(48.0, "Afterglow"));

    let latin = TeluguTransliterator::transliterate_to_latin("ప్రేమ");
    assert!(!latin.is_empty());

    let q = LyricsSearchQuery {
        title: "Samajavaragamana".to_string(),
        artist: "Sid Sriram".to_string(),
        album: "Ala Vaikunthapurramuloo".to_string(),
        duration: Some(220.0),
        isrc: None,
    };
    let variants = TeluguTransliterator::build_query_variants(&q, Some("Telugu"));
    assert!(variants.len() >= 2 && variants.len() <= 10);

    let rom_det = LyricsLanguageDetector::detect("Nuvvu Nenu Prema", "Sid Sriram", "Telugu Hits", None, None);
    assert!(rom_det.language.is_telugu());

    assert_eq!(TrackTextNormalizer::normalize("Björk"), "bjork");
    assert!(TrackTextNormalizer::normalize("केसरिया").contains('क'));

    let dub_penalty = TrackTextNormalizer::version_mismatch_penalty(
        "Samajavaragamana",
        "Samajavaragamana Hindi Version",
        "Ala Vaikunthapurramuloo",
        Some("Telugu"),
    );
    assert!(dub_penalty < -0.2);
}

#[test]
fn track_matcher_isrc_and_ambiguity_rejection() {
    let snap = PlaybackSnapshot {
        player: PlayerChoice::Spotify,
        title: "Echoes".to_string(),
        artist: "Alpha".to_string(),
        album: "First".to_string(),
        duration: 200.0,
        isrc: Some("USRC17607839".to_string()),
        ..PlaybackSnapshot::default()
    };
    let d1 = LyricDocument::new("Echoes", "Alpha", "L1", vec![LyricLine::new(1.0, "a", vec![])], LyricTiming::Line)
        .with_metadata(Some("First".into()), Some(200.0), None, Some("USRC17607839".into()));
    let d2 = LyricDocument::new("Echoes", "Alpha", "L2", vec![LyricLine::new(1.0, "b", vec![])], LyricTiming::Line)
        .with_metadata(Some("Second".into()), Some(240.0), None, None);
    let docs = [d1.clone(), d2];
    let matched = TrackMatcher::match_track(&snap, &docs);
    assert_eq!(matched.map(|d| d.source_name.as_str()), Some("L1"));

    let q = LyricsSearchQuery {
        title: "Echoes".into(),
        artist: "Alpha".into(),
        album: "First".into(),
        duration: Some(200.0),
        isrc: Some("USRC17607839".into()),
    };
    let score = LyricsConfidenceScorer::score(&q, &d1, None);
    assert!(score.isrc_match && score.total >= 0.9);
}

#[test]
fn playback_clock_slew_snap_pause_seek_wake_and_bluetooth() {
    let mut clock = PlaybackClock::default();
    clock.sync(10.0, 200.0, true, 0.0, "track:1");
    assert!((clock.position_at(2.0, 0.0, 0.0) - 12.0).abs() < 0.05);

    clock.sync(12.40, 200.0, true, 2.0, "track:1");
    let slewed = clock.position_at(2.0, 0.0, 0.0);
    assert!(slewed > 12.0 && slewed < 12.40);

    clock.sync(15.0, 200.0, true, 2.1, "track:1");
    assert!((clock.position_at(2.1, 0.0, 0.0) - 15.0).abs() < 0.05);

    clock.handle_seek(42.0, 3.0);
    assert!((clock.position_at(3.0, 0.0, 0.0) - 42.0).abs() < 0.05);

    clock.sync(42.0, 200.0, false, 3.1, "track:1");
    assert!((clock.position_at(10.0, 0.0, 0.0) - 42.0).abs() < 0.05);

    clock.sync(42.0, 200.0, true, 10.0, "track:1");
    clock.handle_system_wake(50.0);
    assert!((clock.position_at(50.0, 0.0, 0.0) - 42.0).abs() < 0.05);

    assert!((clock.position_at(50.0, 0.5, 0.2) - 42.3).abs() < 0.05);
}

#[test]
fn browser_media_parser_and_candidate_selection() {
    let parsed = BrowserMediaParser::parse("Artist Name - Song Title (Official Video) - YouTube", Some("https://youtube.com/watch?v=x"));
    assert_eq!(parsed, Some(("Artist Name".to_string(), "Song Title".to_string())));

    let playing = PlaybackSnapshot {
        player: PlayerChoice::Spotify,
        title: "Live".into(),
        artist: "A".into(),
        is_playing: true,
        ..PlaybackSnapshot::default()
    };
    let paused = PlaybackSnapshot {
        player: PlayerChoice::Music,
        title: "Paused".into(),
        artist: "B".into(),
        is_playing: false,
        ..PlaybackSnapshot::default()
    };
    let candidates = [paused, playing.clone()];
    let chosen = select_candidate(&candidates, PlayerChoice::Automatic, None, None);
    assert_eq!(chosen.map(|s| s.title.as_str()), Some("Live"));
}

#[test]
fn audio_fft_silence_and_120hz_bass_detection() {
    let mut analyzer = AudioSpectrumAnalyzer::new(1024);
    let silence = vec![0.0_f32; 1024];
    let sf = analyzer.analyze(&silence, 48_000.0, 0.0);
    assert!(sf.is_silent);

    let samples: Vec<f32> = (0..1024)
        .map(|i| (2.0 * PI * 120.0 * (i as f32 / 48_000.0)).sin() * 0.8)
        .collect();
    let bf = analyzer.analyze(&samples, 48_000.0, 0.1);
    assert!(!bf.is_silent);
    assert!(bf.bass > bf.high * 2.0);
    assert!(bf.rms > 0.2);
}

#[test]
fn music_structure_analyzer_and_semantic_director() {
    let lines = vec![
        LyricLine::new(0.0, "[Intro] Soft lights glow", vec![]),
        LyricLine::new(4.0, "[Verse] Walking through rain", vec![]),
        LyricLine::new(8.0, "[Chorus] Rise up into the sky", vec![]),
        LyricLine::new(12.0, "Rise up into the sky", vec![]),
        LyricLine::new(16.0, "[Bridge] Shadows fall quietly", vec![]),
        LyricLine::new(20.0, "[Chorus] Rise up into the sky", vec![]),
    ];
    let doc = LyricDocument::new("Test", "Artist", "Local", lines, LyricTiming::Line);
    let analysis = MusicStructureAnalyzer::analyze(&doc, Some(120.0));
    assert!(analysis.has_confident_sections);
    assert!((analysis.estimated_beat_interval - 0.5).abs() < 0.01);
    assert_eq!(analysis.meta(0).section, MusicalSection::Intro);
    assert_eq!(analysis.meta(2).section, MusicalSection::Chorus);

    let pulse_on = MusicStructureAnalyzer::beat_pulse(0.0, 0.5, true);
    let pulse_off = MusicStructureAnalyzer::beat_pulse(0.0, 0.5, false);
    assert!(pulse_on > 0.8 && pulse_off == 0.0);

    let love = SemanticMotionEngine::classify("we are falling in love tonight");
    assert_eq!(love.cue, SemanticCue::Love);
    assert!(!love.negated);

    let neg = SemanticMotionEngine::classify("never falling apart again");
    assert_eq!(neg.cue, SemanticCue::Broken);
    assert!(neg.negated);

    let stage = sample_stage(2.0);
    let line = RenderChoreography::build_lines(&doc)[5].clone();
    let d = AnimationDirector::decide(
        &line,
        &analysis.meta(5),
        6,
        ArtDirectionProfile::Rock,
        Some("Rock"),
        MotionSystemID::LiquidTypography,
        true,
        false,
        None,
        true,
        Some(120.0),
        0.9,
        None,
        &[],
        CompositionMode::Immersive,
    );
    assert!(d.is_final_chorus);
    assert!(stage.lines.len() >= 8);
}

#[test]
fn all_30_motion_systems_22_presets_20_kinetic_19_classic_and_notification_flow() {
    assert_eq!(MotionSystemID::ALL.len(), 30);
    assert_eq!(AnimationPresetID::ALL.len(), 22);
    assert_eq!(KineticTypographyPresetID::ALL.len(), 20);
    assert_eq!(StyleID::ALL.len(), 19);
    assert_eq!(AnimationEngineKind::ALL.len(), 8);
    assert_eq!(AppThemeID::ALL.len(), 6);

    let stage = sample_stage(1.6);

    let mut shader_count = 0usize;
    for sys in MotionSystemID::ALL {
        let mut draw = DrawList::new();
        let ctx = MotionSystemContext {
            system: sys,
            stage: stage.clone(),
            ..MotionSystemContext::default()
        };
        build_motion_system_scene(&ctx, &mut draw);
        assert!(!draw.is_empty(), "Motion system {} emitted empty DrawList", sys.label());
        if draw.shader_mode.is_some() {
            shader_count += 1;
        }
    }
    assert_eq!(shader_count, 10);

    for preset in AnimationPresetID::ALL {
        let mut draw = DrawList::new();
        let ctx = PresetRenderContext {
            preset,
            stage: stage.clone(),
            music_aware: false,
            section_analysis: None,
            beat_pulse: 0.4,
            speed_multiplier: 1.0,
            intensity: 1.0,
            reduced_motion: false,
        };
        build_preset_scene(&ctx, &mut draw);
        assert!(!draw.is_empty(), "Preset {} emitted empty DrawList", preset.label());
    }

    for kp in KineticTypographyPresetID::ALL {
        let mut draw = DrawList::new();
        let settings = KineticTypographySettings {
            preset: kp,
            ..KineticTypographySettings::default()
        };
        build_kinetic_typography_scene(
            &stage,
            &settings,
            AudioReactiveTypographySignals::default(),
            true,
            false,
            &mut draw,
        );
        assert!(!draw.is_empty(), "Kinetic Pro {} emitted empty DrawList", kp.label());
    }

    for style in StyleID::ALL {
        let mut draw = DrawList::new();
        build_classic_style_scene(style, &stage, &mut draw);
        assert!(!draw.is_empty(), "Classic style {} emitted empty DrawList", style.label());
    }

    let mut d = DrawList::new();
    build_float_scene(&stage, &mut d);
    assert!(!d.is_empty());
    d.clear();
    build_pulse_scene(&stage, &mut d);
    assert!(!d.is_empty());
    d.clear();
    build_minimal_scene(&stage, &mut d);
    assert!(!d.is_empty());
    d.clear();
    build_cinema_scene(&stage, &mut d);
    assert!(!d.is_empty());
    d.clear();
    build_flow_scene(&stage, &mut d);
    assert!(!d.is_empty());

    let mid_stage = sample_stage(14.0);
    for (five, expected_cards) in [(false, 3usize), (true, 5usize)] {
        let mut nd = DrawList::new();
        let ns = NotificationFlowSettings {
            show_five_cards: five,
            background_style: NotificationBackgroundStyle::AmbientViolet,
            ..NotificationFlowSettings::default()
        };
        build_notification_flow_scene(&mid_stage, &ns, 0.5, 0.4, false, &mut nd);
        let card_count = nd
            .primitives
            .iter()
            .filter(|p| matches!(p, ScenePrimitive::GlassCard { .. }))
            .count();
        assert_eq!(card_count, expected_cards);
    }

    assert_eq!(PreviewLyricsEngine::LOOP_DURATION, 36.0);
}

#[test]
fn themes_artwork_palette_aspect_fill_grain_and_shader_uniforms() {
    let mut vivid = Vec::with_capacity(16 * 16 * 4);
    for _ in 0..(16 * 16) {
        vivid.extend_from_slice(&[240, 80, 30, 255]);
    }
    let pal = ArtworkPalette::extract_from_rgba(&vivid, 16, 16);
    assert!(pal.is_vivid);
    assert!(pal.primary.r > pal.primary.b);

    let gray = vec![128_u8; 16 * 16 * 4];
    let gpal = ArtworkPalette::extract_from_rgba(&gray, 16, 16);
    assert!(!gpal.is_vivid);

    for theme_id in AppThemeID::ALL {
        let tok = StudioThemeTokens::resolve(theme_id, Some(&pal));
        assert_eq!(tok.id, theme_id);
    }

    let uv_top = compute_aspect_fill_uv(1000.0, 2000.0, 1000.0, 1000.0, BackgroundPosition::Top, 0.0, 1.0, 0.0, 0.0);
    let uv_bot = compute_aspect_fill_uv(1000.0, 2000.0, 1000.0, 1000.0, BackgroundPosition::Bottom, 0.0, 1.0, 0.0, 0.0);
    assert!((uv_top.v_min - 0.0).abs() < 0.01);
    assert!((uv_bot.v_max - 1.0).abs() < 0.01);

    let grain = FilmGrainCache::default();
    assert_eq!(grain.size, 128);
    assert_eq!(grain.rgba.len(), 128 * 128 * 4);

    assert_eq!(std::mem::size_of::<ShaderUniforms>(), 80);
    assert_eq!(AfterglowShaderMode::ALL.len(), 10);
}

#[test]
fn cache_ttl_circuit_breaker_and_original_fixtures_read_only() {
    let mut cache = UniversalLyricsCache::new();
    let snap = make_snapshot("Song", "Artist", "Album", 180.0);
    let key = UniversalLyricsCache::cache_key("lrclib", &snap, None);
    cache.store(
        key.clone(),
        CacheEntry {
            document: None,
            instrumental: false,
            provider_id: "lrclib".into(),
            confidence: 0.0,
            cached_at_epoch_secs: 1000,
            resolved_isrc: None,
        },
    );
    assert!(cache.lookup(&key, 2000).is_some());
    assert!(cache.lookup(&key, 1000 + 3601).is_none());

    let mut health = ProviderHealthTracker::default();
    let t0 = Instant::now();
    health.record_failure("lrclib", "LRCLIB", 100.0, true, t0);
    health.record_failure("lrclib", "LRCLIB", 100.0, true, t0);
    assert!(!health.should_skip("lrclib", t0));
    health.record_failure("lrclib", "LRCLIB", 100.0, true, t0);
    assert!(health.should_skip("lrclib", t0 + Duration::from_secs(5)));
    assert!(!health.should_skip("lrclib", t0 + Duration::from_secs(46)));

    let fixture_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../Afterglow/Tests/Fixtures/Lyrics");
    if fixture_dir.is_dir() {
        let docs = read_lyrics_folder(&fixture_dir);
        assert!(docs.len() >= 2, "Expected at least 2 fixtures, got {}", docs.len());
        assert!(docs.iter().any(|d| d.timing == LyricTiming::Line));
        assert!(docs.iter().any(|d| d.timing == LyricTiming::Plain));
    }
}
