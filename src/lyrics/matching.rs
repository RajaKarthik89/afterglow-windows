use std::collections::HashSet;

use crate::lyrics::models::{LyricDocument, LyricTiming, LyricsSearchQuery};
use crate::lyrics::multilingual::TeluguTransliterator;
use crate::media::metadata::PlaybackSnapshot;

pub struct TrackTextNormalizer;

impl TrackTextNormalizer {
    const NOISE_TERMS: &'static [&'static str] = &[
        "remaster", "remastered", "remix", "radio edit", "edit", "version",
        "live", "acoustic", "mono", "stereo", "deluxe", "bonus", "feat", "ft",
        "featuring", "explicit", "clean", "anniversary", "mix", "demo",
        "session", "original", "official", "audio", "video", "from ",
        "motion picture", "soundtrack", "instrumental", "karaoke", "sped up",
        "slowed", "reverb", "ost", "telugu", "tamil", "hindi", "kannada",
        "malayalam",
    ];

    const VERSION_KEYWORDS: &'static [&'static str] = &[
        "live", "remix", "acoustic", "instrumental", "karaoke", "sped", "slowed",
        "reverb", "cover", "tribute", "8d", "nightcore", "demo", "unplugged", "orchestral",
    ];

    const DUB_LANGUAGE_KEYWORDS: &'static [&'static str] = &[
        "hindi", "tamil", "kannada", "malayalam", "bengali", "punjabi", "marathi", "english",
    ];

    pub fn normalize(value: &str) -> String {
        let mut out = String::with_capacity(value.len());
        let mut last_space = true;
        for ch in value.chars() {
            let v = ch as u32;
            if v < 128 {
                if ch.is_ascii_alphanumeric() {
                    out.push(ch.to_ascii_lowercase());
                    last_space = false;
                } else if !last_space {
                    out.push(' ');
                    last_space = true;
                }
            } else if (0x0900..=0x0DFF).contains(&v) {
                out.push(ch);
                last_space = false;
            } else if let Some(folded) = fold_latin_diacritic(ch) {
                out.push(folded);
                last_space = false;
            } else if ch.is_alphanumeric() {
                for lc in ch.to_lowercase() {
                    out.push(lc);
                }
                last_space = false;
            } else if !last_space {
                out.push(' ');
                last_space = true;
            }
        }
        out.trim().to_string()
    }

    pub fn clean_title(title: &str) -> String {
        let mut result = strip_noise_brackets(title, Self::NOISE_TERMS);
        if let Some(pos) = result.find(" - ") {
            let tail = result[pos + 3..].trim().to_lowercase();
            let tail_stripped = tail
                .trim_start_matches(|c: char| c.is_ascii_digit() || c.is_whitespace());
            if [
                "remaster", "single", "live", "acoustic", "radio edit", "edit", "mix",
                "version", "bonus", "mono", "stereo", "deluxe", "extended", "instrumental",
                "from ", "original", "anniversary", "demo", "session",
            ]
            .iter()
            .any(|p| tail_stripped.starts_with(p))
            {
                result = result[..pos].trim().to_string();
            }
        }
        for feat in [" feat. ", " feat ", " ft. ", " ft ", " featuring "] {
            let low = result.to_lowercase();
            if let Some(pos) = low.find(feat) {
                result = result[..pos].trim().to_string();
            }
        }
        result.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn clean_album(album: &str) -> String {
        let mut result = strip_noise_brackets(album, Self::NOISE_TERMS);
        let low = result.to_lowercase();
        for suffix in [" original motion picture soundtrack", " soundtrack", " ost"] {
            if low.ends_with(suffix) {
                result = result[..result.len() - suffix.len()].trim().to_string();
                break;
            }
        }
        result.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn strip_subtitle(title: &str) -> String {
        let cleaned = Self::clean_title(title);
        strip_all_brackets(&cleaned)
    }

    pub fn strip_leading_artist(candidate_title: &str, artist: &str) -> String {
        let norm_artist = Self::normalize(&Self::primary_artist(artist));
        if norm_artist.is_empty() {
            return candidate_title.to_string();
        }
        for sep in [" - ", " – ", " — "] {
            if let Some((prefix, rest)) = candidate_title.split_once(sep) {
                let np = Self::normalize(prefix);
                if !np.is_empty()
                    && (np == norm_artist || np.contains(&norm_artist) || norm_artist.contains(&np))
                {
                    let trimmed = rest.trim();
                    if !trimmed.is_empty() {
                        return trimmed.to_string();
                    }
                }
            }
        }
        candidate_title.to_string()
    }

    pub fn primary_artist(artist: &str) -> String {
        let mut s = artist.to_string();
        for feat in [" feat. ", " feat ", " ft. ", " ft ", " featuring "] {
            let low = s.to_lowercase();
            if let Some(pos) = low.find(feat) {
                s = s[..pos].trim().to_string();
            }
        }
        let s = strip_all_brackets(&s);
        for sep in [", ", " & ", " x ", " X ", "; ", " / ", " with "] {
            if let Some((first, _)) = s.split_once(sep) {
                let trimmed = first.trim();
                if !trimmed.is_empty() {
                    return trimmed.to_string();
                }
            }
        }
        s.trim().to_string()
    }

    pub fn artist_variants(artist: &str) -> Vec<String> {
        let mut list = Vec::new();
        let mut seen = HashSet::new();
        let mut push = |val: String| {
            let norm = val.split_whitespace().collect::<Vec<_>>().join(" ");
            if !norm.is_empty() && seen.insert(norm.to_lowercase()) {
                list.push(norm);
            }
        };
        let primary = Self::primary_artist(artist);
        push(artist.to_string());
        push(primary.clone());
        let no_dots = primary.replace('.', " ");
        push(no_dots.clone());
        let tokens: Vec<&str> = no_dots.split_whitespace().collect();
        if tokens.len() >= 2 {
            let initials: Vec<&str> = tokens.iter().copied().filter(|t| t.len() == 1).collect();
            let surnames: Vec<&str> = tokens.iter().copied().filter(|t| t.len() > 1).collect();
            if !initials.is_empty() && !surnames.is_empty() {
                push(format!("{}{}", initials.join(""), format!(" {}", surnames.join(" "))));
                push(format!("{} {}", surnames.join(" "), initials.join(" ")));
                push(surnames.join(" "));
            }
        }
        list
    }

    pub fn normalized_artist_identity_tokens(artist: &str) -> HashSet<String> {
        let expanded = Self::normalize(artist);
        let mut tokens = HashSet::new();
        for token in expanded.split_whitespace() {
            if matches!(token, "feat" | "ft" | "featuring" | "with" | "and") {
                continue;
            }
            if token.len() == 2 && token.bytes().all(|b| b.is_ascii_alphabetic()) {
                tokens.insert(token.to_string());
                for ch in token.chars() {
                    tokens.insert(ch.to_string());
                }
            } else {
                tokens.insert(token.to_string());
            }
        }
        tokens
    }

    pub fn version_mismatch_penalty(
        query_title: &str,
        candidate_title: &str,
        query_album: &str,
        query_genre: Option<&str>,
    ) -> f64 {
        let qt: HashSet<String> = Self::normalize(query_title)
            .split_whitespace()
            .map(String::from)
            .collect();
        let ct: HashSet<String> = Self::normalize(candidate_title)
            .split_whitespace()
            .map(String::from)
            .collect();
        let qv: HashSet<&str> = Self::VERSION_KEYWORDS
            .iter()
            .copied()
            .filter(|k| qt.contains(*k))
            .collect();
        let cv: HashSet<&str> = Self::VERSION_KEYWORDS
            .iter()
            .copied()
            .filter(|k| ct.contains(*k))
            .collect();
        let mut penalty = 0.0;
        if qv != cv {
            let extra: Vec<&str> = cv.difference(&qv).copied().collect();
            let missing: Vec<&str> = qv.difference(&cv).copied().collect();
            if !extra.is_empty() {
                let severe = extra.iter().any(|k| {
                    matches!(
                        *k,
                        "karaoke" | "tribute" | "cover" | "instrumental" | "8d" | "nightcore" | "sped" | "slowed"
                    )
                });
                penalty -= if severe { 0.35 } else { 0.18 };
            } else if !missing.is_empty() {
                penalty -= 0.10;
            }
        }
        let q_ctx: HashSet<String> = Self::normalize(&format!("{query_title} {query_album} {}", query_genre.unwrap_or("")))
            .split_whitespace()
            .map(String::from)
            .collect();
        let c_dubs: HashSet<&str> = Self::DUB_LANGUAGE_KEYWORDS
            .iter()
            .copied()
            .filter(|k| ct.contains(*k))
            .collect();
        let q_dubs: HashSet<&str> = Self::DUB_LANGUAGE_KEYWORDS
            .iter()
            .copied()
            .filter(|k| q_ctx.contains(*k))
            .collect();
        if !c_dubs.is_empty() && c_dubs.is_disjoint(&q_dubs) {
            let is_te = query_genre
                .map(|g| g.to_lowercase().contains("telugu"))
                .unwrap_or(false);
            penalty -= if !q_dubs.is_empty() || is_te { 0.42 } else { 0.28 };
        }
        penalty
    }
}

fn strip_noise_brackets(input: &str, noise_terms: &[&str]) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '(' || chars[i] == '[' {
            let close = if chars[i] == '(' { ')' } else { ']' };
            if let Some(rel) = chars[i + 1..].iter().position(|&c| c == close) {
                let inner: String = chars[i + 1..i + 1 + rel].iter().collect();
                let inner_low = inner.to_lowercase();
                if noise_terms.iter().any(|t| inner_low.contains(t)) {
                    i = i + rel + 2;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_all_brackets(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut depth_p = 0i32;
    let mut depth_b = 0i32;
    for ch in input.chars() {
        match ch {
            '(' => depth_p += 1,
            ')' if depth_p > 0 => depth_p -= 1,
            '[' => depth_b += 1,
            ']' if depth_b > 0 => depth_b -= 1,
            _ if depth_p == 0 && depth_b == 0 => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn fold_latin_diacritic(ch: char) -> Option<char> {
    let folded = match ch {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'a',
        'ç' | 'Ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' | 'È' | 'É' | 'Ê' | 'Ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' | 'Ì' | 'Í' | 'Î' | 'Ï' => 'i',
        'ñ' | 'Ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' => 'o',
        'ù' | 'ú' | 'û' | 'ü' | 'Ù' | 'Ú' | 'Û' | 'Ü' => 'u',
        'ý' | 'ÿ' | 'Ý' | 'Ÿ' => 'y',
        'š' | 'Š' => 's',
        'ž' | 'Ž' => 'z',
        'ć' | 'č' | 'Ć' | 'Č' => 'c',
        'ł' | 'Ł' => 'l',
        _ => return None,
    };
    Some(folded)
}

#[derive(Clone, Debug, PartialEq)]
pub struct LyricsConfidenceBreakdown {
    pub isrc_match: bool,
    pub title_score: f64,
    pub artist_score: f64,
    pub album_score: f64,
    pub duration_score: f64,
    pub timing_bonus: f64,
    pub total: f64,
}

impl LyricsConfidenceBreakdown {
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if self.isrc_match {
            parts.push("ISRC exact".to_string());
        }
        parts.push(format!("title {:.0}%", self.title_score * 100.0));
        if self.artist_score != 0.0 {
            parts.push(format!("artist {:+.0}%", self.artist_score * 100.0));
        }
        if self.album_score > 0.0 {
            parts.push(format!("album +{:.0}%", self.album_score * 100.0));
        }
        if self.duration_score != 0.0 {
            parts.push(format!("duration {:+.0}%", self.duration_score * 100.0));
        }
        if self.timing_bonus > 0.0 {
            parts.push(format!("timing +{:.0}%", self.timing_bonus * 100.0));
        }
        parts.join(" · ")
    }
}

pub fn normalize_isrc(value: Option<&str>) -> Option<String> {
    let norm: String = value?
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if norm.is_empty() { None } else { Some(norm) }
}

pub struct LyricsConfidenceScorer;

impl LyricsConfidenceScorer {
    pub fn score(
        query: &LyricsSearchQuery,
        document: &LyricDocument,
        genre: Option<&str>,
    ) -> LyricsConfidenceBreakdown {
        let q_isrc = normalize_isrc(query.isrc.as_deref());
        let d_isrc = normalize_isrc(document.isrc.as_deref());
        if let (Some(q), Some(d)) = (q_isrc, d_isrc) {
            if q == d {
                let bonus = match document.timing {
                    LyricTiming::Word => 0.05,
                    LyricTiming::Line => 0.02,
                    LyricTiming::Plain => 0.0,
                };
                return LyricsConfidenceBreakdown {
                    isrc_match: true,
                    title_score: 1.0,
                    artist_score: 0.30,
                    album_score: 0.08,
                    duration_score: 0.07,
                    timing_bonus: bonus,
                    total: 1.0,
                };
            }
        }

        let title = TrackTextNormalizer::strip_leading_artist(&document.title, &document.artist);
        let q_title = TrackTextNormalizer::normalize(&query.title);
        let q_clean = TrackTextNormalizer::normalize(&TrackTextNormalizer::clean_title(&query.title));
        let q_sub = TrackTextNormalizer::normalize(&TrackTextNormalizer::strip_subtitle(&query.title));
        let d_title = TrackTextNormalizer::normalize(&title);
        let d_clean = TrackTextNormalizer::normalize(&TrackTextNormalizer::clean_title(&title));
        let d_sub = TrackTextNormalizer::normalize(&TrackTextNormalizer::strip_subtitle(&title));

        let q_compact = TeluguTransliterator::compact_key(&TrackTextNormalizer::strip_subtitle(&query.title));
        let d_compact = TeluguTransliterator::compact_key(&TrackTextNormalizer::strip_subtitle(&title));
        let q_phon = TeluguTransliterator::phonetic_compact_key(&TrackTextNormalizer::strip_subtitle(&query.title));
        let d_phon = TeluguTransliterator::phonetic_compact_key(&TrackTextNormalizer::strip_subtitle(&title));

        let mut title_score = 0.0;
        if !q_title.is_empty() && !d_title.is_empty() {
            if q_title == d_title {
                title_score = 0.55;
            } else if !q_clean.is_empty() && (q_clean == d_clean || q_clean == d_title) {
                title_score = 0.50;
            } else if !q_sub.is_empty() && q_sub == d_sub {
                title_score = 0.48;
            } else if !q_compact.is_empty() && q_compact == d_compact {
                title_score = 0.47;
            } else if !q_phon.is_empty() && q_phon == d_phon && q_phon.len() >= 4 {
                title_score = 0.44;
            } else if !q_sub.is_empty() && !d_sub.is_empty() && (d_title.contains(&q_sub) || q_sub.contains(&d_sub)) {
                title_score = 0.34;
            } else {
                let ov = token_overlap(
                    if q_sub.is_empty() { &q_clean } else { &q_sub },
                    if d_sub.is_empty() { &d_clean } else { &d_sub },
                );
                let pov = token_overlap(
                    &TeluguTransliterator::phonetic_key(if q_sub.is_empty() { &q_clean } else { &q_sub }),
                    &TeluguTransliterator::phonetic_key(if d_sub.is_empty() { &d_clean } else { &d_sub }),
                );
                let best = ov.max(pov);
                if best >= 0.6 {
                    title_score = 0.28 * best;
                }
            }
        }

        let q_artist = TrackTextNormalizer::normalize(&query.artist);
        let q_prim = TrackTextNormalizer::normalize(&TrackTextNormalizer::primary_artist(&query.artist));
        let d_artist = TrackTextNormalizer::normalize(&document.artist);
        let d_prim = TrackTextNormalizer::normalize(&TrackTextNormalizer::primary_artist(&document.artist));

        let mut artist_score = 0.0;
        if !q_artist.is_empty() && !d_artist.is_empty() {
            let qt = TrackTextNormalizer::normalized_artist_identity_tokens(&query.artist);
            let dt = TrackTextNormalizer::normalized_artist_identity_tokens(&document.artist);
            let ov = if !qt.is_empty() && !dt.is_empty() {
                qt.intersection(&dt).count() as f64 / qt.len().min(dt.len()) as f64
            } else {
                0.0
            };
            let qp_tok = TrackTextNormalizer::normalized_artist_identity_tokens(&TrackTextNormalizer::primary_artist(&query.artist));
            let dp_tok = TrackTextNormalizer::normalized_artist_identity_tokens(&TrackTextNormalizer::primary_artist(&document.artist));
            let qac = TeluguTransliterator::phonetic_compact_key(&TrackTextNormalizer::primary_artist(&query.artist));
            let dac = TeluguTransliterator::phonetic_compact_key(&TrackTextNormalizer::primary_artist(&document.artist));

            if q_artist == d_artist {
                artist_score = 0.30;
            } else if (!qp_tok.is_empty() && qp_tok == dp_tok) || (!qac.is_empty() && qac == dac && qac.len() >= 4) {
                artist_score = 0.28;
            } else if !q_prim.is_empty() && (q_prim == d_prim || d_artist.contains(&q_prim) || q_artist.contains(&d_prim)) {
                artist_score = 0.25;
            } else if ov >= 0.5 {
                artist_score = 0.24 * ov;
            } else {
                artist_score = -0.48;
            }
        }

        let q_album = TrackTextNormalizer::normalize(&TrackTextNormalizer::clean_album(&query.album));
        let d_album = TrackTextNormalizer::normalize(&TrackTextNormalizer::clean_album(document.album.as_deref().unwrap_or("")));
        let album_score = if !q_album.is_empty() && !d_album.is_empty() {
            if q_album == d_album {
                0.08
            } else if d_album.contains(&q_album) || q_album.contains(&d_album) {
                0.05
            } else {
                0.0
            }
        } else {
            0.0
        };

        let mut duration_score = 0.0;
        if let (Some(qd), Some(dd)) = (query.duration, document.duration) {
            if qd > 0.0 && dd > 0.0 {
                let diff = (qd - dd).abs();
                duration_score = if diff <= 2.0 {
                    0.07
                } else if diff <= 6.0 {
                    0.05
                } else if diff <= 15.0 {
                    0.02
                } else if diff <= 30.0 {
                    -0.04
                } else if diff > 45.0 {
                    -0.16
                } else {
                    0.0
                };
            }
        }

        let penalty = TrackTextNormalizer::version_mismatch_penalty(&query.title, &title, &query.album, genre);
        let timing_bonus = match document.timing {
            LyricTiming::Word => 0.06,
            LyricTiming::Line => 0.03,
            LyricTiming::Plain => 0.0,
        };
        let base = (title_score + artist_score + album_score + duration_score + penalty).clamp(0.0, 1.0);
        let total = (base + if base >= 0.54 { timing_bonus } else { 0.0 }).min(1.0);
        LyricsConfidenceBreakdown {
            isrc_match: false,
            title_score,
            artist_score,
            album_score,
            duration_score,
            timing_bonus,
            total,
        }
    }
}

pub struct TrackMatcher;

impl TrackMatcher {
    pub fn match_track<'a>(track: &PlaybackSnapshot, documents: &'a [LyricDocument]) -> Option<&'a LyricDocument> {
        if let Some(isrc) = normalize_isrc(track.isrc.as_deref()) {
            let matches: Vec<&LyricDocument> = documents
                .iter()
                .filter(|d| normalize_isrc(d.isrc.as_deref()).as_deref() == Some(isrc.as_str()))
                .collect();
            if matches.len() == 1 {
                return Some(matches[0]);
            }
            if matches.len() > 1 {
                return None;
            }
        }
        if let Some(ref id) = track.track_identifier {
            if !id.is_empty() {
                let matches: Vec<&LyricDocument> = documents
                    .iter()
                    .filter(|d| d.track_identifier.as_deref() == Some(id.as_str()))
                    .collect();
                if matches.len() == 1 {
                    return Some(matches[0]);
                }
            }
        }
        let target_id = track.identity();
        let exact: Vec<&LyricDocument> = documents.iter().filter(|d| d.identity() == target_id).collect();
        if exact.len() == 1 {
            return Some(exact[0]);
        }
        if exact.len() > 1 {
            let mut ranked: Vec<(&LyricDocument, f64)> = exact
                .into_iter()
                .map(|d| (d, metadata_confidence(track, d)))
                .collect();
            ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            if ranked[0].1 > 0.0 && (ranked.len() == 1 || ranked[0].1 > ranked[1].1) {
                return Some(ranked[0].0);
            }
            return None;
        }
        let title_key = TrackTextNormalizer::normalize(&track.title);
        let artist_specific = documents
            .iter()
            .any(|d| !d.artist.is_empty() && TrackTextNormalizer::normalize(&d.title) == title_key);
        let title_only: Vec<&LyricDocument> = documents
            .iter()
            .filter(|d| d.artist.is_empty() && TrackTextNormalizer::normalize(&d.title) == title_key)
            .collect();
        if title_only.len() == 1 && !artist_specific {
            Some(title_only[0])
        } else {
            None
        }
    }
}

fn metadata_confidence(track: &PlaybackSnapshot, doc: &LyricDocument) -> f64 {
    let mut score = 0.0;
    if let Some(ref album) = doc.album {
        if !track.album.is_empty() {
            score += if TrackTextNormalizer::normalize(album) == TrackTextNormalizer::normalize(&track.album) {
                0.7
            } else {
                -0.25
            };
        }
    }
    if let Some(dur) = doc.duration {
        let diff = (dur - track.duration).abs();
        score += if diff <= 2.0 {
            0.3
        } else if diff <= 6.0 {
            0.15
        } else if diff > 30.0 {
            -0.2
        } else {
            0.0
        };
    }
    score
}

fn token_overlap(left: &str, right: &str) -> f64 {
    let l: HashSet<&str> = left.split_whitespace().collect();
    let r: HashSet<&str> = right.split_whitespace().collect();
    if l.is_empty() || r.is_empty() {
        return 0.0;
    }
    l.intersection(&r).count() as f64 / l.len().min(r.len()) as f64
}
