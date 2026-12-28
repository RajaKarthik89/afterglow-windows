use crate::lyrics::matching::TrackTextNormalizer;
use crate::utils::math::{deterministic_uuid_string, stable_seed};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum LyricTiming {
    Word,
    Line,
    Plain,
}

impl LyricTiming {
    pub fn rank(self) -> u8 {
        match self {
            Self::Word => 3,
            Self::Line => 2,
            Self::Plain => 1,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Word => "word",
            Self::Line => "line",
            Self::Plain => "plain",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LyricWord {
    pub id: String,
    pub text: String,
    pub start: f64,
    pub end: Option<f64>,
}

impl LyricWord {
    pub fn new(text: impl Into<String>, start: f64, end: Option<f64>) -> Self {
        let t = text.into();
        let seed = stable_seed(&t).wrapping_add((start * 1000.0) as i64);
        Self {
            id: deterministic_uuid_string(seed),
            text: t,
            start,
            end,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LyricLine {
    pub id: String,
    pub start: f64,
    pub text: String,
    pub words: Vec<LyricWord>,
}

impl LyricLine {
    pub fn new(start: f64, text: impl Into<String>, words: Vec<LyricWord>) -> Self {
        let t = text.into();
        let seed = stable_seed(&t).wrapping_add((start * 1000.0) as i64);
        Self {
            id: deterministic_uuid_string(seed),
            start,
            text: t,
            words,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LyricDocument {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub source_name: String,
    pub lines: Vec<LyricLine>,
    pub timing: LyricTiming,
    pub album: Option<String>,
    pub duration: Option<f64>,
    pub track_identifier: Option<String>,
    pub isrc: Option<String>,
}

impl LyricDocument {
    pub fn new(
        title: impl Into<String>,
        artist: impl Into<String>,
        source_name: impl Into<String>,
        lines: Vec<LyricLine>,
        timing: LyricTiming,
    ) -> Self {
        let t = title.into();
        let a = artist.into();
        let s = source_name.into();
        let seed = stable_seed(&format!("{a}|{t}|{s}"));
        Self {
            id: deterministic_uuid_string(seed),
            title: t,
            artist: a,
            source_name: s,
            lines,
            timing,
            album: None,
            duration: None,
            track_identifier: None,
            isrc: None,
        }
    }

    pub fn with_metadata(
        mut self,
        album: Option<String>,
        duration: Option<f64>,
        track_identifier: Option<String>,
        isrc: Option<String>,
    ) -> Self {
        self.album = album;
        self.duration = duration;
        self.track_identifier = track_identifier;
        self.isrc = isrc;
        self
    }

    pub fn identity(&self) -> String {
        Self::identity_key(&self.artist, &self.title)
    }

    pub fn identity_key(artist: &str, title: &str) -> String {
        format!(
            "{}|{}",
            TrackTextNormalizer::normalize(artist),
            TrackTextNormalizer::normalize(title)
        )
    }

    pub fn line_at(&self, time: f64) -> Option<(usize, &LyricLine)> {
        if self.lines.is_empty() {
            return None;
        }
        let mut low = 0usize;
        let mut high = self.lines.len();
        while low < high {
            let mid = (low + high) / 2;
            if self.lines[mid].start <= time {
                low = mid + 1;
            } else {
                high = mid;
            }
        }
        let idx = low.saturating_sub(1);
        if self.lines[idx].start <= time {
            Some((idx, &self.lines[idx]))
        } else {
            None
        }
    }

    pub fn word_mark_count(&self) -> usize {
        self.lines.iter().map(|l| l.words.len()).sum()
    }

    pub fn export_lrc(&self) -> String {
        self.lines
            .iter()
            .map(|line| {
                if self.timing == LyricTiming::Plain {
                    return line.text.clone();
                }
                let total_ms = (line.start.max(0.0) * 1000.0).round() as u64;
                let m = total_ms / 60_000;
                let s = (total_ms % 60_000) / 1000;
                let cs = (total_ms % 1000) / 10;
                if !line.words.is_empty() {
                    let wt = line
                        .words
                        .iter()
                        .map(|w| {
                            let wm = (w.start.max(0.0) * 1000.0).round() as u64;
                            format!(
                                "<{:02}:{:02}.{:02}>{}",
                                wm / 60_000,
                                (wm % 60_000) / 1000,
                                (wm % 1000) / 10,
                                w.text
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(" ");
                    format!("[{m:02}:{s:02}.{cs:02}]{wt}")
                } else {
                    format!("[{m:02}:{s:02}.{cs:02}]{}", line.text)
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

pub fn visible_presentation_range(count: usize, active_index: Option<usize>, radius: usize) -> Option<(usize, usize)> {
    if count == 0 {
        return None;
    }
    let visible_count = count.min((radius * 2 + 1).max(1));
    let Some(active) = active_index else {
        return Some((0, visible_count - 1));
    };
    let center = active.min(count - 1);
    let start = center.saturating_sub(radius).min(count - visible_count);
    Some((start, start + visible_count - 1))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LyricsSearchQuery {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: Option<f64>,
    pub isrc: Option<String>,
}

impl LyricsSearchQuery {
    pub fn is_empty(&self) -> bool {
        TrackTextNormalizer::normalize(&self.title).is_empty()
            && TrackTextNormalizer::normalize(&self.artist).is_empty()
            && TrackTextNormalizer::normalize(&self.album).is_empty()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LyricsSearchResult {
    pub document: LyricDocument,
    pub provider_name: String,
    pub confidence: f64,
}

impl LyricsSearchResult {
    pub fn has_synchronized_lyrics(&self) -> bool {
        self.document.timing != LyricTiming::Plain
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ProviderQueryAttempt {
    pub provider_id: String,
    pub provider_name: String,
    pub query_kind: String,
    pub query_string: String,
    pub http_status: Option<u16>,
    pub result_count: usize,
    pub matched_title: Option<String>,
    pub matched_artist: Option<String>,
    pub confidence: Option<f64>,
    pub outcome: String,
    pub latency_ms: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProviderHealthSnapshot {
    pub provider_id: String,
    pub display_name: String,
    pub available: bool,
    pub is_cooling_down: bool,
    pub consecutive_failures: u32,
    pub total_requests: u32,
    pub total_failures: u32,
    pub average_latency_ms: f64,
}
