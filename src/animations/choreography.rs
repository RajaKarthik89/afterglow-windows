use crate::lyrics::models::{LyricDocument, LyricLine, LyricTiming, LyricWord};
use crate::utils::color::Color;
use crate::utils::math::{deterministic_uuid_string, smoothstep, Size};

pub struct PreviewLyricsEngine;

impl PreviewLyricsEngine {
    pub const LOOP_DURATION: f64 = 36.0;
    pub const SAMPLE_ARTIST: &'static str = "Afterglow Studio";
    pub const SAMPLE_TITLE: &'static str = "Preview Reel";

    pub fn sample_document() -> LyricDocument {
        let phrases: &[(f64, f64, &[(&str, f64)])] = &[
            (0.0, 3.8, &[("we", 0.0), ("drew", 0.35), ("the", 0.72), ("stars", 0.95), ("ourselves", 1.55), ("out", 2.3), ("of", 2.6), ("nothing", 2.85)]),
            (3.9, 8.2, &[("midnight", 3.9), ("spills", 4.55), ("across", 5.05), ("the", 5.6), ("glass", 5.85), ("tonight", 6.55)]),
            (8.3, 12.6, &[("i", 8.3), ("keep", 8.65), ("your", 9.05), ("echo", 9.4), ("folded", 10.05), ("in", 10.65), ("the", 10.9), ("light", 11.15)]),
            (12.7, 16.8, &[("every", 12.7), ("lamp", 13.25), ("along", 13.75), ("the", 14.2), ("harbor", 14.45), ("fades", 15.1), ("to", 15.65), ("gold", 15.9)]),
            (16.9, 21.2, &[("hold", 16.9), ("the", 17.35), ("frequency", 17.6), ("until", 18.65), ("we", 19.2), ("drift", 19.55), ("awake", 20.1)]),
            (21.3, 25.8, &[("you", 21.3), ("hear", 21.65), ("the", 22.0), ("city", 22.25), ("breathing", 22.85), ("slow", 23.65), ("and", 24.15), ("wide", 24.45)]),
            (25.9, 30.6, &[("paper", 25.9), ("lanterns", 26.45), ("climbing", 27.15), ("through", 27.85), ("the", 28.3), ("rain", 28.55), ("again", 29.3)]),
            (30.7, 35.6, &[("turn", 30.7), ("the", 31.05), ("dial", 31.3), ("and", 31.85), ("let", 32.15), ("the", 32.45), ("afterglow", 32.75), ("remain", 33.85)]),
        ];
        let mut lines = Vec::with_capacity(phrases.len());
        for &(start, end, items) in phrases {
            let mut words = Vec::with_capacity(items.len());
            for (idx, &(text, w_start)) in items.iter().enumerate() {
                let w_end = if idx + 1 < items.len() {
                    items[idx + 1].1
                } else {
                    end
                };
                words.push(LyricWord::new(text, w_start, Some(w_end)));
            }
            let text = items.iter().map(|i| i.0).collect::<Vec<_>>().join(" ");
            lines.push(LyricLine::new(start, text, words));
        }
        LyricDocument::new(
            Self::SAMPLE_TITLE,
            Self::SAMPLE_ARTIST,
            "Sample preview",
            lines,
            LyricTiming::Word,
        )
        .with_metadata(Some("Built-in demo".to_string()), Some(Self::LOOP_DURATION), None, None)
    }

    pub fn looped_position(time: f64) -> f64 {
        let wrapped = time % Self::LOOP_DURATION;
        if wrapped < 0.0 {
            wrapped + Self::LOOP_DURATION
        } else {
            wrapped
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RenderLine {
    pub index: usize,
    pub start: f64,
    pub end: f64,
    pub text: String,
    pub words: Vec<LyricWord>,
    pub is_word_synced: bool,
    pub average_word_duration: f64,
}

#[derive(Clone, Debug)]
pub struct RenderMoment {
    pub index: usize,
    pub line_idx: usize,
    pub start: f64,
    pub end: f64,
    pub fade_out: f64,
    pub average_length: f64,
}

#[derive(Clone, Debug)]
pub struct RenderStageData {
    pub lines: Vec<RenderLine>,
    pub position: f64,
    pub clock: f64,
    pub size: Size,
    pub font_size: f64,
    pub text_scale: f64,
    pub font_name: String,
    pub text: Color,
    pub accent: Color,
    pub secondary: Color,
    pub is_sample: bool,
    pub is_plain: bool,
    pub source_label: String,
    pub track_title: String,
    pub track_artist: String,
    pub progress: f64,
}

impl RenderStageData {
    pub fn current_line_index(&self) -> Option<usize> {
        if self.lines.is_empty() {
            return None;
        }
        if self.is_plain {
            return Some(0);
        }
        let mut found = None;
        for (idx, line) in self.lines.iter().enumerate() {
            if line.start <= self.position + 0.05 {
                found = Some(idx);
            }
        }
        found
    }

    pub fn current_line(&self) -> Option<&RenderLine> {
        self.current_line_index().and_then(|i| self.lines.get(i))
    }

    pub fn active_moment(&self) -> Option<RenderMoment> {
        if self.is_plain {
            return None;
        }
        let mut found = None;
        for (idx, line) in self.lines.iter().enumerate() {
            let start = line.words.first().map(|w| w.start).unwrap_or(line.start);
            if start <= self.position {
                found = Some(idx);
            }
        }
        let idx = found?;
        let line = &self.lines[idx];
        let first = line.words.first()?;
        let last = line.words.last()?;
        let last_end = last.end.unwrap_or(last.start + 0.45);
        let fade_out = smoothstep((self.position - last_end) / 0.85);
        Some(RenderMoment {
            index: idx,
            line_idx: idx,
            start: first.start,
            end: last_end,
            fade_out,
            average_length: line.average_word_duration,
        })
    }
}

pub struct RenderChoreography;

impl RenderChoreography {
    pub fn build_lines(document: &LyricDocument) -> Vec<RenderLine> {
        let count = document.lines.len();
        document
            .lines
            .iter()
            .enumerate()
            .map(|(index, line)| {
                let next_start = if index + 1 < count {
                    document.lines[index + 1].start
                } else {
                    line.start + 4.5
                };
                let fallback_end = if document.timing == LyricTiming::Plain {
                    line.start + 4.0
                } else {
                    next_start.min(line.start + 7.5).max(line.start + 0.8)
                };
                if document.timing == LyricTiming::Word && !line.words.is_empty() {
                    let mut normalized = Vec::with_capacity(line.words.len());
                    for (wi, w) in line.words.iter().enumerate() {
                        let def_end = if wi + 1 < line.words.len() {
                            line.words[wi + 1].start
                        } else {
                            fallback_end
                        };
                        let end = w.end.unwrap_or(def_end).max(w.start + 0.06);
                        normalized.push(LyricWord {
                            id: w.id.clone(),
                            text: w.text.clone(),
                            start: w.start,
                            end: Some(end),
                        });
                    }
                    let start = normalized.first().map(|w| w.start).unwrap_or(line.start);
                    let end = normalized
                        .last()
                        .and_then(|w| w.end)
                        .unwrap_or(fallback_end)
                        .max(start + 0.1);
                    let avg = normalized
                        .iter()
                        .map(|w| (w.end.unwrap_or(w.start + 0.25) - w.start).max(0.08))
                        .sum::<f64>()
                        / normalized.len() as f64;
                    return RenderLine {
                        index,
                        start,
                        end,
                        text: line.text.clone(),
                        words: normalized,
                        is_word_synced: true,
                        average_word_duration: avg.max(0.08),
                    };
                }
                let paced = distribute_words_for_display(&line.text, line.start, fallback_end, index);
                let end = paced.last().and_then(|w| w.end).unwrap_or(fallback_end);
                let avg = if paced.is_empty() {
                    0.35
                } else {
                    paced
                        .iter()
                        .map(|w| (w.end.unwrap_or(w.start + 0.25) - w.start).max(0.08))
                        .sum::<f64>()
                        / paced.len() as f64
                };
                RenderLine {
                    index,
                    start: line.start,
                    end: end.max(line.start + 0.2),
                    text: line.text.clone(),
                    words: paced,
                    is_word_synced: false,
                    average_word_duration: avg.max(0.08),
                }
            })
            .collect()
    }
}

fn distribute_words_for_display(text: &str, start: f64, end: f64, seed: usize) -> Vec<LyricWord> {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let total: usize = tokens.iter().map(|t| t.chars().count().max(1)).sum();
    if total == 0 {
        return Vec::new();
    }
    let span = (end - start).max(0.4);
    let mut cursor = start;
    tokens
        .into_iter()
        .enumerate()
        .map(|(i, tok)| {
            let share = span * (tok.chars().count().max(1) as f64 / total as f64);
            let w_end = cursor + share;
            let w = LyricWord {
                id: deterministic_uuid_string((seed * 1000 + i) as i64),
                text: tok.to_string(),
                start: cursor,
                end: Some(w_end),
            };
            cursor = w_end;
            w
        })
        .collect()
}

pub fn word_icon_glyph(word: &str) -> Option<&'static str> {
    let clean: String = word
        .chars()
        .filter(|c| c.is_alphabetic())
        .flat_map(|c| c.to_lowercase())
        .collect();
    if clean.len() <= 2 {
        return None;
    }
    let icon = match clean.as_str() {
        "star" | "stars" | "light" | "lights" | "shine" | "glow" | "afterglow" | "spark" => "✦",
        "fire" | "burn" | "flame" | "flames" | "ember" | "embers" | "heat" => "◆",
        "heart" | "love" | "prema" | "kiss" | "darling" => "♥",
        "rain" | "water" | "ocean" | "waves" | "wave" | "tide" | "drop" => "≈",
        "moon" | "night" | "midnight" | "shadow" | "dark" => "☾",
        "sun" | "gold" | "morning" | "dawn" | "bright" => "☼",
        "music" | "song" | "note" | "echo" | "sound" | "beat" => "♪",
        "time" | "clock" | "hour" | "forever" | "always" => "◷",
        "sky" | "cloud" | "clouds" | "fly" | "flying" | "wings" => "☁",
        "wind" | "drift" | "breathe" | "breathing" | "air" => "〰",
        _ => return None,
    };
    Some(icon)
}
