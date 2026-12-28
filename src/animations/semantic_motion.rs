use crate::animations::choreography::RenderLine;
use crate::animations::music_director::{AnalyzedLineMeta, MusicalSection};
use crate::utils::color::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MotionSystemCategory {
    ExperimentalType,
    CinematicType,
    Destruction,
    Generative,
    Editorial,
    Immersive,
}

impl MotionSystemCategory {
    pub const ALL: [Self; 6] = [
        Self::ExperimentalType,
        Self::CinematicType,
        Self::Destruction,
        Self::Generative,
        Self::Editorial,
        Self::Immersive,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ExperimentalType => "Experimental Type",
            Self::CinematicType => "Cinematic Type",
            Self::Destruction => "Destruction",
            Self::Generative => "Generative",
            Self::Editorial => "Editorial",
            Self::Immersive => "Immersive",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MotionSystemID {
    LiquidTypography,
    ElasticTypography,
    TypographyMorph,
    Perspective3DTypography,
    WaveTypography,
    CinematicReveal,
    ShutterTypography,
    DepthExplosion,
    VolumetricLightSweep,
    FilmGrainTypography,
    ShatterTypography,
    DigitalGlitch,
    ParticleDissolve,
    PixelSorting,
    TypographyExplosion,
    ParticleConstellation,
    FluidSimulation,
    ProceduralGeometryTunnel,
    RecursiveTypography,
    Waveform3DArchitecture,
    SwissGridTypography,
    BrutalistTypography,
    SplitScreenTypography,
    TypographyCollage,
    NewspaperMotion,
    AnamorphicTypography,
    SlitScanTypography,
    HolographicTypography,
    InfiniteTypography,
    LiquidChrome,
}

impl MotionSystemID {
    pub const ALL: [Self; 30] = [
        Self::LiquidTypography, Self::ElasticTypography, Self::TypographyMorph, Self::Perspective3DTypography, Self::WaveTypography,
        Self::CinematicReveal, Self::ShutterTypography, Self::DepthExplosion, Self::VolumetricLightSweep, Self::FilmGrainTypography,
        Self::ShatterTypography, Self::DigitalGlitch, Self::ParticleDissolve, Self::PixelSorting, Self::TypographyExplosion,
        Self::ParticleConstellation, Self::FluidSimulation, Self::ProceduralGeometryTunnel, Self::RecursiveTypography, Self::Waveform3DArchitecture,
        Self::SwissGridTypography, Self::BrutalistTypography, Self::SplitScreenTypography, Self::TypographyCollage, Self::NewspaperMotion,
        Self::AnamorphicTypography, Self::SlitScanTypography, Self::HolographicTypography, Self::InfiniteTypography, Self::LiquidChrome,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::LiquidTypography => "Liquid Typography",
            Self::ElasticTypography => "Elastic Typography",
            Self::TypographyMorph => "Typography Morph",
            Self::Perspective3DTypography => "3D Perspective Typography",
            Self::WaveTypography => "Wave Typography",
            Self::CinematicReveal => "Cinematic Reveal",
            Self::ShutterTypography => "Shutter Typography",
            Self::DepthExplosion => "Depth Explosion",
            Self::VolumetricLightSweep => "Volumetric Light Sweep",
            Self::FilmGrainTypography => "Film Grain Typography",
            Self::ShatterTypography => "Shatter Typography",
            Self::DigitalGlitch => "Digital Glitch",
            Self::ParticleDissolve => "Particle Dissolve",
            Self::PixelSorting => "Pixel Sorting",
            Self::TypographyExplosion => "Typography Explosion",
            Self::ParticleConstellation => "Particle Constellation",
            Self::FluidSimulation => "Fluid Simulation",
            Self::ProceduralGeometryTunnel => "Procedural Geometry Tunnel",
            Self::RecursiveTypography => "Recursive Typography",
            Self::Waveform3DArchitecture => "3D Waveform Architecture",
            Self::SwissGridTypography => "Swiss Grid Typography",
            Self::BrutalistTypography => "Brutalist Typography",
            Self::SplitScreenTypography => "Split-Screen Typography",
            Self::TypographyCollage => "Typography Collage",
            Self::NewspaperMotion => "Newspaper Motion",
            Self::AnamorphicTypography => "Anamorphic Typography",
            Self::SlitScanTypography => "Slit-Scan Typography",
            Self::HolographicTypography => "Holographic Typography",
            Self::InfiniteTypography => "Infinite Typography",
            Self::LiquidChrome => "Liquid Chrome",
        }
    }

    pub fn category(self) -> MotionSystemCategory {
        match self {
            Self::LiquidTypography | Self::ElasticTypography | Self::TypographyMorph | Self::Perspective3DTypography | Self::WaveTypography => MotionSystemCategory::ExperimentalType,
            Self::CinematicReveal | Self::ShutterTypography | Self::DepthExplosion | Self::VolumetricLightSweep | Self::FilmGrainTypography => MotionSystemCategory::CinematicType,
            Self::ShatterTypography | Self::DigitalGlitch | Self::ParticleDissolve | Self::PixelSorting | Self::TypographyExplosion => MotionSystemCategory::Destruction,
            Self::ParticleConstellation | Self::FluidSimulation | Self::ProceduralGeometryTunnel | Self::RecursiveTypography | Self::Waveform3DArchitecture => MotionSystemCategory::Generative,
            Self::SwissGridTypography | Self::BrutalistTypography | Self::SplitScreenTypography | Self::TypographyCollage | Self::NewspaperMotion => MotionSystemCategory::Editorial,
            Self::AnamorphicTypography | Self::SlitScanTypography | Self::HolographicTypography | Self::InfiniteTypography | Self::LiquidChrome => MotionSystemCategory::Immersive,
        }
    }

    pub fn uses_gpu_shader(self) -> bool {
        matches!(
            self,
            Self::FluidSimulation
                | Self::LiquidChrome
                | Self::VolumetricLightSweep
                | Self::ProceduralGeometryTunnel
                | Self::HolographicTypography
                | Self::SlitScanTypography
                | Self::PixelSorting
                | Self::DigitalGlitch
        )
    }

    pub fn shader_mode(self) -> Option<i32> {
        match self {
            Self::FluidSimulation => Some(0),
            Self::LiquidChrome => Some(1),
            Self::VolumetricLightSweep => Some(2),
            Self::ProceduralGeometryTunnel => Some(3),
            Self::HolographicTypography => Some(4),
            Self::SlitScanTypography => Some(5),
            Self::PixelSorting => Some(6),
            Self::DigitalGlitch => Some(7),
            Self::ShatterTypography => Some(8),
            Self::LiquidTypography => Some(9),
            _ => None,
        }
    }

    pub fn short_note(self) -> &'static str {
        match self {
            Self::LiquidTypography => "Fluid surface tension & morphing baselines",
            Self::ElasticTypography => "Spring-linked glyphs with stretch & snap",
            Self::TypographyMorph => "Cross-interpolating character morph transitions",
            Self::Perspective3DTypography => "Extruded 3D stacked slabs with camera drift",
            Self::WaveTypography => "Dual-frequency harmonic travelling wave",
            Self::CinematicReveal => "Darkroom edge-lit emergence & negative space",
            Self::ShutterTypography => "Aperture blades slicing each lyric row",
            Self::DepthExplosion => "Z-axis radial glyph push through camera",
            Self::VolumetricLightSweep => "GPU ray-like sweeping beam reveal",
            Self::FilmGrainTypography => "35mm sprockets, optical vignette & analog drift",
            Self::ShatterTypography => "Fractured polygon shard dispersion",
            Self::DigitalGlitch => "GPU RGB channel split & signal displacement",
            Self::ParticleDissolve => "Glyph field dissolving into directional embers",
            Self::PixelSorting => "GPU luminance-driven sorted data streams",
            Self::TypographyExplosion => "Ballistic outward scatter & elastic settle",
            Self::ParticleConstellation => "Triangulated node graph linked to active word",
            Self::FluidSimulation => "GPU domain-warped organic flow field",
            Self::ProceduralGeometryTunnel => "GPU perspective ring & wireframe corridor",
            Self::RecursiveTypography => "Nested echoing geometric word frames",
            Self::Waveform3DArchitecture => "Perspective ribbon bars driven by audio FFT",
            Self::SwissGridTypography => "Baseline rules, indices & disciplined asymmetry",
            Self::BrutalistTypography => "Oversized tight-tracked poster blocks",
            Self::SplitScreenTypography => "Dual opposing viewport panes per half-line",
            Self::TypographyCollage => "Overlapping rotated cutout strips & stamps",
            Self::NewspaperMotion => "Broadsheet masthead, columns & ink hairlines",
            Self::AnamorphicTypography => "Ultra-stretched optical projection illusion",
            Self::SlitScanTypography => "GPU time-sliced horizontal phase shear",
            Self::HolographicTypography => "GPU thin-film diffraction & specular iridescence",
            Self::InfiniteTypography => "Continuous depth corridor of receding phrases",
            Self::LiquidChrome => "GPU reflective metallic ripple contour field",
        }
    }

    pub fn cycle(self, delta: isize) -> Self {
        let idx = Self::ALL.iter().position(|&x| x == self).unwrap_or(0) as isize;
        let len = Self::ALL.len() as isize;
        Self::ALL[((idx + delta).rem_euclid(len)) as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CompositionMode {
    Immersive,
    Spatial,
    Editorial,
    Atmospheric,
    Experimental,
}

impl CompositionMode {
    pub const ALL: [Self; 5] = [
        Self::Immersive, Self::Spatial, Self::Editorial, Self::Atmospheric, Self::Experimental,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Immersive => "Immersive",
            Self::Spatial => "Spatial",
            Self::Editorial => "Editorial",
            Self::Atmospheric => "Atmospheric",
            Self::Experimental => "Experimental",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ArtDirectionProfile {
    Auto,
    Rock,
    Romantic,
    Electronic,
    HipHop,
    Classical,
    Ambient,
    Metal,
    Indie,
}

impl ArtDirectionProfile {
    pub const ALL: [Self; 9] = [
        Self::Auto, Self::Rock, Self::Romantic, Self::Electronic,
        Self::HipHop, Self::Classical, Self::Ambient, Self::Metal, Self::Indie,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Rock => "Rock",
            Self::Romantic => "Romantic",
            Self::Electronic => "Electronic",
            Self::HipHop => "Hip-Hop",
            Self::Classical => "Classical",
            Self::Ambient => "Ambient",
            Self::Metal => "Metal",
            Self::Indie => "Indie",
        }
    }

    pub fn infer(genre: Option<&str>) -> Self {
        let g = genre.unwrap_or("").to_lowercase();
        if g.is_empty() { return Self::Indie; }
        if g.contains("metal") || g.contains("thrash") || g.contains("hardcore") { return Self::Metal; }
        if g.contains("rock") || g.contains("punk") || g.contains("grunge") { return Self::Rock; }
        if g.contains("hip") || g.contains("rap") || g.contains("trap") { return Self::HipHop; }
        if g.contains("electronic") || g.contains("house") || g.contains("techno") || g.contains("synth") || g.contains("edm") { return Self::Electronic; }
        if g.contains("classical") || g.contains("orchestra") || g.contains("piano") || g.contains("baroque") { return Self::Classical; }
        if g.contains("ambient") || g.contains("drone") || g.contains("chill") { return Self::Ambient; }
        if g.contains("r&b") || g.contains("soul") || g.contains("romance") || g.contains("ballad") { return Self::Romantic; }
        Self::Indie
    }

    pub fn palette(self) -> (Color, Color, Color, Color) {
        match self {
            Self::Rock => (Color::rgb(0.07, 0.068, 0.066), Color::rgb(0.94, 0.92, 0.87), Color::rgb(0.82, 0.25, 0.18), Color::rgb(0.56, 0.54, 0.50)),
            Self::Romantic => (Color::rgb(0.09, 0.065, 0.072), Color::rgb(0.96, 0.91, 0.88), Color::rgb(0.85, 0.55, 0.50), Color::rgb(0.66, 0.56, 0.54)),
            Self::Electronic => (Color::rgb(0.045, 0.055, 0.072), Color::rgb(0.92, 0.95, 0.97), Color::rgb(0.36, 0.72, 0.88), Color::rgb(0.48, 0.58, 0.68)),
            Self::HipHop => (Color::rgb(0.065, 0.062, 0.058), Color::rgb(0.96, 0.93, 0.84), Color::rgb(0.88, 0.65, 0.22), Color::rgb(0.60, 0.56, 0.48)),
            Self::Classical => (Color::rgb(0.075, 0.072, 0.068), Color::rgb(0.95, 0.93, 0.89), Color::rgb(0.76, 0.68, 0.52), Color::rgb(0.58, 0.56, 0.52)),
            Self::Ambient => (Color::rgb(0.055, 0.075, 0.082), Color::rgb(0.89, 0.93, 0.92), Color::rgb(0.46, 0.72, 0.66), Color::rgb(0.52, 0.62, 0.62)),
            Self::Metal => (Color::rgb(0.04, 0.04, 0.042), Color::rgb(0.93, 0.93, 0.91), Color::rgb(0.76, 0.16, 0.16), Color::rgb(0.52, 0.52, 0.52)),
            Self::Indie | Self::Auto => (Color::rgb(0.085, 0.082, 0.074), Color::rgb(0.95, 0.93, 0.86), Color::rgb(0.78, 0.62, 0.38), Color::rgb(0.60, 0.58, 0.52)),
        }
    }

    pub fn preferred_system(self, section: MusicalSection) -> Option<MotionSystemID> {
        use MotionSystemID as M;
        use MusicalSection as S;
        match (self, section) {
            (Self::Rock, S::Intro) => Some(M::CinematicReveal),
            (Self::Rock, S::Verse) => Some(M::SwissGridTypography),
            (Self::Rock, S::PreChorus) => Some(M::ShutterTypography),
            (Self::Rock, S::Chorus) => Some(M::ShatterTypography),
            (Self::Rock, S::PostChorus) => Some(M::BrutalistTypography),
            (Self::Rock, S::Bridge) => Some(M::FilmGrainTypography),
            (Self::Rock, S::Outro) => Some(M::CinematicReveal),

            (Self::Romantic, S::Intro) => Some(M::CinematicReveal),
            (Self::Romantic, S::Verse) => Some(M::LiquidTypography),
            (Self::Romantic, S::PreChorus) => Some(M::VolumetricLightSweep),
            (Self::Romantic, S::Chorus) => Some(M::TypographyMorph),
            (Self::Romantic, S::PostChorus) => Some(M::WaveTypography),
            (Self::Romantic, S::Bridge) => Some(M::FluidSimulation),
            (Self::Romantic, S::Outro) => Some(M::CinematicReveal),

            (Self::Electronic, S::Intro) => Some(M::VolumetricLightSweep),
            (Self::Electronic, S::Verse) => Some(M::ParticleConstellation),
            (Self::Electronic, S::PreChorus) => Some(M::Waveform3DArchitecture),
            (Self::Electronic, S::Chorus) => Some(M::ProceduralGeometryTunnel),
            (Self::Electronic, S::PostChorus) => Some(M::DigitalGlitch),
            (Self::Electronic, S::Bridge) => Some(M::HolographicTypography),
            (Self::Electronic, S::Outro) => Some(M::SlitScanTypography),

            (Self::HipHop, S::Intro) => Some(M::NewspaperMotion),
            (Self::HipHop, S::Verse) => Some(M::SwissGridTypography),
            (Self::HipHop, S::PreChorus) => Some(M::SplitScreenTypography),
            (Self::HipHop, S::Chorus) => Some(M::BrutalistTypography),
            (Self::HipHop, S::PostChorus) => Some(M::RecursiveTypography),
            (Self::HipHop, S::Bridge) => Some(M::TypographyCollage),
            (Self::HipHop, S::Outro) => Some(M::FilmGrainTypography),

            (Self::Classical, S::Intro) => Some(M::CinematicReveal),
            (Self::Classical, S::Verse) => Some(M::AnamorphicTypography),
            (Self::Classical, S::PreChorus) => Some(M::VolumetricLightSweep),
            (Self::Classical, S::Chorus) => Some(M::Perspective3DTypography),
            (Self::Classical, S::PostChorus) => Some(M::WaveTypography),
            (Self::Classical, S::Bridge) => Some(M::InfiniteTypography),
            (Self::Classical, S::Outro) => Some(M::CinematicReveal),

            (Self::Ambient, S::Intro) => Some(M::FluidSimulation),
            (Self::Ambient, S::Verse) => Some(M::LiquidTypography),
            (Self::Ambient, S::PreChorus) => Some(M::VolumetricLightSweep),
            (Self::Ambient, S::Chorus) => Some(M::LiquidChrome),
            (Self::Ambient, S::PostChorus) => Some(M::ParticleConstellation),
            (Self::Ambient, S::Bridge) => Some(M::FluidSimulation),
            (Self::Ambient, S::Outro) => Some(M::CinematicReveal),

            (Self::Metal, S::Intro) => Some(M::PixelSorting),
            (Self::Metal, S::Verse) => Some(M::BrutalistTypography),
            (Self::Metal, S::PreChorus) => Some(M::ShutterTypography),
            (Self::Metal, S::Chorus) => Some(M::TypographyExplosion),
            (Self::Metal, S::PostChorus) => Some(M::ShatterTypography),
            (Self::Metal, S::Bridge) => Some(M::DigitalGlitch),
            (Self::Metal, S::Outro) => Some(M::ParticleDissolve),

            (Self::Indie | Self::Auto, S::Intro) => Some(M::FilmGrainTypography),
            (Self::Indie | Self::Auto, S::Verse) => Some(M::NewspaperMotion),
            (Self::Indie | Self::Auto, S::PreChorus) => Some(M::ElasticTypography),
            (Self::Indie | Self::Auto, S::Chorus) => Some(M::TypographyCollage),
            (Self::Indie | Self::Auto, S::PostChorus) => Some(M::WaveTypography),
            (Self::Indie | Self::Auto, S::Bridge) => Some(M::LiquidChrome),
            (Self::Indie | Self::Auto, S::Outro) => Some(M::CinematicReveal),

            (_, S::Unknown) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SemanticCue {
    Falling,
    Broken,
    Fire,
    Fly,
    Drowning,
    Running,
    Forever,
    Explosion,
    Love,
    Darkness,
    Neutral,
}

impl SemanticCue {
    pub fn label(self) -> &'static str {
        match self {
            Self::Falling => "falling",
            Self::Broken => "broken",
            Self::Fire => "fire",
            Self::Fly => "fly",
            Self::Drowning => "drowning",
            Self::Running => "running",
            Self::Forever => "forever",
            Self::Explosion => "explosion",
            Self::Love => "love",
            Self::Darkness => "darkness",
            Self::Neutral => "neutral",
        }
    }

    pub fn suggested_system(self) -> Option<MotionSystemID> {
        match self {
            Self::Falling => Some(MotionSystemID::ElasticTypography),
            Self::Broken => Some(MotionSystemID::ShatterTypography),
            Self::Fire => Some(MotionSystemID::VolumetricLightSweep),
            Self::Fly => Some(MotionSystemID::Perspective3DTypography),
            Self::Drowning => Some(MotionSystemID::LiquidTypography),
            Self::Running => Some(MotionSystemID::SlitScanTypography),
            Self::Forever => Some(MotionSystemID::InfiniteTypography),
            Self::Explosion => Some(MotionSystemID::TypographyExplosion),
            Self::Love => Some(MotionSystemID::TypographyMorph),
            Self::Darkness => Some(MotionSystemID::CinematicReveal),
            Self::Neutral => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SemanticEmotion {
    Tender,
    Melancholic,
    Intense,
    Euphoric,
    Kinetic,
    Calm,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SemanticAnnotation {
    pub cue: SemanticCue,
    pub emotion: SemanticEmotion,
    pub emphasis_weight: f64,
    pub negated: bool,
}

pub struct SemanticMotionEngine;

impl SemanticMotionEngine {
    const NEGATORS: &'static [&'static str] = &[
        "not", "never", "dont", "don't", "cant", "can't", "wont", "won't", "no",
    ];

    const PHRASE_RULES: &'static [(&'static str, SemanticCue, SemanticEmotion, f64)] = &[
        ("falling in love", SemanticCue::Love, SemanticEmotion::Euphoric, 0.90),
        ("fall in love", SemanticCue::Love, SemanticEmotion::Euphoric, 0.90),
        ("breaking apart", SemanticCue::Broken, SemanticEmotion::Intense, 0.96),
        ("falling apart", SemanticCue::Broken, SemanticEmotion::Intense, 0.94),
        ("on fire", SemanticCue::Fire, SemanticEmotion::Intense, 0.95),
        ("fade away", SemanticCue::Darkness, SemanticEmotion::Melancholic, 0.72),
        ("let go", SemanticCue::Darkness, SemanticEmotion::Calm, 0.68),
        ("rise up", SemanticCue::Fly, SemanticEmotion::Euphoric, 0.92),
        ("flying high", SemanticCue::Fly, SemanticEmotion::Euphoric, 0.92),
        ("run away", SemanticCue::Running, SemanticEmotion::Kinetic, 0.85),
        ("hold me", SemanticCue::Love, SemanticEmotion::Tender, 0.84),
    ];

    const LEXICON: &'static [(SemanticCue, SemanticEmotion, &'static [&'static str])] = &[
        (SemanticCue::Falling, SemanticEmotion::Melancholic, &["fall", "falling", "fallen", "drop", "dropping", "sink", "sinking", "gravity", "down"]),
        (SemanticCue::Broken, SemanticEmotion::Intense, &["broken", "break", "shatter", "shattered", "cracked", "torn", "apart", "pieces", "glass", "collapse"]),
        (SemanticCue::Fire, SemanticEmotion::Intense, &["fire", "burn", "burning", "flame", "flames", "ashes", "ember", "embers", "smoke", "heat", "ignite", "blaze"]),
        (SemanticCue::Fly, SemanticEmotion::Euphoric, &["fly", "flying", "float", "floating", "soar", "sky", "wings", "clouds", "rise", "rising", "air", "lift"]),
        (SemanticCue::Drowning, SemanticEmotion::Melancholic, &["drown", "drowning", "water", "ocean", "waves", "tide", "underwater", "submerged", "rain", "flood"]),
        (SemanticCue::Running, SemanticEmotion::Kinetic, &["run", "running", "race", "racing", "fast", "speed", "rush", "chase", "sprint", "escape", "pulse"]),
        (SemanticCue::Forever, SemanticEmotion::Euphoric, &["forever", "eternal", "endless", "infinite", "always", "neverending", "timeless", "echo", "infinity"]),
        (SemanticCue::Explosion, SemanticEmotion::Intense, &["explode", "explosion", "boom", "burst", "blast", "crash", "thunder", "detonate", "collide", "shockwave"]),
        (SemanticCue::Love, SemanticEmotion::Tender, &["love", "heart", "hold", "kiss", "touch", "darling", "beloved", "tender", "warm", "sweet", "prema"]),
        (SemanticCue::Darkness, SemanticEmotion::Calm, &["dark", "darkness", "night", "shadow", "shadows", "midnight", "black", "blind", "fade", "void", "silence"]),
    ];

    pub fn classify(line_text: &str) -> SemanticAnnotation {
        let lower = line_text.to_lowercase();
        for &(phrase, cue, emotion, weight) in Self::PHRASE_RULES {
            if let Some(pos) = lower.find(phrase) {
                let prefix_tokens: Vec<&str> = lower[..pos]
                    .split(|c: char| !c.is_alphanumeric() && c != '\'')
                    .filter(|t| !t.is_empty())
                    .collect();
                let start = prefix_tokens.len().saturating_sub(2);
                let negated = prefix_tokens[start..]
                    .iter()
                    .any(|t| Self::NEGATORS.contains(t));
                return SemanticAnnotation {
                    cue,
                    emotion: if negated { SemanticEmotion::Calm } else { emotion },
                    emphasis_weight: if negated { 0.48 } else { weight },
                    negated,
                };
            }
        }
        let tokens: Vec<&str> = lower
            .split(|c: char| !c.is_alphanumeric() && c != '\'')
            .filter(|t| !t.is_empty())
            .collect();
        for (idx, token) in tokens.iter().enumerate() {
            for &(cue, emotion, words) in Self::LEXICON {
                if words.contains(token) {
                    let prev_start = idx.saturating_sub(2);
                    let negated = tokens[prev_start..idx]
                        .iter()
                        .any(|t| Self::NEGATORS.contains(t));
                    let weight = if negated {
                        0.48
                    } else if emotion == SemanticEmotion::Intense {
                        0.96
                    } else {
                        0.78
                    };
                    return SemanticAnnotation {
                        cue,
                        emotion: if negated { SemanticEmotion::Calm } else { emotion },
                        emphasis_weight: weight,
                        negated,
                    };
                }
            }
        }
        SemanticAnnotation {
            cue: SemanticCue::Neutral,
            emotion: SemanticEmotion::Calm,
            emphasis_weight: 0.50,
            negated: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SequenceStep {
    pub section: MusicalSection,
    pub system: MotionSystemID,
    pub secondary_system: Option<MotionSystemID>,
    pub intensity_multiplier: f64,
}

#[derive(Clone, Debug)]
pub struct VisualSequence {
    pub name: &'static str,
    pub steps: Vec<SequenceStep>,
}

impl VisualSequence {
    pub fn by_name(name: &str) -> Option<Self> {
        match name {
            "Editorial Arc" => Some(Self::editorial_arc()),
            "Kinetic Arc" => Some(Self::kinetic_arc()),
            _ => None,
        }
    }

    pub fn editorial_arc() -> Self {
        use MotionSystemID as M;
        use MusicalSection as S;
        Self {
            name: "Editorial Arc",
            steps: vec![
                SequenceStep { section: S::Intro, system: M::CinematicReveal, secondary_system: None, intensity_multiplier: 0.72 },
                SequenceStep { section: S::Verse, system: M::SwissGridTypography, secondary_system: None, intensity_multiplier: 0.85 },
                SequenceStep { section: S::PreChorus, system: M::ElasticTypography, secondary_system: Some(M::ParticleConstellation), intensity_multiplier: 1.0 },
                SequenceStep { section: S::Chorus, system: M::Perspective3DTypography, secondary_system: Some(M::VolumetricLightSweep), intensity_multiplier: 1.25 },
                SequenceStep { section: S::PostChorus, system: M::WaveTypography, secondary_system: None, intensity_multiplier: 1.05 },
                SequenceStep { section: S::Bridge, system: M::FluidSimulation, secondary_system: None, intensity_multiplier: 0.92 },
                SequenceStep { section: S::Outro, system: M::FilmGrainTypography, secondary_system: None, intensity_multiplier: 0.70 },
            ],
        }
    }

    pub fn kinetic_arc() -> Self {
        use MotionSystemID as M;
        use MusicalSection as S;
        Self {
            name: "Kinetic Arc",
            steps: vec![
                SequenceStep { section: S::Intro, system: M::VolumetricLightSweep, secondary_system: None, intensity_multiplier: 0.80 },
                SequenceStep { section: S::Verse, system: M::ShutterTypography, secondary_system: None, intensity_multiplier: 0.95 },
                SequenceStep { section: S::PreChorus, system: M::DigitalGlitch, secondary_system: None, intensity_multiplier: 1.05 },
                SequenceStep { section: S::Chorus, system: M::TypographyExplosion, secondary_system: Some(M::ProceduralGeometryTunnel), intensity_multiplier: 1.35 },
                SequenceStep { section: S::PostChorus, system: M::PixelSorting, secondary_system: None, intensity_multiplier: 1.15 },
                SequenceStep { section: S::Bridge, system: M::LiquidChrome, secondary_system: None, intensity_multiplier: 0.95 },
                SequenceStep { section: S::Outro, system: M::ParticleDissolve, secondary_system: None, intensity_multiplier: 0.78 },
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MotionDirectorDecision {
    pub primary_system: MotionSystemID,
    pub secondary_system: Option<MotionSystemID>,
    pub semantic: SemanticAnnotation,
    pub is_final_chorus: bool,
    pub intensity: f64,
    pub reason: String,
}

pub fn alternate_system(system: MotionSystemID, seed: usize, avoiding: &[MotionSystemID]) -> MotionSystemID {
    if !avoiding.contains(&system) {
        return system;
    }
    let same_cat: Vec<MotionSystemID> = MotionSystemID::ALL
        .iter()
        .copied()
        .filter(|m| m.category() == system.category() && *m != system)
        .collect();
    let fresh: Vec<MotionSystemID> = same_cat
        .iter()
        .copied()
        .filter(|m| !avoiding.contains(m))
        .collect();
    if !fresh.is_empty() {
        fresh[seed % fresh.len()]
    } else if !same_cat.is_empty() {
        same_cat[seed % same_cat.len()]
    } else {
        system
    }
}

pub struct AnimationDirector;

impl AnimationDirector {
    #[allow(clippy::too_many_arguments)]
    pub fn decide(
        line: &RenderLine,
        section_meta: &AnalyzedLineMeta,
        total_lines: usize,
        profile: ArtDirectionProfile,
        genre_hint: Option<&str>,
        manual_system: MotionSystemID,
        auto_enabled: bool,
        semantic_enabled: bool,
        sequence: Option<&VisualSequence>,
        has_confident_sections: bool,
        bpm: Option<f64>,
        energy: f64,
        upcoming_line_text: Option<&str>,
        recent_systems: &[MotionSystemID],
        composition: CompositionMode,
    ) -> MotionDirectorDecision {
        let semantic = if semantic_enabled {
            SemanticMotionEngine::classify(&line.text)
        } else {
            SemanticAnnotation {
                cue: SemanticCue::Neutral,
                emotion: SemanticEmotion::Calm,
                emphasis_weight: 0.50,
                negated: false,
            }
        };
        let is_final_chorus = section_meta.section == MusicalSection::Chorus
            && total_lines >= 6
            && (line.index as f64 / total_lines.saturating_sub(1).max(1) as f64) >= 0.72;
        let tempo_factor = match bpm {
            Some(b) if (132.0..=200.0).contains(&b) => 1.12,
            Some(b) if (50.0..=82.0).contains(&b) => 0.86,
            _ => 1.0,
        };
        let energy_boost = 0.88 + energy.clamp(0.0, 1.0) * 0.32;

        if !auto_enabled {
            return MotionDirectorDecision {
                primary_system: manual_system,
                secondary_system: None,
                semantic,
                is_final_chorus,
                intensity: if is_final_chorus { 1.2 } else { 1.0 },
                reason: "Manual selection".to_string(),
            };
        }

        if semantic_enabled && !semantic.negated {
            if let Some(sem_sys) = semantic.cue.suggested_system() {
                let tail = &recent_systems[recent_systems.len().saturating_sub(2)..];
                let chosen = if recent_systems.len() >= 2 && recent_systems.last() == Some(&sem_sys) {
                    alternate_system(sem_sys, line.index, tail)
                } else {
                    sem_sys
                };
                let secondary = if section_meta.section == MusicalSection::Chorus || semantic.cue == SemanticCue::Broken {
                    Some(if semantic.cue == SemanticCue::Broken {
                        MotionSystemID::ParticleDissolve
                    } else {
                        MotionSystemID::ParticleConstellation
                    })
                } else {
                    None
                };
                return MotionDirectorDecision {
                    primary_system: chosen,
                    secondary_system: secondary,
                    semantic,
                    is_final_chorus,
                    intensity: (section_meta.intensity * if is_final_chorus { 1.22 } else { 1.0 } * tempo_factor * energy_boost + 0.12).min(1.5),
                    reason: format!(
                        "{}: {}",
                        if chosen == sem_sys { "Semantic cue" } else { "Semantic variation" },
                        semantic.cue.label()
                    ),
                };
            }
        }

        if let Some(seq) = sequence {
            if has_confident_sections {
                if let Some(step) = seq.steps.iter().find(|s| s.section == section_meta.section) {
                    let tail = &recent_systems[recent_systems.len().saturating_sub(2)..];
                    let chosen = if tail.len() >= 2 && tail.iter().all(|&m| m == step.system) {
                        alternate_system(step.system, line.index, tail)
                    } else {
                        step.system
                    };
                    return MotionDirectorDecision {
                        primary_system: chosen,
                        secondary_system: step.secondary_system,
                        semantic,
                        is_final_chorus,
                        intensity: step.intensity_multiplier * if is_final_chorus { 1.2 } else { 1.0 } * tempo_factor,
                        reason: format!("Sequence ({}) · {}", seq.name, section_meta.section.label()),
                    };
                }
            }
        }

        let resolved_profile = if profile == ArtDirectionProfile::Auto {
            ArtDirectionProfile::infer(genre_hint)
        } else {
            profile
        };
        if has_confident_sections {
            if let Some(mapped) = resolved_profile.preferred_system(section_meta.section) {
                let tail = &recent_systems[recent_systems.len().saturating_sub(2)..];
                let chosen = if tail.len() >= 2 && tail.iter().all(|&m| m == mapped) {
                    alternate_system(mapped, line.index, tail)
                } else {
                    mapped
                };
                let upcoming_cue = upcoming_line_text.map(SemanticMotionEngine::classify);
                let secondary = if is_final_chorus {
                    Some(MotionSystemID::VolumetricLightSweep)
                } else if upcoming_cue.map(|u| u.cue) == Some(SemanticCue::Explosion) {
                    Some(MotionSystemID::ProceduralGeometryTunnel)
                } else if composition == CompositionMode::Spatial {
                    Some(MotionSystemID::ParticleConstellation)
                } else {
                    None
                };
                return MotionDirectorDecision {
                    primary_system: chosen,
                    secondary_system: secondary,
                    semantic,
                    is_final_chorus,
                    intensity: (section_meta.intensity * if is_final_chorus { 1.25 } else { 1.0 } * tempo_factor * energy_boost).min(1.5),
                    reason: format!(
                        "{} · {}",
                        resolved_profile.label(),
                        if is_final_chorus { "Final Chorus" } else { section_meta.section.label() }
                    ),
                };
            }
        }

        MotionDirectorDecision {
            primary_system: manual_system,
            secondary_system: None,
            semantic,
            is_final_chorus,
            intensity: 0.9 * energy_boost,
            reason: "Conservative fallback".to_string(),
        }
    }
}
