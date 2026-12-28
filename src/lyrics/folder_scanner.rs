use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::lyrics::formats::{parse_srt, parse_ttml, parse_vtt};
use crate::lyrics::lrc_parser::LrcParser;
use crate::lyrics::models::{LyricDocument, LyricTiming};
use crate::media::metadata::PlaybackSnapshot;

const SUPPORTED_EXTS: &[&str] = &["lrc", "ttml", "srt", "vtt", "txt"];
const MAX_FILES_INSPECTED: usize = 6_000;
const MAX_SINGLE_FILE_BYTES: u64 = 1_000_000;
const MAX_TOTAL_BYTES: u64 = 50_000_000;

pub fn find_sidecar_path(audio_path: &Path) -> Option<PathBuf> {
    let dir = audio_path.parent()?;
    let stem = audio_path.file_stem()?.to_str()?;
    if stem.is_empty() {
        return None;
    }
    for ext in SUPPORTED_EXTS {
        let candidate = dir.join(format!("{stem}.{ext}"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub fn load_sidecar_document(audio_path: &Path, track: &PlaybackSnapshot) -> Option<LyricDocument> {
    let path = find_sidecar_path(audio_path)?;
    let raw = fs::read_to_string(&path).ok()?;
    if raw.trim().is_empty() {
        return None;
    }
    let ext = path.extension()?.to_str()?.to_lowercase();
    let file_name = path.file_name()?.to_string_lossy().to_string();
    let source = format!("Sidecar · {file_name}");
    let doc = parse_by_extension(&ext, &raw, &track.title, &track.artist, &source);
    if doc.lines.is_empty() {
        None
    } else {
        Some(doc.with_metadata(
            if track.album.is_empty() { None } else { Some(track.album.clone()) },
            if track.duration > 0.0 { Some(track.duration) } else { None },
            track.track_identifier.clone(),
            track.isrc.clone(),
        ))
    }
}

pub fn parse_by_extension(
    ext: &str,
    raw: &str,
    title: &str,
    artist: &str,
    source_name: &str,
) -> LyricDocument {
    match ext {
        "lrc" => {
            let parsed = LrcParser::parse(raw, title, artist, source_name);
            if parsed.lines.is_empty() {
                LrcParser::parse_plain(raw, title, artist, source_name)
            } else {
                parsed
            }
        }
        "ttml" => {
            let parsed = parse_ttml(raw, title, artist, source_name, None);
            if parsed.lines.is_empty() {
                LrcParser::parse_plain(raw, title, artist, source_name)
            } else {
                parsed
            }
        }
        "srt" => parse_srt(raw, title, artist, source_name),
        "vtt" => parse_vtt(raw, title, artist, source_name),
        _ => {
            let trimmed = raw.trim();
            if trimmed.contains('[') && trimmed.contains(':') && trimmed.contains(']') {
                let parsed = LrcParser::parse(raw, title, artist, source_name);
                if !parsed.lines.is_empty() {
                    return parsed;
                }
            }
            LrcParser::parse_plain(raw, title, artist, source_name)
        }
    }
}

pub fn read_lyrics_folder(folder: &Path) -> Vec<LyricDocument> {
    if !folder.is_dir() {
        return Vec::new();
    }
    let mut stack = vec![folder.to_path_buf()];
    let mut found: HashMap<String, LyricDocument> = HashMap::new();
    let mut inspected = 0usize;
    let mut total_bytes = 0u64;

    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            inspected += 1;
            if inspected > MAX_FILES_INSPECTED {
                break;
            }
            let path = entry.path();
            let file_name = entry.file_name();
            if file_name.to_string_lossy().starts_with('.') {
                continue;
            }
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                stack.push(path);
                continue;
            }
            if !meta.is_file() {
                continue;
            }
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_lowercase)
                .unwrap_or_default();
            if !SUPPORTED_EXTS.contains(&ext.as_str()) {
                continue;
            }
            let len = meta.len();
            if len == 0 || len > MAX_SINGLE_FILE_BYTES {
                continue;
            }
            total_bytes += len;
            if total_bytes > MAX_TOTAL_BYTES {
                break;
            }
            let Ok(raw) = fs::read_to_string(&path) else {
                continue;
            };
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Untitled");
            let (artist, title) = title_and_artist_from_basename(stem);
            let source_name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let doc = parse_by_extension(&ext, &raw, &title, &artist, &source_name);
            if doc.lines.is_empty() {
                continue;
            }
            let key = doc.identity();
            if let Some(existing) = found.get(&key) {
                if existing.timing != LyricTiming::Plain && doc.timing == LyricTiming::Plain {
                    continue;
                }
            }
            found.insert(key, doc);
        }
        if inspected > MAX_FILES_INSPECTED || total_bytes > MAX_TOTAL_BYTES {
            break;
        }
    }

    let mut out: Vec<LyricDocument> = found.into_values().collect();
    out.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    out
}

pub fn title_and_artist_from_basename(basename: &str) -> (String, String) {
    if let Some((artist, title)) = basename.split_once(" - ") {
        (artist.trim().to_string(), title.trim().to_string())
    } else {
        (String::new(), basename.to_string())
    }
}
