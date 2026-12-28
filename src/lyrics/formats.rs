use crate::lyrics::models::{LyricDocument, LyricLine, LyricTiming, LyricWord};

pub fn parse_srt(source: &str, title: &str, artist: &str, source_name: &str) -> LyricDocument {
    parse_subtitle_cues(source, title, artist, source_name)
}

pub fn parse_vtt(source: &str, title: &str, artist: &str, source_name: &str) -> LyricDocument {
    let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
    let stripped = if let Some(first_nl) = normalized.find('\n') {
        if normalized[..first_nl].starts_with("WEBVTT") {
            &normalized[first_nl + 1..]
        } else {
            normalized.as_str()
        }
    } else {
        normalized.as_str()
    };
    parse_subtitle_cues(stripped, title, artist, source_name)
}

fn parse_subtitle_cues(source: &str, title: &str, artist: &str, source_name: &str) -> LyricDocument {
    let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines = Vec::new();
    for block in normalized.split("\n\n") {
        let rows: Vec<&str> = block.lines().map(str::trim).filter(|r| !r.is_empty()).collect();
        let Some((timing_idx, start_time)) = rows
            .iter()
            .enumerate()
            .find_map(|(i, row)| parse_cue_timing_line(row).map(|t| (i, t)))
        else {
            continue;
        };
        let cleaned = rows[timing_idx + 1..]
            .iter()
            .map(|r| strip_markup_tags(r).trim().to_string())
            .filter(|r| !r.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        if !cleaned.is_empty() {
            lines.push(LyricLine::new(start_time, cleaned, Vec::new()));
        }
    }
    lines.sort_by(|a, b| a.start.partial_cmp(&b.start).unwrap_or(std::cmp::Ordering::Equal));
    LyricDocument::new(title, artist, source_name, lines, LyricTiming::Line)
}

fn parse_cue_timing_line(row: &str) -> Option<f64> {
    let (left, _) = row.split_once("-->")?;
    parse_cue_time(left.trim())
}

pub fn parse_cue_time(raw: &str) -> Option<f64> {
    let token = raw.split_whitespace().next()?.replace(',', ".");
    let parts: Vec<&str> = token.split(':').collect();
    if parts.len() != 2 && parts.len() != 3 {
        return None;
    }
    let mut total = 0.0;
    for part in parts {
        let v: f64 = part.parse().ok()?;
        total = total * 60.0 + v;
    }
    Some(total)
}

fn strip_markup_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_tag = false;
    for ch in text.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

pub fn parse_ttml(
    ttml: &str,
    title: &str,
    artist: &str,
    source_name: &str,
    isrc: Option<String>,
) -> LyricDocument {
    let xml = unescape_html_if_needed(ttml);
    let mut lines: Vec<LyricLine> = Vec::new();
    let mut saw_words = false;
    let bytes = xml.as_bytes();
    let mut i = 0usize;

    let mut in_p = false;
    let mut line_start = 0.0;
    let mut line_end = 4.0;
    let mut line_words: Vec<LyricWord> = Vec::new();
    let mut line_text = String::new();
    let mut in_span = false;
    let mut span_start: Option<f64> = None;
    let mut span_end: Option<f64> = None;
    let mut span_text = String::new();
    let mut space_before_next_word = true;

    while i < bytes.len() {
        if bytes[i] == b'<' {
            let Some(close_rel) = xml[i..].find('>') else {
                break;
            };
            let tag_content = xml[i + 1..i + close_rel].trim();
            i += close_rel + 1;
            if tag_content.starts_with("!--") || tag_content.starts_with('?') {
                continue;
            }
            if let Some(closing) = tag_content.strip_prefix('/') {
                let name = local_xml_name(closing.trim());
                if name == "span" && in_span {
                    if let Some(ws) = span_start {
                        finish_ttml_word(
                            &mut line_words,
                            &span_text,
                            ws,
                            span_end,
                            &mut space_before_next_word,
                        );
                    }
                    in_span = false;
                    span_start = None;
                    span_end = None;
                    span_text.clear();
                } else if name == "p" && in_p {
                    if !line_words.is_empty() {
                        saw_words = true;
                        let wlen = line_words.len();
                        for wi in 0..wlen {
                            if line_words[wi].end.is_none() {
                                let end = if wi + 1 < wlen {
                                    line_words[wi + 1].start
                                } else {
                                    line_end
                                };
                                line_words[wi].end = Some(end);
                            }
                        }
                        let joined = line_words
                            .iter()
                            .map(|w| w.text.as_str())
                            .collect::<Vec<_>>()
                            .join(" ");
                        lines.push(LyricLine::new(line_start, joined, line_words.drain(..).collect()));
                    } else {
                        let clean = line_text.trim();
                        if !clean.is_empty() {
                            lines.push(LyricLine::new(line_start, clean, Vec::new()));
                        }
                    }
                    in_p = false;
                    line_text.clear();
                }
            } else {
                let self_closing = tag_content.ends_with('/');
                let header = tag_content.trim_end_matches('/').trim();
                let mut parts = header.splitn(2, |c: char| c.is_whitespace());
                let name = local_xml_name(parts.next().unwrap_or(""));
                let attrs = parts.next().unwrap_or("");
                if name == "p" && !self_closing {
                    in_p = true;
                    line_start = parse_ttml_time(xml_attr(attrs, "begin")).unwrap_or(0.0);
                    line_end = parse_ttml_time(xml_attr(attrs, "end")).unwrap_or(line_start + 4.0);
                    line_words.clear();
                    line_text.clear();
                    space_before_next_word = true;
                } else if name == "span" && in_p && !self_closing {
                    if let Some(begin) = parse_ttml_time(xml_attr(attrs, "begin")) {
                        in_span = true;
                        span_start = Some(begin);
                        span_end = parse_ttml_time(xml_attr(attrs, "end"));
                        span_text.clear();
                    }
                }
            }
        } else {
            let next_lt = xml[i..].find('<').map(|r| i + r).unwrap_or(xml.len());
            let chunk = decode_xml_entities(&xml[i..next_lt]);
            i = next_lt;
            if in_p {
                if in_span {
                    span_text.push_str(&chunk);
                } else {
                    line_text.push_str(&chunk);
                    if chunk.chars().any(char::is_whitespace) {
                        space_before_next_word = true;
                    }
                }
            }
        }
    }

    let timing = if saw_words {
        LyricTiming::Word
    } else {
        LyricTiming::Line
    };
    LyricDocument::new(title, artist, source_name, lines, timing)
        .with_metadata(None, None, None, isrc)
}

fn finish_ttml_word(
    words: &mut Vec<LyricWord>,
    raw: &str,
    start: f64,
    end: Option<f64>,
    space_before: &mut bool,
) {
    let starts_ws = raw.chars().next().map(char::is_whitespace).unwrap_or(false);
    let ends_ws = raw.chars().last().map(char::is_whitespace).unwrap_or(false);
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        *space_before = true;
        return;
    }
    if !*space_before && !starts_ws {
        if let Some(prev) = words.last_mut() {
            prev.text.push_str(trimmed);
            if let Some(e) = end {
                prev.end = Some(e);
            }
            *space_before = ends_ws;
            return;
        }
    }
    words.push(LyricWord::new(trimmed, start, end));
    *space_before = ends_ws;
}

fn local_xml_name(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

fn xml_attr<'a>(attrs: &'a str, key: &str) -> Option<&'a str> {
    let needle_dq = format!("{key}=\"");
    if let Some(pos) = attrs.find(&needle_dq) {
        let rest = &attrs[pos + needle_dq.len()..];
        return rest.find('"').map(|e| &rest[..e]);
    }
    let needle_sq = format!("{key}='");
    if let Some(pos) = attrs.find(&needle_sq) {
        let rest = &attrs[pos + needle_sq.len()..];
        return rest.find('\'').map(|e| &rest[..e]);
    }
    None
}

fn parse_ttml_time(raw: Option<&str>) -> Option<f64> {
    let mut text = raw?.trim();
    if text.is_empty() {
        return None;
    }
    if let Some(s) = text.strip_suffix('s') {
        text = s;
    }
    let mut total = 0.0;
    for part in text.split(':') {
        let v: f64 = part.parse().ok()?;
        total = total * 60.0 + v;
    }
    Some(total)
}

fn unescape_html_if_needed(text: &str) -> String {
    if text.trim_start().starts_with('<') {
        return text.to_string();
    }
    decode_xml_entities(text)
}

fn decode_xml_entities(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&amp;", "&")
}

pub fn parse_lyricsfile_yaml(
    yaml: &str,
    title: &str,
    artist: &str,
    source_name: &str,
    album: Option<String>,
    duration: Option<f64>,
) -> Option<LyricDocument> {
    let mut parsed_lines: Vec<LyricLine> = Vec::new();
    let mut in_lines = false;
    let mut in_words = false;
    let mut cur_text = String::new();
    let mut cur_start: Option<f64> = None;
    let mut cur_end: Option<f64> = None;
    let mut cur_words: Vec<(String, f64, Option<f64>)> = Vec::new();
    let mut active_w_text: Option<String> = None;
    let mut active_w_start: Option<f64> = None;
    let mut active_w_end: Option<f64> = None;

    let flush_word = |awt: &mut Option<String>,
                      aws: &mut Option<f64>,
                      awe: &mut Option<f64>,
                      cw: &mut Vec<(String, f64, Option<f64>)>| {
        if let (Some(t), Some(s)) = (awt.take(), aws.take()) {
            cw.push((t, s, awe.take()));
        } else {
            *awt = None;
            *aws = None;
            *awe = None;
        }
    };

    let flush_line = |parsed: &mut Vec<LyricLine>,
                      ct: &mut String,
                      cs: &mut Option<f64>,
                      ce: &mut Option<f64>,
                      cw: &mut Vec<(String, f64, Option<f64>)>,
                      iw: &mut bool| {
        if let Some(start) = cs.take() {
            let line_end = ce.take().unwrap_or(start + 4.0);
            let merged = merge_syllable_words(cw, line_end);
            let fb = ct.trim().to_string();
            let resolved = if fb.is_empty() {
                merged.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ")
            } else {
                fb
            };
            if !resolved.is_empty() {
                parsed.push(LyricLine::new(start, resolved, merged));
            }
        }
        ct.clear();
        *ce = None;
        cw.clear();
        *iw = false;
    };

    for row in yaml.lines() {
        let trimmed = row.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !in_lines {
            if trimmed == "lines:" {
                in_lines = true;
            }
            continue;
        }
        if let Some(rem) = row.strip_prefix("- ") {
            flush_word(&mut active_w_text, &mut active_w_start, &mut active_w_end, &mut cur_words);
            flush_line(&mut parsed_lines, &mut cur_text, &mut cur_start, &mut cur_end, &mut cur_words, &mut in_words);
            let rem = rem.trim();
            if let Some(v) = yaml_scalar("text", rem) {
                cur_text = v;
            } else if let Some(v) = yaml_f64("start_ms", rem) {
                cur_start = Some(v / 1000.0);
            }
            continue;
        }
        if let Some(rem) = row.strip_prefix("  - ") {
            flush_word(&mut active_w_text, &mut active_w_start, &mut active_w_end, &mut cur_words);
            in_words = true;
            let rem = rem.trim();
            if let Some(v) = yaml_scalar("text", rem) {
                active_w_text = Some(v);
            } else if let Some(v) = yaml_f64("start_ms", rem) {
                active_w_start = Some(v / 1000.0);
            } else if let Some(v) = yaml_f64("end_ms", rem) {
                active_w_end = Some(v / 1000.0);
            }
            continue;
        }
        if in_words && row.starts_with("    ") {
            if let Some(v) = yaml_scalar("text", trimmed) {
                active_w_text = Some(v);
            } else if let Some(v) = yaml_f64("start_ms", trimmed) {
                active_w_start = Some(v / 1000.0);
            } else if let Some(v) = yaml_f64("end_ms", trimmed) {
                active_w_end = Some(v / 1000.0);
            }
            continue;
        }
        if row.starts_with("  ") {
            if trimmed == "words:" {
                in_words = true;
            } else {
                flush_word(&mut active_w_text, &mut active_w_start, &mut active_w_end, &mut cur_words);
                in_words = false;
                if let Some(v) = yaml_scalar("text", trimmed) {
                    cur_text = v;
                } else if let Some(v) = yaml_f64("start_ms", trimmed) {
                    cur_start = Some(v / 1000.0);
                } else if let Some(v) = yaml_f64("end_ms", trimmed) {
                    cur_end = Some(v / 1000.0);
                }
            }
        }
    }
    flush_word(&mut active_w_text, &mut active_w_start, &mut active_w_end, &mut cur_words);
    flush_line(&mut parsed_lines, &mut cur_text, &mut cur_start, &mut cur_end, &mut cur_words, &mut in_words);

    parsed_lines.sort_by(|a, b| a.start.partial_cmp(&b.start).unwrap_or(std::cmp::Ordering::Equal));
    if parsed_lines.is_empty() || !parsed_lines.iter().any(|l| !l.words.is_empty()) {
        return None;
    }
    for i in 0..parsed_lines.len() {
        let next_start = if i + 1 < parsed_lines.len() {
            parsed_lines[i + 1].start
        } else {
            parsed_lines[i].start + 6.0
        };
        let wlen = parsed_lines[i].words.len();
        for wi in 0..wlen {
            if parsed_lines[i].words[wi].end.is_none() {
                let end = if wi + 1 < wlen {
                    parsed_lines[i].words[wi + 1].start
                } else {
                    next_start
                };
                parsed_lines[i].words[wi].end = Some(end);
            }
        }
    }
    Some(
        LyricDocument::new(title, artist, source_name, parsed_lines, LyricTiming::Word)
            .with_metadata(album, duration, None, None),
    )
}

fn merge_syllable_words(raw_words: &[(String, f64, Option<f64>)], line_end: f64) -> Vec<LyricWord> {
    let mut merged: Vec<LyricWord> = Vec::new();
    let mut prev_trailing_space = true;
    for (idx, (raw, start, end)) in raw_words.iter().enumerate() {
        let starts_ws = raw.chars().next().map(char::is_whitespace).unwrap_or(false);
        let ends_ws = raw.chars().last().map(char::is_whitespace).unwrap_or(false);
        let clean = raw.trim();
        if clean.is_empty() {
            prev_trailing_space = true;
            continue;
        }
        let inferred_end = end.unwrap_or_else(|| {
            if idx + 1 < raw_words.len() {
                raw_words[idx + 1].1
            } else {
                line_end
            }
        });
        let safe_end = start.max(inferred_end);
        if !prev_trailing_space && !starts_ws {
            if let Some(last) = merged.last_mut() {
                last.text.push_str(clean);
                let prev_e = last.end.unwrap_or(safe_end);
                last.end = Some(prev_e.max(safe_end));
                prev_trailing_space = ends_ws;
                continue;
            }
        }
        merged.push(LyricWord::new(clean, *start, Some(safe_end)));
        prev_trailing_space = ends_ws;
    }
    merged
}

fn yaml_scalar(key: &str, line: &str) -> Option<String> {
    let prefix = format!("{key}:");
    let raw = line.strip_prefix(&prefix)?.trim();
    if raw.is_empty() {
        return Some(String::new());
    }
    if raw.len() >= 2 && raw.starts_with('"') && raw.ends_with('"') {
        return Some(unescape_double_quoted(&raw[1..raw.len() - 1]));
    }
    if raw.len() >= 2 && raw.starts_with('\'') && raw.ends_with('\'') {
        return Some(raw[1..raw.len() - 1].replace("''", "'"));
    }
    Some(raw.to_string())
}

fn yaml_f64(key: &str, line: &str) -> Option<f64> {
    yaml_scalar(key, line)?.parse().ok()
}

fn unescape_double_quoted(val: &str) -> String {
    let mut out = String::with_capacity(val.len());
    let mut chars = val.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some(other) => out.push(other),
                None => break,
            }
        } else {
            out.push(ch);
        }
    }
    out
}
