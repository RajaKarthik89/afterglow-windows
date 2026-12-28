use crate::lyrics::models::{LyricDocument, LyricLine, LyricTiming, LyricWord};

pub struct LrcParser;

impl LrcParser {
    pub fn parse(
        source: &str,
        title: &str,
        artist: &str,
        source_name: &str,
    ) -> LyricDocument {
        let offset_ms = extract_metadata("offset", source)
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0);
        let offset_sec = offset_ms / 1000.0;

        let mut parsed: Vec<LyricLine> = Vec::new();
        for row in source.lines() {
            let (timestamps, remainder) = extract_bracket_timestamps(row);
            if timestamps.is_empty() {
                continue;
            }
            let lyric_body = remainder.trim();
            if lyric_body.is_empty() {
                continue;
            }
            let words_template = extract_angle_words(lyric_body, offset_sec);
            let clean_text = strip_angle_tags(lyric_body).trim().to_string();
            if clean_text.is_empty() {
                continue;
            }
            for ts in timestamps {
                let start = (ts + offset_sec).max(0.0);
                parsed.push(LyricLine::new(start, clean_text.clone(), words_template.clone()));
            }
        }

        parsed.sort_by(|a, b| a.start.partial_cmp(&b.start).unwrap_or(std::cmp::Ordering::Equal));

        for i in 0..parsed.len() {
            let line_end = if i + 1 < parsed.len() {
                parsed[i + 1].start
            } else {
                parsed[i].start + 8.0
            };
            let wlen = parsed[i].words.len();
            for wi in 0..wlen {
                let w_end = if wi + 1 < wlen {
                    parsed[i].words[wi + 1].start
                } else {
                    line_end
                };
                parsed[i].words[wi].end = Some(w_end);
            }
        }

        let resolved_title = extract_metadata("ti", source).unwrap_or_else(|| title.to_string());
        let resolved_artist = extract_metadata("ar", source).unwrap_or_else(|| artist.to_string());
        let resolved_album = extract_metadata("al", source);
        let timing = if parsed.iter().any(|l| !l.words.is_empty()) {
            LyricTiming::Word
        } else {
            LyricTiming::Line
        };

        LyricDocument::new(resolved_title, resolved_artist, source_name, parsed, timing)
            .with_metadata(resolved_album, None, None, None)
    }

    pub fn parse_plain(
        source: &str,
        title: &str,
        artist: &str,
        source_name: &str,
    ) -> LyricDocument {
        let lines: Vec<LyricLine> = source
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| LyricLine::new(0.0, l, Vec::new()))
            .collect();
        LyricDocument::new(title, artist, source_name, lines, LyricTiming::Plain)
    }
}

fn extract_metadata(key: &str, source: &str) -> Option<String> {
    let prefix = format!("[{key}:");
    let prefix_low = prefix.to_lowercase();
    for line in source.lines() {
        let trimmed = line.trim();
        let low = trimmed.to_lowercase();
        if low.starts_with(&prefix_low) {
            if let Some(end) = trimmed.find(']') {
                let val = trimmed[prefix.len()..end].trim();
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

fn parse_mm_ss(tag: &str) -> Option<f64> {
    let (m_str, rest) = tag.split_once(':')?;
    if m_str.is_empty() || m_str.len() > 3 || !m_str.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (s_str, frac_str) = match rest.split_once('.') {
        Some((s, f)) => (s, f),
        None => (rest, ""),
    };
    if s_str.len() != 2 || !s_str.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if !frac_str.is_empty() && (frac_str.len() > 3 || !frac_str.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let minutes: f64 = m_str.parse().ok()?;
    let seconds: f64 = s_str.parse().ok()?;
    let millis = if frac_str.is_empty() {
        0.0
    } else {
        format!("0.{frac_str}").parse::<f64>().ok()?
    };
    Some(minutes * 60.0 + seconds + millis)
}

fn extract_bracket_timestamps(row: &str) -> (Vec<f64>, String) {
    let mut times = Vec::new();
    let mut remainder = String::with_capacity(row.len());
    let mut rest = row;
    while let Some(open) = rest.find('[') {
        remainder.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        if let Some(close) = after.find(']') {
            let inside = &after[..close];
            if let Some(t) = parse_mm_ss(inside) {
                times.push(t);
                rest = &after[close + 1..];
                continue;
            }
            remainder.push('[');
            remainder.push_str(&after[..close + 1]);
            rest = &after[close + 1..];
        } else {
            remainder.push('[');
            rest = after;
        }
    }
    remainder.push_str(rest);
    (times, remainder)
}

fn extract_angle_words(text: &str, offset_sec: f64) -> Vec<LyricWord> {
    let mut markers: Vec<(usize, usize, f64)> = Vec::new();
    let mut search_from = 0usize;
    while let Some(rel_open) = text[search_from..].find('<') {
        let open = search_from + rel_open;
        if let Some(rel_close) = text[open + 1..].find('>') {
            let close = open + 1 + rel_close;
            let inside = &text[open + 1..close];
            if let Some(t) = parse_mm_ss(inside) {
                markers.push((open, close + 1, (t + offset_sec).max(0.0)));
                search_from = close + 1;
                continue;
            }
            search_from = open + 1;
        } else {
            break;
        }
    }
    let mut words = Vec::new();
    for (idx, &(_, content_start, start_t)) in markers.iter().enumerate() {
        let next_start = if idx + 1 < markers.len() {
            markers[idx + 1].0
        } else {
            text.len()
        };
        let slice = text[content_start..next_start].trim();
        if !slice.is_empty() {
            words.push(LyricWord::new(slice, start_t, None));
        }
    }
    words
}

fn strip_angle_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        if let Some(close) = after.find('>') {
            if parse_mm_ss(&after[..close]).is_some() {
                rest = &after[close + 1..];
                continue;
            }
            out.push('<');
            out.push_str(&after[..close + 1]);
            rest = &after[close + 1..];
        } else {
            out.push('<');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}
