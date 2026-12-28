use std::collections::{HashMap, HashSet};

use crate::lyrics::matching::TrackTextNormalizer;
use crate::lyrics::models::LyricsSearchQuery;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LyricScript {
    Telugu,
    Latin,
    Devanagari,
    Tamil,
    Kannada,
    Malayalam,
    Cjk,
    Hangul,
    Mixed,
    Unknown,
}

impl LyricScript {
    pub fn label(self) -> &'static str {
        match self {
            Self::Telugu => "Telugu",
            Self::Latin => "Latin",
            Self::Devanagari => "Devanagari",
            Self::Tamil => "Tamil",
            Self::Kannada => "Kannada",
            Self::Malayalam => "Malayalam",
            Self::Cjk => "CJK",
            Self::Hangul => "Hangul",
            Self::Mixed => "Mixed",
            Self::Unknown => "Unknown",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DetectedLanguage {
    Telugu,
    TeluguRomanized,
    English,
    Hindi,
    Tamil,
    Kannada,
    Malayalam,
    Japanese,
    Korean,
    Other(String),
    Unknown,
}

impl DetectedLanguage {
    pub fn display_label(&self) -> &str {
        match self {
            Self::Telugu => "Telugu",
            Self::TeluguRomanized => "Telugu (Romanized)",
            Self::English => "English",
            Self::Hindi => "Hindi",
            Self::Tamil => "Tamil",
            Self::Kannada => "Kannada",
            Self::Malayalam => "Malayalam",
            Self::Japanese => "Japanese",
            Self::Korean => "Korean",
            Self::Other(n) => n.as_str(),
            Self::Unknown => "Unknown",
        }
    }

    pub fn is_telugu(&self) -> bool {
        matches!(self, Self::Telugu | Self::TeluguRomanized)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LanguageDetectionResult {
    pub language: DetectedLanguage,
    pub script: LyricScript,
    pub telugu_ratio: f64,
    pub reason: String,
}

pub struct LyricsLanguageDetector;

impl LyricsLanguageDetector {
    const ROMANIZED_TELUGU_MARKERS: &'static [&'static str] = &[
        "vachi", "vacchi", "naatu", "natu", "bomma", "kaavaale", "kavale",
        "madathapetti", "seethakaalam", "samajavaragamana", "prema", "neetho",
        "ninnu", "naalo", "neelo", "nuvvu", "nenu", "undhi", "vundhi",
        "vundhe", "antava", "choodu", "soodu", "vellipomaakey", "gundello",
        "kalalu", "puvvu", "cheliya", "chaliya", "naari", "paata", "manasu",
        "kanulu", "aakasam", "varsham", "chandamama", "bujji", "pillaa",
        "pilla", "oka", "inkem", "entha", "manchi", "chiru", "neeve",
        "ayyo", "amma", "naanna", "anna", "thammudu", "akkuva", "chuttamalle",
        "devara", "srivalli", "butta", "oo", "ante", "nalo", "vegam",
        "vegamtho", "vayasu", "kanipeta", "kalam", "bamma", "thathama",
    ];

    const KNOWN_TELUGU_ARTISTS: &'static [&'static str] = &[
        "keeravani", "thaman", "devi sri prasad", "sid sriram", "armaan malik",
        "manisharma", "mani sharma", "mickey j meyer", "ilayaraja", "ilaiyaraaja",
        "balasubrahmanyam", "spb", "chithra", "sunitha", "shreya ghoshal",
        "anurag kulkarni", "ram miriyala", "rahul sipligunj", "kaala bhairava",
        "yazin nizar", "karthik", "haricharan", "geetha madhuri", "mangli",
        "indravathi chauhan", "bheems ceciroleo", "hesam", "kalyan malik",
        "sricharan pakala", "vivek sagar", "ramajogayya sastry", "sirivennela",
        "chandrabose", "anantha sriram", "veturi", "bhaskarabhatla",
        "mathangi", "gopi sundar", "rp patnaik", "chakri", "koti",
    ];

    pub fn contains_telugu_script(text: &str) -> bool {
        text.chars().any(|c| ('\u{0C00}'..='\u{0C7F}').contains(&c))
    }

    pub fn contains_complex_indic_script(text: &str) -> bool {
        text.chars().any(|c| {
            let v = c as u32;
            (0x0900..=0x0DFF).contains(&v)
                || (0x0600..=0x06FF).contains(&v)
                || (0x0E00..=0x0E7F).contains(&v)
        })
    }

    pub fn script_ratio(text: &str) -> (LyricScript, f64, f64) {
        let mut counts: HashMap<LyricScript, usize> = HashMap::new();
        let mut total = 0usize;
        for ch in text.chars() {
            let v = ch as u32;
            if v <= 0x20 || ch.is_ascii_punctuation() || (0x30..=0x39).contains(&v) {
                continue;
            }
            let script = if (0x0C00..=0x0C7F).contains(&v) {
                Some(LyricScript::Telugu)
            } else if (0x0900..=0x097F).contains(&v) {
                Some(LyricScript::Devanagari)
            } else if (0x0B80..=0x0BFF).contains(&v) {
                Some(LyricScript::Tamil)
            } else if (0x0C80..=0x0CFF).contains(&v) {
                Some(LyricScript::Kannada)
            } else if (0x0D00..=0x0D7F).contains(&v) {
                Some(LyricScript::Malayalam)
            } else if (0xAC00..=0xD7AF).contains(&v)
                || (0x1100..=0x11FF).contains(&v)
                || (0x3130..=0x318F).contains(&v)
            {
                Some(LyricScript::Hangul)
            } else if (0x3040..=0x30FF).contains(&v) || (0x4E00..=0x9FFF).contains(&v) {
                Some(LyricScript::Cjk)
            } else if (0x0041..=0x024F).contains(&v) {
                Some(LyricScript::Latin)
            } else {
                None
            };
            if let Some(s) = script {
                total += 1;
                *counts.entry(s).or_insert(0) += 1;
            }
        }
        if total == 0 {
            return (LyricScript::Unknown, 0.0, 0.0);
        }
        let te = *counts.get(&LyricScript::Telugu).unwrap_or(&0);
        let indic = te
            + *counts.get(&LyricScript::Devanagari).unwrap_or(&0)
            + *counts.get(&LyricScript::Tamil).unwrap_or(&0)
            + *counts.get(&LyricScript::Kannada).unwrap_or(&0)
            + *counts.get(&LyricScript::Malayalam).unwrap_or(&0);
        let mut sorted: Vec<(LyricScript, usize)> = counts.into_iter().collect();
        sorted.sort_by(|a, b| b.1.cmp(&a.1));
        let primary = if let Some(&(top_s, top_c)) = sorted.first() {
            if sorted.len() > 1
                && (top_c as f64 / total as f64) < 0.78
                && (sorted[1].1 as f64 / total as f64) > 0.16
            {
                LyricScript::Mixed
            } else {
                top_s
            }
        } else {
            LyricScript::Unknown
        };
        (primary, te as f64 / total as f64, indic as f64 / total as f64)
    }

    pub fn detect(
        title: &str,
        artist: &str,
        album: &str,
        genre: Option<&str>,
        lyrics_text: Option<&str>,
    ) -> LanguageDetectionResult {
        if let Some(lt) = lyrics_text.filter(|s| !s.trim().is_empty()) {
            let (primary, te_ratio, _) = Self::script_ratio(lt);
            if te_ratio >= 0.15 {
                return LanguageDetectionResult {
                    language: DetectedLanguage::Telugu,
                    script: primary,
                    telugu_ratio: te_ratio,
                    reason: format!("Telugu script detected in lyrics ({:.0}%)", te_ratio * 100.0),
                };
            }
            if let Some(lang) = script_to_language(primary) {
                return LanguageDetectionResult {
                    language: lang,
                    script: primary,
                    telugu_ratio: 0.0,
                    reason: format!("{} script detected in lyrics", primary.label()),
                };
            }
        }

        let meta_combined = format!("{title} {artist} {album}");
        let (meta_primary, meta_te, _) = Self::script_ratio(&meta_combined);
        if meta_te >= 0.10 {
            return LanguageDetectionResult {
                language: DetectedLanguage::Telugu,
                script: meta_primary,
                telugu_ratio: meta_te,
                reason: "Telugu script detected in track metadata".to_string(),
            };
        }
        if let Some(lang) = script_to_language(meta_primary) {
            return LanguageDetectionResult {
                language: lang,
                script: meta_primary,
                telugu_ratio: 0.0,
                reason: format!("{} script in metadata", meta_primary.label()),
            };
        }

        let lower_genre = genre.unwrap_or("").to_lowercase();
        if ["telugu", "tollywood", "hyderabad", "andhra", "telangana"]
            .iter()
            .any(|kw| lower_genre.contains(kw))
        {
            return LanguageDetectionResult {
                language: DetectedLanguage::TeluguRomanized,
                script: LyricScript::Latin,
                telugu_ratio: 0.0,
                reason: format!("Genre metadata is {} with Romanized title", genre.unwrap_or("Telugu")),
            };
        }

        let combined_low = format!("{title} {artist} {album}").to_lowercase();
        let token_src = format!("{title} {}", lyrics_text.unwrap_or("")).to_lowercase();
        let tokens: HashSet<&str> = token_src
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        let marker_hits: Vec<&str> = Self::ROMANIZED_TELUGU_MARKERS
            .iter()
            .copied()
            .filter(|m| tokens.contains(m))
            .collect();
        let artist_hit = Self::KNOWN_TELUGU_ARTISTS
            .iter()
            .copied()
            .find(|a| combined_low.contains(a));

        if marker_hits.len() >= 2 || (artist_hit.is_some() && !marker_hits.is_empty()) {
            let reason = match artist_hit {
                Some(a) => format!("Romanized Telugu markers ({}) + artist ({a})", marker_hits[..marker_hits.len().min(3)].join(", ")),
                None => format!("Romanized Telugu markers ({})", marker_hits[..marker_hits.len().min(3)].join(", ")),
            };
            return LanguageDetectionResult {
                language: DetectedLanguage::TeluguRomanized,
                script: LyricScript::Latin,
                telugu_ratio: 0.0,
                reason,
            };
        }

        if let Some(a) = artist_hit {
            if lower_genre.contains("soundtrack")
                || lower_genre.contains("indian")
                || lower_genre.contains("film")
                || album.to_lowercase().contains("original motion picture soundtrack")
            {
                return LanguageDetectionResult {
                    language: DetectedLanguage::TeluguRomanized,
                    script: LyricScript::Latin,
                    telugu_ratio: 0.0,
                    reason: format!("Soundtrack metadata + Telugu artist ({a})"),
                };
            }
        }

        if meta_primary == LyricScript::Latin {
            return LanguageDetectionResult {
                language: DetectedLanguage::English,
                script: LyricScript::Latin,
                telugu_ratio: 0.0,
                reason: "Latin script default (no non-English markers)".to_string(),
            };
        }

        LanguageDetectionResult {
            language: DetectedLanguage::Unknown,
            script: meta_primary,
            telugu_ratio: 0.0,
            reason: "Insufficient metadata/text for language detection".to_string(),
        }
    }
}

fn script_to_language(script: LyricScript) -> Option<DetectedLanguage> {
    match script {
        LyricScript::Devanagari => Some(DetectedLanguage::Hindi),
        LyricScript::Tamil => Some(DetectedLanguage::Tamil),
        LyricScript::Kannada => Some(DetectedLanguage::Kannada),
        LyricScript::Malayalam => Some(DetectedLanguage::Malayalam),
        LyricScript::Hangul => Some(DetectedLanguage::Korean),
        LyricScript::Cjk => Some(DetectedLanguage::Japanese),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchQueryVariant {
    pub kind: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub q: Option<String>,
}

impl SearchQueryVariant {
    pub fn dedupe_key(&self) -> String {
        if let Some(q) = &self.q {
            if !q.is_empty() {
                return format!("q={}", q.trim().to_lowercase());
            }
        }
        format!(
            "t={}|a={}|al={}",
            self.title.trim().to_lowercase(),
            self.artist.trim().to_lowercase(),
            self.album.trim().to_lowercase()
        )
    }

    pub fn display_string(&self) -> String {
        if let Some(q) = &self.q {
            if !q.is_empty() {
                return format!("q=\"{q}\"");
            }
        }
        let mut parts = Vec::new();
        if !self.title.is_empty() {
            parts.push(format!("title=\"{}\"", self.title));
        }
        if !self.artist.is_empty() {
            parts.push(format!("artist=\"{}\"", self.artist));
        }
        if !self.album.is_empty() {
            parts.push(format!("album=\"{}\"", self.album));
        }
        parts.join(" ")
    }
}

pub struct TeluguTransliterator;

impl TeluguTransliterator {
    pub fn transliterate_to_latin(input: &str) -> String {
        let chars: Vec<char> = input.chars().collect();
        let mut out = String::with_capacity(chars.len() * 2);
        let mut i = 0usize;
        while i < chars.len() {
            let v = chars[i] as u32;
            if let Some(c) = consonant(v) {
                out.push_str(c);
                if i + 1 < chars.len() {
                    let next = chars[i + 1] as u32;
                    if next == 0x0C4D {
                        i += 2;
                        continue;
                    }
                    if let Some(m) = matra(next) {
                        out.push_str(m);
                        i += 2;
                        continue;
                    }
                }
                out.push('a');
                i += 1;
            } else if let Some(vw) = independent_vowel(v) {
                out.push_str(vw);
                i += 1;
            } else if let Some(m) = matra(v) {
                out.push_str(m);
                i += 1;
            } else if let Some(s) = sign(v) {
                if v == 0x0C02 && i + 1 < chars.len() && (0x0C15..=0x0C28).contains(&(chars[i + 1] as u32)) {
                    out.push('n');
                } else {
                    out.push_str(s);
                }
                i += 1;
            } else if (0x0C66..=0x0C6F).contains(&v) {
                out.push((b'0' + (v - 0x0C66) as u8) as char);
                i += 1;
            } else if v == 0x0C4D {
                i += 1;
            } else {
                out.push(chars[i]);
                i += 1;
            }
        }
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn romanized_spelling_variants(input: &str) -> Vec<String> {
        let cleaned = input.trim();
        if cleaned.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        seen.insert(cleaned.to_lowercase());
        let mut push = |val: String| {
            let v = val.split_whitespace().collect::<Vec<_>>().join(" ");
            if !v.is_empty() && seen.insert(v.to_lowercase()) {
                out.push(v);
            }
        };
        let words: Vec<&str> = cleaned.split_whitespace().collect();
        if words.len() == 2 || words.len() == 3 {
            let joined = words.concat();
            if joined.len() <= 28 {
                push(joined);
            }
        }
        let collapsed = cleaned
            .replace("aa", "a")
            .replace("AA", "a")
            .replace("ee", "i")
            .replace("oo", "u")
            .replace("ii", "i")
            .replace("uu", "u");
        push(collapsed.clone());
        let short = cleaned
            .replace("aa", "a")
            .replace("ee", "e")
            .replace("oo", "o")
            .replace("th", "t")
            .replace("dh", "d")
            .replace("tt", "t");
        push(short);
        if words.len() == 2 {
            push(collapsed.replace(' ', ""));
        }
        out.truncate(4);
        out
    }

    pub fn phonetic_key(value: &str) -> String {
        let base = if LyricsLanguageDetector::contains_telugu_script(value) {
            Self::transliterate_to_latin(value)
        } else {
            value.to_string()
        };
        let mut s = TrackTextNormalizer::normalize(&base);
        for (from, to) in [
            ("chh", "c"), ("cch", "c"), ("ch", "c"),
            ("kh", "k"), ("gh", "g"), ("jh", "j"),
            ("th", "t"), ("dh", "d"), ("ph", "p"), ("bh", "b"),
            ("sh", "s"), ("aa", "a"), ("ee", "i"), ("ii", "i"),
            ("oo", "u"), ("uu", "u"), ("ie", "i"), ("ei", "e"),
            ("ai", "e"), ("au", "o"), ("ou", "o"), ("w", "v"),
            ("z", "j"), ("q", "k"),
        ] {
            s = s.replace(from, to);
        }
        let mut deduped = String::with_capacity(s.len());
        let mut prev: Option<char> = None;
        for ch in s.chars() {
            if prev == Some(ch) {
                continue;
            }
            deduped.push(ch);
            prev = Some(ch);
        }
        deduped.trim().to_string()
    }

    pub fn compact_key(value: &str) -> String {
        let base = if LyricsLanguageDetector::contains_telugu_script(value) {
            Self::transliterate_to_latin(value)
        } else {
            value.to_string()
        };
        TrackTextNormalizer::normalize(&base).replace(' ', "")
    }

    pub fn phonetic_compact_key(value: &str) -> String {
        Self::phonetic_key(value).replace(' ', "")
    }

    pub fn build_query_variants(query: &LyricsSearchQuery, genre: Option<&str>) -> Vec<SearchQueryVariant> {
        let mut variants = Vec::new();
        let mut seen = HashSet::new();
        let mut push = |v: SearchQueryVariant| {
            let has_val = !v.title.trim().is_empty() || v.q.as_deref().map(|q| !q.trim().is_empty()).unwrap_or(false);
            if has_val && seen.insert(v.dedupe_key()) {
                variants.push(v);
            }
        };

        let raw_title = query.title.trim();
        let raw_artist = query.artist.trim();
        let raw_album = query.album.trim();
        let clean_title = TrackTextNormalizer::clean_title(raw_title);
        let base_title = TrackTextNormalizer::strip_subtitle(raw_title);
        let primary_artist = TrackTextNormalizer::primary_artist(raw_artist);
        let movie_album = TrackTextNormalizer::clean_album(raw_album);
        let artist_vars = TrackTextNormalizer::artist_variants(raw_artist);

        let title_te = LyricsLanguageDetector::contains_telugu_script(raw_title);
        let artist_te = LyricsLanguageDetector::contains_telugu_script(raw_artist);
        let detection = LyricsLanguageDetector::detect(raw_title, raw_artist, raw_album, genre, None);

        if !raw_title.is_empty() && !raw_artist.is_empty() {
            push(SearchQueryVariant {
                kind: if title_te { "Original Telugu title" } else { "Exact original" }.to_string(),
                title: raw_title.to_string(),
                artist: raw_artist.to_string(),
                album: raw_album.to_string(),
                q: None,
            });
        }
        if !clean_title.is_empty() && !primary_artist.is_empty() {
            push(SearchQueryVariant {
                kind: "Cleaned title + primary artist".to_string(),
                title: clean_title.clone(),
                artist: primary_artist.clone(),
                album: String::new(),
                q: None,
            });
        }
        if !base_title.is_empty() && !primary_artist.is_empty() {
            push(SearchQueryVariant {
                kind: "Base title + primary artist".to_string(),
                title: base_title.clone(),
                artist: primary_artist.clone(),
                album: String::new(),
                q: None,
            });
        }

        let tr_src = if base_title.is_empty() { clean_title.as_str() } else { base_title.as_str() };
        let tr_title = if title_te { Self::transliterate_to_latin(tr_src) } else { String::new() };
        let tr_artist = if artist_te {
            Self::transliterate_to_latin(if primary_artist.is_empty() { raw_artist } else { &primary_artist })
        } else if primary_artist.is_empty() {
            raw_artist.to_string()
        } else {
            primary_artist.clone()
        };

        if !tr_title.is_empty() {
            if !tr_artist.is_empty() {
                push(SearchQueryVariant {
                    kind: "Transliterated title + artist".to_string(),
                    title: tr_title.clone(),
                    artist: tr_artist.clone(),
                    album: String::new(),
                    q: None,
                });
                push(SearchQueryVariant {
                    kind: "Transliterated query".to_string(),
                    title: String::new(),
                    artist: String::new(),
                    album: String::new(),
                    q: Some(format!("{tr_title} {tr_artist}")),
                });
            }
            push(SearchQueryVariant {
                kind: "Transliterated title".to_string(),
                title: String::new(),
                artist: String::new(),
                album: String::new(),
                q: Some(tr_title.clone()),
            });
            for alt in Self::romanized_spelling_variants(&tr_title).into_iter().take(2) {
                push(SearchQueryVariant {
                    kind: "Transliterated spelling".to_string(),
                    title: String::new(),
                    artist: String::new(),
                    album: String::new(),
                    q: Some(alt),
                });
            }
        }

        let search_title = tr_src;
        let q_main = [search_title, if primary_artist.is_empty() { raw_artist } else { &primary_artist }]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        if !q_main.is_empty() {
            push(SearchQueryVariant {
                kind: "Artist + title query".to_string(),
                title: String::new(),
                artist: String::new(),
                album: String::new(),
                q: Some(q_main),
            });
        }
        if !movie_album.is_empty() && !search_title.is_empty() {
            let al_lead = movie_album.split_whitespace().take(3).collect::<Vec<_>>().join(" ");
            let ti_lead = search_title.split_whitespace().take(3).collect::<Vec<_>>().join(" ");
            push(SearchQueryVariant {
                kind: "Album + title".to_string(),
                title: String::new(),
                artist: String::new(),
                album: String::new(),
                q: Some(format!("{al_lead} {ti_lead}")),
            });
        }
        for av in artist_vars.into_iter().skip(1).take(2) {
            if !search_title.is_empty() {
                push(SearchQueryVariant {
                    kind: "Artist variant".to_string(),
                    title: search_title.to_string(),
                    artist: av,
                    album: String::new(),
                    q: None,
                });
            }
        }
        if !search_title.is_empty() {
            let sp = Self::romanized_spelling_variants(search_title);
            if detection.language.is_telugu() {
                for alt in sp.into_iter().take(3) {
                    push(SearchQueryVariant {
                        kind: "Compound / spelling variant".to_string(),
                        title: String::new(),
                        artist: String::new(),
                        album: String::new(),
                        q: Some(alt),
                    });
                }
            } else if let Some(first) = sp.into_iter().next() {
                if !first.contains(' ') && search_title.contains(' ') {
                    push(SearchQueryVariant {
                        kind: "Compound variant".to_string(),
                        title: String::new(),
                        artist: String::new(),
                        album: String::new(),
                        q: Some(first),
                    });
                }
            }
            push(SearchQueryVariant {
                kind: "Title only".to_string(),
                title: String::new(),
                artist: String::new(),
                album: String::new(),
                q: Some(search_title.to_string()),
            });
        }
        variants.truncate(10);
        variants
    }
}

pub fn preferred_windows_fonts() -> &'static [&'static str] {
    &[
        "Segoe UI Variable Display",
        "Segoe UI",
        "Nirmala UI",
        "Gautami",
        "Noto Sans Telugu",
        "Georgia",
        "Cascadia Mono",
        "Consolas",
    ]
}

pub fn needs_cluster_safe_animation(text: &str) -> bool {
    LyricsLanguageDetector::contains_complex_indic_script(text)
}

pub fn display_cased(text: &str, upper: bool) -> String {
    if needs_cluster_safe_animation(text) {
        text.to_string()
    } else if upper {
        text.to_uppercase()
    } else {
        text.to_lowercase()
    }
}

pub fn line_spacing(base_font_size: f64, text: &str) -> f64 {
    if needs_cluster_safe_animation(text) {
        (base_font_size * 0.30).max(8.0)
    } else {
        (base_font_size * 0.08).max(2.0)
    }
}

fn independent_vowel(v: u32) -> Option<&'static str> {
    match v {
        0x0C05 => Some("a"), 0x0C06 => Some("aa"), 0x0C07 => Some("i"), 0x0C08 => Some("ee"),
        0x0C09 => Some("u"), 0x0C0A => Some("oo"), 0x0C0B => Some("ru"), 0x0C0C => Some("lu"),
        0x0C0E => Some("e"), 0x0C0F => Some("ee"), 0x0C10 => Some("ai"),
        0x0C12 => Some("o"), 0x0C13 => Some("oo"), 0x0C14 => Some("au"),
        0x0C60 => Some("ru"), 0x0C61 => Some("lu"),
        _ => None,
    }
}

fn consonant(v: u32) -> Option<&'static str> {
    match v {
        0x0C15 => Some("k"), 0x0C16 => Some("kh"), 0x0C17 => Some("g"), 0x0C18 => Some("gh"), 0x0C19 => Some("ng"),
        0x0C1A => Some("ch"), 0x0C1B => Some("chh"), 0x0C1C => Some("j"), 0x0C1D => Some("jh"), 0x0C1E => Some("ny"),
        0x0C1F => Some("t"), 0x0C20 => Some("th"), 0x0C21 => Some("d"), 0x0C22 => Some("dh"), 0x0C23 => Some("n"),
        0x0C24 => Some("th"), 0x0C25 => Some("th"), 0x0C26 => Some("d"), 0x0C27 => Some("dh"), 0x0C28 => Some("n"),
        0x0C2A => Some("p"), 0x0C2B => Some("ph"), 0x0C2C => Some("b"), 0x0C2D => Some("bh"), 0x0C2E => Some("m"),
        0x0C2F => Some("y"), 0x0C30 => Some("r"), 0x0C31 => Some("r"), 0x0C32 => Some("l"), 0x0C33 => Some("l"),
        0x0C34 => Some("l"), 0x0C35 => Some("v"), 0x0C36 => Some("sh"), 0x0C37 => Some("sh"), 0x0C38 => Some("s"),
        0x0C39 => Some("h"),
        _ => None,
    }
}

fn matra(v: u32) -> Option<&'static str> {
    match v {
        0x0C3E => Some("aa"), 0x0C3F => Some("i"), 0x0C40 => Some("ee"),
        0x0C41 => Some("u"), 0x0C42 => Some("oo"), 0x0C43 => Some("ru"), 0x0C44 => Some("roo"),
        0x0C46 => Some("e"), 0x0C47 => Some("ee"), 0x0C48 => Some("ai"),
        0x0C4A => Some("o"), 0x0C4B => Some("oo"), 0x0C4C => Some("au"),
        0x0C62 => Some("lu"), 0x0C63 => Some("loo"),
        _ => None,
    }
}

fn sign(v: u32) -> Option<&'static str> {
    match v {
        0x0C01 => Some("n"),
        0x0C02 => Some("m"),
        0x0C03 => Some("h"),
        _ => None,
    }
}
