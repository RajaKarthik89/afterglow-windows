use std::collections::{HashMap, HashSet};

use crate::animations::presets::AnimationPresetID;
use crate::lyrics::matching::TrackTextNormalizer;
use crate::lyrics::models::{LyricDocument, LyricTiming};
use crate::utils::math::clamp;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MusicalSection {
    Intro,
    Verse,
    PreChorus,
    Chorus,
    PostChorus,
    Bridge,
    Outro,
    Unknown,
}

impl MusicalSection {
    pub fn label(self) -> &'static str {
        match self {
            Self::Intro => "Intro",
            Self::Verse => "Verse",
            Self::PreChorus => "Pre-Chorus",
            Self::Chorus => "Chorus",
            Self::PostChorus => "Post-Chorus",
            Self::Bridge => "Bridge",
            Self::Outro => "Outro",
            Self::Unknown => "Standard",
        }
    }

    pub fn default_energy(self) -> f64 {
        match self {
            Self::Intro => 0.36,
            Self::Verse => 0.50,
            Self::PreChorus => 0.70,
            Self::Chorus => 0.96,
            Self::PostChorus => 0.80,
            Self::Bridge => 0.62,
            Self::Outro => 0.34,
            Self::Unknown => 0.55,
        }
    }

    pub fn is_high_energy(self) -> bool {
        matches!(self, Self::Chorus | Self::PostChorus | Self::PreChorus)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AnalyzedLineMeta {
    pub index: usize,
    pub section: MusicalSection,
    pub intensity: f64,
    pub has_explicit_tag: bool,
    pub word_density: f64,
    pub is_repeated: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SectionAnalysis {
    pub lines: Vec<AnalyzedLineMeta>,
    pub has_confident_sections: bool,
    pub estimated_beat_interval: f64,
    pub source_summary: String,
}

impl SectionAnalysis {
    pub fn meta(&self, line_index: usize) -> AnalyzedLineMeta {
        self.lines.get(line_index).cloned().unwrap_or(AnalyzedLineMeta {
            index: line_index,
            section: MusicalSection::Unknown,
            intensity: 0.55,
            has_explicit_tag: false,
            word_density: 2.0,
            is_repeated: false,
        })
    }
}

pub struct MusicStructureAnalyzer;

impl MusicStructureAnalyzer {
    pub fn analyze(document: &LyricDocument, known_bpm: Option<f64>) -> SectionAnalysis {
        let valid_bpm = known_bpm.filter(|&b| (40.0..=220.0).contains(&b));
        let lines = &document.lines;
        if lines.is_empty() {
            return SectionAnalysis {
                lines: Vec::new(),
                has_confident_sections: false,
                estimated_beat_interval: valid_bpm.map(|b| 60.0 / b).unwrap_or(0.55),
                source_summary: "No lines".to_string(),
            };
        }
        if document.timing == LyricTiming::Plain {
            let meta = (0..lines.len())
                .map(|i| AnalyzedLineMeta {
                    index: i,
                    section: MusicalSection::Unknown,
                    intensity: 0.5,
                    has_explicit_tag: false,
                    word_density: 1.5,
                    is_repeated: false,
                })
                .collect();
            return SectionAnalysis {
                lines: meta,
                has_confident_sections: false,
                estimated_beat_interval: valid_bpm.map(|b| 60.0 / b).unwrap_or(0.60),
                source_summary: "Unsynced fallback".to_string(),
            };
        }

        let mut norm_texts = Vec::with_capacity(lines.len());
        let mut counts: HashMap<String, usize> = HashMap::new();
        for l in lines {
            let n = TrackTextNormalizer::normalize(&l.text);
            if n.split_whitespace().count() >= 3 {
                *counts.entry(n.clone()).or_insert(0) += 1;
            }
            norm_texts.push(n);
        }

        let mut explicit_sections: Vec<Option<MusicalSection>> = Vec::with_capacity(lines.len());
        let mut found_explicit = false;
        for l in lines {
            let tag = parse_leading_section_tag(&l.text);
            if tag.is_some() {
                found_explicit = true;
            }
            explicit_sections.push(tag);
        }

        let repeated: HashSet<usize> = norm_texts
            .iter()
            .enumerate()
            .filter(|(_, n)| counts.get(*n).copied().unwrap_or(0) >= 2)
            .map(|(i, _)| i)
            .collect();

        let mut onset_deltas = Vec::new();
        let mut word_densities = Vec::with_capacity(lines.len());
        for (idx, line) in lines.iter().enumerate() {
            let next_start = if idx + 1 < lines.len() {
                lines[idx + 1].start
            } else {
                line.start + 3.5
            };
            let span = (next_start - line.start).clamp(0.6, 8.0);
            let wc = if line.words.is_empty() {
                line.text.split_whitespace().count().max(1)
            } else {
                line.words.len()
            };
            word_densities.push(wc as f64 / span);
            if !line.words.is_empty() {
                for wi in 1..line.words.len() {
                    let delta = line.words[wi].start - line.words[wi - 1].start;
                    if (0.22..=1.25).contains(&delta) {
                        onset_deltas.push(delta);
                    }
                }
            } else if idx > 0 {
                let gap = line.start - lines[idx - 1].start;
                if (0.45..=4.0).contains(&gap) {
                    onset_deltas.push(gap / 4.0);
                }
            }
        }

        let avg_density = word_densities.iter().sum::<f64>() / word_densities.len().max(1) as f64;
        onset_deltas.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let estimated_beat = if let Some(bpm) = valid_bpm {
            60.0 / bpm
        } else if !onset_deltas.is_empty() {
            onset_deltas[onset_deltas.len() / 2].clamp(0.32, 0.85)
        } else {
            0.54
        };

        let has_repeated_chorus = repeated.len() >= 3.max(lines.len() / 8);
        let confident = found_explicit || has_repeated_chorus;

        let mut analyzed = Vec::with_capacity(lines.len());
        let mut cur_explicit: Option<MusicalSection> = None;
        let total = lines.len();
        for idx in 0..total {
            if let Some(exp) = explicit_sections[idx] {
                cur_explicit = Some(exp);
            }
            let is_rep = repeated.contains(&idx);
            let ratio = idx as f64 / total.saturating_sub(1).max(1) as f64;
            let df = clamp(word_densities[idx] / (avg_density * 1.45).max(0.8), 0.15, 1.0);
            let section = if let Some(exp) = cur_explicit {
                exp
            } else if !confident {
                MusicalSection::Unknown
            } else if is_rep {
                MusicalSection::Chorus
            } else if idx <= 1 || (idx == 0 && lines[idx].start > 6.0) {
                MusicalSection::Intro
            } else if idx + 1 < total && repeated.contains(&(idx + 1)) {
                MusicalSection::PreChorus
            } else if idx > 0 && repeated.contains(&(idx - 1)) && ratio < 0.85 {
                MusicalSection::PostChorus
            } else if ratio >= 0.90 {
                MusicalSection::Outro
            } else if (0.62..0.82).contains(&ratio) {
                MusicalSection::Bridge
            } else {
                MusicalSection::Verse
            };
            let intensity = clamp(section.default_energy() * 0.68 + df * 0.32, 0.25, 1.0);
            analyzed.push(AnalyzedLineMeta {
                index: idx,
                section,
                intensity,
                has_explicit_tag: explicit_sections[idx].is_some(),
                word_density: word_densities[idx],
                is_repeated: is_rep,
            });
        }

        let base_summary = if found_explicit {
            "Explicit section tags"
        } else if has_repeated_chorus {
            "Detected repeated chorus structure"
        } else {
            "Conservative fallback (no section tags)"
        };
        let summary = match valid_bpm {
            Some(b) => format!("{base_summary} · {:.0} BPM", b.round()),
            None => base_summary.to_string(),
        };

        SectionAnalysis {
            lines: analyzed,
            has_confident_sections: confident,
            estimated_beat_interval: estimated_beat,
            source_summary: summary,
        }
    }

    pub fn beat_pulse(time: f64, beat_interval: f64, is_playing: bool) -> f64 {
        if !is_playing || beat_interval <= 0.1 {
            return 0.0;
        }
        let mut phase = (time / beat_interval) % 1.0;
        if phase < 0.0 {
            phase += 1.0;
        }
        (-phase * 5.2).exp()
    }
}

fn parse_leading_section_tag(text: &str) -> Option<MusicalSection> {
    let trimmed = text.trim_start();
    let stripped = trimmed
        .trim_start_matches('[')
        .trim_start_matches('(')
        .trim_start();
    let low = stripped.to_lowercase();
    for (prefix, sec) in [
        ("pre-chorus", MusicalSection::PreChorus),
        ("pre chorus", MusicalSection::PreChorus),
        ("prechorus", MusicalSection::PreChorus),
        ("post-chorus", MusicalSection::PostChorus),
        ("post chorus", MusicalSection::PostChorus),
        ("postchorus", MusicalSection::PostChorus),
        ("intro", MusicalSection::Intro),
        ("verse", MusicalSection::Verse),
        ("chorus", MusicalSection::Chorus),
        ("hook", MusicalSection::Chorus),
        ("refrain", MusicalSection::Chorus),
        ("bridge", MusicalSection::Bridge),
        ("outro", MusicalSection::Outro),
    ] {
        if let Some(after) = low.strip_prefix(prefix) {
            let valid_boundary = after
                .chars()
                .next()
                .map(|c| !c.is_alphanumeric())
                .unwrap_or(true);
            if valid_boundary {
                return Some(sec);
            }
        }
    }
    None
}

pub struct MusicAwareDirector;

impl MusicAwareDirector {
    pub fn preset_for(
        section: MusicalSection,
        intensity: f64,
        fallback: AnimationPresetID,
        track_seed: i64,
    ) -> AnimationPresetID {
        let s = track_seed.unsigned_abs() as usize;
        match section {
            MusicalSection::Intro => {
                if s % 2 == 0 {
                    AnimationPresetID::BlurReveal
                } else {
                    AnimationPresetID::SpotlightReveal
                }
            }
            MusicalSection::Verse => {
                const POOL: [AnimationPresetID; 4] = [
                    AnimationPresetID::DepthParallax,
                    AnimationPresetID::TypewriterReveal,
                    AnimationPresetID::BlurReveal,
                    AnimationPresetID::LetterCascade,
                ];
                POOL[s % POOL.len()]
            }
            MusicalSection::PreChorus => {
                if intensity > 0.72 {
                    AnimationPresetID::VerticalShutter
                } else {
                    AnimationPresetID::LetterSqueeze
                }
            }
            MusicalSection::Chorus => {
                const POOL: [AnimationPresetID; 5] = [
                    AnimationPresetID::WordSlam,
                    AnimationPresetID::RadialBurst,
                    AnimationPresetID::ParticleFormation,
                    AnimationPresetID::ElasticPop,
                    AnimationPresetID::KineticStack,
                ];
                POOL[(s + 1) % POOL.len()]
            }
            MusicalSection::PostChorus => {
                if intensity > 0.78 {
                    AnimationPresetID::NeonFlicker
                } else {
                    AnimationPresetID::WaveTypography
                }
            }
            MusicalSection::Bridge => {
                const POOL: [AnimationPresetID; 4] = [
                    AnimationPresetID::LiquidMorph,
                    AnimationPresetID::SmokeAndEmbers,
                    AnimationPresetID::EchoTrail,
                    AnimationPresetID::ScrambleDecode,
                ];
                POOL[(s + 2) % POOL.len()]
            }
            MusicalSection::Outro => AnimationPresetID::CinematicZoom,
            MusicalSection::Unknown => fallback,
        }
    }
}
