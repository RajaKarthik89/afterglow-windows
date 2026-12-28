use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::lyrics::matching::LyricsConfidenceBreakdown;
use crate::lyrics::models::{LyricDocument, ProviderHealthSnapshot, ProviderQueryAttempt};

#[derive(Clone, Debug)]
pub enum ProviderFetchOutcome {
    Hit {
        document: LyricDocument,
        confidence: f64,
        provider_id: String,
        breakdown: LyricsConfidenceBreakdown,
    },
    Instrumental {
        provider_id: String,
    },
    NotFound,
    TransientError(String),
}

#[derive(Clone, Debug)]
pub struct ProviderTraceResult {
    pub outcome: ProviderFetchOutcome,
    pub attempts: Vec<ProviderQueryAttempt>,
}

struct HealthStats {
    display_name: String,
    consecutive_failures: u32,
    total_requests: u32,
    total_failures: u32,
    total_latency_ms: f64,
    cooling_down_until: Option<Instant>,
}

#[derive(Default)]
pub struct ProviderHealthTracker {
    stats: HashMap<String, HealthStats>,
}

impl ProviderHealthTracker {
    const COOLDOWN_THRESHOLD: u32 = 3;
    const COOLDOWN_DURATION: Duration = Duration::from_secs(45);

    pub fn should_skip(&mut self, provider_id: &str, now: Instant) -> bool {
        if let Some(entry) = self.stats.get_mut(provider_id) {
            if let Some(until) = entry.cooling_down_until {
                if until <= now {
                    entry.cooling_down_until = None;
                    entry.consecutive_failures = 0;
                    return false;
                }
                return true;
            }
        }
        false
    }

    pub fn record_success(&mut self, provider_id: &str, display_name: &str, latency_ms: f64) {
        let entry = self.stats.entry(provider_id.to_string()).or_insert_with(|| HealthStats {
            display_name: display_name.to_string(),
            consecutive_failures: 0,
            total_requests: 0,
            total_failures: 0,
            total_latency_ms: 0.0,
            cooling_down_until: None,
        });
        entry.display_name = display_name.to_string();
        entry.total_requests += 1;
        entry.consecutive_failures = 0;
        entry.cooling_down_until = None;
        entry.total_latency_ms += latency_ms;
    }

    pub fn record_failure(
        &mut self,
        provider_id: &str,
        display_name: &str,
        latency_ms: f64,
        is_transient: bool,
        now: Instant,
    ) {
        let entry = self.stats.entry(provider_id.to_string()).or_insert_with(|| HealthStats {
            display_name: display_name.to_string(),
            consecutive_failures: 0,
            total_requests: 0,
            total_failures: 0,
            total_latency_ms: 0.0,
            cooling_down_until: None,
        });
        entry.display_name = display_name.to_string();
        entry.total_requests += 1;
        entry.total_latency_ms += latency_ms;
        if is_transient {
            entry.total_failures += 1;
            entry.consecutive_failures += 1;
            if entry.consecutive_failures >= Self::COOLDOWN_THRESHOLD {
                entry.cooling_down_until = Some(now + Self::COOLDOWN_DURATION);
            }
        }
    }

    pub fn snapshot(&self, providers: &[(&str, &str, bool)], now: Instant) -> Vec<ProviderHealthSnapshot> {
        providers
            .iter()
            .map(|&(id, name, enabled)| {
                let s = self.stats.get(id);
                let cooling = s
                    .and_then(|e| e.cooling_down_until)
                    .map(|u| u > now)
                    .unwrap_or(false);
                let reqs = s.map(|e| e.total_requests).unwrap_or(0);
                let avg = if reqs > 0 {
                    s.map(|e| e.total_latency_ms).unwrap_or(0.0) / reqs as f64
                } else {
                    0.0
                };
                ProviderHealthSnapshot {
                    provider_id: id.to_string(),
                    display_name: name.to_string(),
                    available: enabled && !cooling,
                    is_cooling_down: cooling,
                    consecutive_failures: s.map(|e| e.consecutive_failures).unwrap_or(0),
                    total_requests: reqs,
                    total_failures: s.map(|e| e.total_failures).unwrap_or(0),
                    average_latency_ms: avg,
                }
            })
            .collect()
    }

    pub fn reset(&mut self) {
        self.stats.clear();
    }
}

#[derive(Clone, Debug)]
pub struct ProviderAuditEntry {
    pub provider_id: &'static str,
    pub display_name: &'static str,
    pub telugu_support: &'static str,
    pub search_functionality: &'static str,
    pub synced_availability: &'static str,
    pub word_level_timestamps: &'static str,
    pub auth_requirements: &'static str,
    pub rate_limits: &'static str,
    pub commercial_limits: &'static str,
    pub enabled: bool,
}

pub fn provider_audit_catalog(
    lrclib_enabled: bool,
    lyrics_ovh_enabled: bool,
    musixmatch_configured: bool,
    cider_configured: bool,
) -> Vec<ProviderAuditEntry> {
    vec![
        ProviderAuditEntry {
            provider_id: "lrclib",
            display_name: "LRCLIB (lrclib.net)",
            telugu_support: "Strong for Romanized titles; weak for Telugu-script query strings (transliterated automatically)",
            search_functionality: "/api/get + /api/search with up to 10 query variants",
            synced_availability: "Yes — LRC line & lyricsfile YAML word-sync",
            word_level_timestamps: "Yes (community subset)",
            auth_requirements: "None (custom User-Agent)",
            rate_limits: "Polite 200 ms spacing + backoff",
            commercial_limits: "Open-source community DB; lyrics remain third-party works",
            enabled: lrclib_enabled,
        },
        ProviderAuditEntry {
            provider_id: "lyrics.ovh",
            display_name: "Lyrics.ovh (api.lyrics.ovh)",
            telugu_support: "Partial (plain text only)",
            search_functionality: "/v1/{artist}/{title} + /suggest/{term}",
            synced_availability: "No — plain text fallback only",
            word_level_timestamps: "No",
            auth_requirements: "None",
            rate_limits: "350 ms spacing + retry",
            commercial_limits: "Public API; no formal SLA",
            enabled: lyrics_ovh_enabled,
        },
        ProviderAuditEntry {
            provider_id: "musixmatch",
            display_name: "Musixmatch API (BYO key)",
            telugu_support: "Broad Telugu catalog (requires licensed key)",
            search_functionality: "matcher.lyrics.get with track_isrc",
            synced_availability: "Commercial tier only",
            word_level_timestamps: "Commercial license only",
            auth_requirements: "User-supplied key (Windows Credential Manager)",
            rate_limits: "~2,000 req/day free tier",
            commercial_limits: "Free tier strictly non-commercial (~30% snippet)",
            enabled: musixmatch_configured,
        },
        ProviderAuditEntry {
            provider_id: "cider",
            display_name: "Cider Local API (BYO token)",
            telugu_support: "Matches Apple Music catalog (including TTML)",
            search_functionality: "Loopback 127.0.0.1:10767/api/v1/amapi/run-v3",
            synced_availability: "Yes — TTML line & syllable sync",
            word_level_timestamps: "Yes (syllable-lyrics)",
            auth_requirements: "User-supplied Cider token",
            rate_limits: "Localhost only",
            commercial_limits: "Requires user's own Cider app & subscription",
            enabled: cider_configured,
        },
        ProviderAuditEntry {
            provider_id: "local",
            display_name: "Local Sidecars & Folder Library",
            telugu_support: "Full Telugu UTF-8 (.lrc, .ttml, .srt, .vtt, .txt)",
            search_functionality: "Adjacent sidecars + recursive index + ISRC match",
            synced_availability: "Yes for .lrc, .ttml, .srt, .vtt",
            word_level_timestamps: "Yes for enhanced .lrc & syllable .ttml",
            auth_requirements: "None (offline)",
            rate_limits: "None (local disk)",
            commercial_limits: "User-owned files",
            enabled: true,
        },
    ]
}

#[cfg(feature = "desktop")]
pub mod remote {
    use std::collections::HashSet;
    use std::time::{Duration, Instant};

    use reqwest::Client;
    use serde::Deserialize;

    use crate::lyrics::formats::{parse_lyricsfile_yaml, parse_ttml};
    use crate::lyrics::lrc_parser::LrcParser;
    use crate::lyrics::matching::{normalize_isrc, LyricsConfidenceScorer, TrackTextNormalizer};
    use crate::lyrics::models::{LyricDocument, LyricTiming, LyricsSearchQuery, ProviderQueryAttempt};
    use crate::lyrics::multilingual::{LyricsLanguageDetector, TeluguTransliterator};
    use crate::lyrics::providers::{ProviderFetchOutcome, ProviderTraceResult};
    use crate::media::metadata::PlaybackSnapshot;

    const USER_AGENT: &str = "Afterglow/1.0 (https://github.com/afterglow-app; Windows Rust lyrics studio)";

    #[derive(Clone, Debug, Deserialize)]
    struct LrclibRecord {
        id: Option<i64>,
        name: Option<String>,
        #[serde(rename = "trackName")]
        track_name: Option<String>,
        #[serde(rename = "artistName")]
        artist_name: Option<String>,
        #[serde(rename = "albumName")]
        album_name: Option<String>,
        duration: Option<f64>,
        instrumental: Option<bool>,
        #[serde(rename = "hasWordSync")]
        has_word_sync: Option<bool>,
        #[serde(rename = "plainLyrics")]
        plain_lyrics: Option<String>,
        #[serde(rename = "syncedLyrics")]
        synced_lyrics: Option<String>,
        lyricsfile: Option<String>,
    }

    pub fn build_http_client() -> Client {
        Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap_or_else(|_| Client::new())
    }

    async fn get_with_retry(
        client: &Client,
        url: &str,
        max_retries: usize,
        timeout: Duration,
    ) -> (Option<Vec<u8>>, Option<u16>, bool) {
        let mut attempt = 0usize;
        loop {
            match client
                .get(url)
                .header("Accept", "application/json")
                .timeout(timeout)
                .send()
                .await
            {
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    let retry_after = resp
                        .headers()
                        .get("retry-after")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|s| s.parse::<f64>().ok());
                    if (status == 429 || (500..=599).contains(&status)) && attempt < max_retries {
                        let delay = retry_after
                            .unwrap_or_else(|| 0.35 * 2.0_f64.powi(attempt as i32))
                            .min(4.0);
                        attempt += 1;
                        tokio::time::sleep(Duration::from_millis((delay * 1000.0) as u64)).await;
                        continue;
                    }
                    let body = resp.bytes().await.ok().map(|b| b.to_vec());
                    return (body, Some(status), false);
                }
                Err(_) => {
                    if attempt < max_retries {
                        let delay = 0.35 * 2.0_f64.powi(attempt as i32);
                        attempt += 1;
                        tokio::time::sleep(Duration::from_millis((delay * 1000.0) as u64)).await;
                        continue;
                    }
                    return (None, None, true);
                }
            }
        }
    }

    fn lrclib_record_to_doc(record: &LrclibRecord, query: &LyricsSearchQuery) -> Option<LyricDocument> {
        let title = record
            .track_name
            .as_deref()
            .or(record.name.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&query.title);
        let artist = record
            .artist_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&query.artist);
        let source_tag = record
            .id
            .map(|id| format!("LRCLIB #{id}"))
            .unwrap_or_else(|| "LRCLIB".to_string());
        let album = record.album_name.clone();
        let duration = record.duration.or(query.duration);

        if let Some(ref yaml) = record.lyricsfile {
            if !yaml.trim().is_empty() {
                if let Some(doc) = parse_lyricsfile_yaml(yaml, title, artist, &source_tag, album.clone(), duration) {
                    return Some(doc);
                }
            }
        }
        if let Some(ref synced) = record.synced_lyrics {
            if !synced.trim().is_empty() {
                let doc = LrcParser::parse(synced, title, artist, &source_tag)
                    .with_metadata(album.clone(), duration, None, query.isrc.clone());
                if !doc.lines.is_empty() {
                    return Some(doc);
                }
            }
        }
        if let Some(ref plain) = record.plain_lyrics {
            if !plain.trim().is_empty() {
                let doc = LrcParser::parse_plain(plain, title, artist, &source_tag)
                    .with_metadata(album, duration, None, query.isrc.clone());
                if !doc.lines.is_empty() {
                    return Some(doc);
                }
            }
        }
        None
    }

    fn score_record(query: &LyricsSearchQuery, rec: &LrclibRecord, genre: Option<&str>) -> f64 {
        let stub = LyricDocument::new(
            rec.track_name.as_deref().or(rec.name.as_deref()).unwrap_or(""),
            rec.artist_name.as_deref().unwrap_or(""),
            "lrclib",
            Vec::new(),
            LyricTiming::Plain,
        )
        .with_metadata(rec.album_name.clone(), rec.duration, None, None);
        LyricsConfidenceScorer::score(query, &stub, genre).total
    }

    fn has_telugu(rec: &LrclibRecord) -> bool {
        let combined = format!(
            "{}{}{}",
            rec.synced_lyrics.as_deref().unwrap_or(""),
            rec.plain_lyrics.as_deref().unwrap_or(""),
            rec.lyricsfile.as_deref().unwrap_or("")
        );
        LyricsLanguageDetector::contains_telugu_script(&combined)
    }

    fn ranking_score(query: &LyricsSearchQuery, rec: &LrclibRecord, genre: Option<&str>) -> f64 {
        let base = score_record(query, rec, genre);
        if base < 0.54 {
            return base;
        }
        let has_word = rec.has_word_sync == Some(true)
            || rec.lyricsfile.as_deref().map(|y| y.contains("words:")).unwrap_or(false);
        let has_sync = rec.synced_lyrics.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false);
        let has_plain = rec.plain_lyrics.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false);
        let timing_score = if has_word {
            3.0
        } else if has_sync {
            2.0
        } else if has_plain {
            1.0
        } else {
            return base - 0.5;
        };
        let det = LyricsLanguageDetector::detect(&query.title, &query.artist, &query.album, genre, None);
        let te_bonus = if det.language.is_telugu() && has_telugu(rec) { 0.08 } else { 0.0 };
        timing_score + base + te_bonus
    }

    fn url_encode_component(val: &str) -> String {
        let mut out = String::with_capacity(val.len() * 2);
        for b in val.bytes() {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                out.push(b as char);
            } else {
                out.push_str(&format!("%{b:02X}"));
            }
        }
        out
    }

    pub async fn fetch_lrclib(
        client: &Client,
        track: &PlaybackSnapshot,
        query: &LyricsSearchQuery,
    ) -> ProviderTraceResult {
        let genre = track.track_genre.as_deref();
        let mut attempts = Vec::new();
        let mut candidates: Vec<LrclibRecord> = Vec::new();
        let mut seen_ids = HashSet::new();
        let mut any_network_err = false;

        if !query.title.is_empty() && !query.artist.is_empty() {
            let mut exact_variants = Vec::new();
            let mut params = format!(
                "track_name={}&artist_name={}",
                url_encode_component(&query.title),
                url_encode_component(&query.artist)
            );
            if !query.album.is_empty() {
                params.push_str(&format!("&album_name={}", url_encode_component(&query.album)));
            }
            if let Some(dur) = query.duration.filter(|&d| d > 0.0) {
                params.push_str(&format!("&duration={}", dur.round() as i64));
            }
            exact_variants.push(("Exact /api/get", params));
            let clean_t = TrackTextNormalizer::clean_title(&query.title);
            let prim_a = TrackTextNormalizer::primary_artist(&query.artist);
            if !clean_t.is_empty() && !prim_a.is_empty() && (clean_t != query.title || prim_a != query.artist) {
                exact_variants.push((
                    "Cleaned /api/get",
                    format!(
                        "track_name={}&artist_name={}",
                        url_encode_component(&clean_t),
                        url_encode_component(&prim_a)
                    ),
                ));
            }
            for (kind, qs) in exact_variants {
                let start = Instant::now();
                let url = format!("https://lrclib.net/api/get?{qs}");
                let (data, status, net_err) = get_with_retry(client, &url, 2, Duration::from_secs(10)).await;
                let latency = start.elapsed().as_secs_f64() * 1000.0;
                if net_err {
                    any_network_err = true;
                }
                if status == Some(200) {
                    if let Some(bytes) = data {
                        if let Ok(rec) = serde_json::from_slice::<LrclibRecord>(&bytes) {
                            let s = score_record(query, &rec, genre);
                            let ok = s >= 0.54;
                            attempts.push(ProviderQueryAttempt {
                                provider_id: "lrclib".to_string(),
                                provider_name: "LRCLIB".to_string(),
                                query_kind: kind.to_string(),
                                query_string: qs,
                                http_status: status,
                                result_count: 1,
                                matched_title: rec.track_name.clone().or_else(|| rec.name.clone()),
                                matched_artist: rec.artist_name.clone(),
                                confidence: Some(s),
                                outcome: if ok { "Exact hit" } else { "Rejected low confidence" }.to_string(),
                                latency_ms: latency,
                            });
                            if ok {
                                if rec.instrumental == Some(true)
                                    && rec.synced_lyrics.as_deref().unwrap_or("").is_empty()
                                    && rec.plain_lyrics.as_deref().unwrap_or("").is_empty()
                                    && rec.lyricsfile.as_deref().unwrap_or("").is_empty()
                                {
                                    return ProviderTraceResult {
                                        outcome: ProviderFetchOutcome::Instrumental {
                                            provider_id: "lrclib".to_string(),
                                        },
                                        attempts,
                                    };
                                }
                                let det = LyricsLanguageDetector::detect(&track.title, &track.artist, &track.album, genre, None);
                                if let Some(mut doc) = lrclib_record_to_doc(&rec, query) {
                                    if doc.isrc.is_none() {
                                        doc.isrc = query.isrc.clone();
                                    }
                                    if doc.timing == LyricTiming::Word && (!det.language.is_telugu() || has_telugu(&rec)) {
                                        let breakdown = LyricsConfidenceScorer::score(query, &doc, genre);
                                        return ProviderTraceResult {
                                            outcome: ProviderFetchOutcome::Hit {
                                                document: doc,
                                                confidence: breakdown.total,
                                                provider_id: "lrclib".to_string(),
                                                breakdown,
                                            },
                                            attempts,
                                        };
                                    }
                                }
                                candidates.push(rec);
                            }
                            continue;
                        }
                    }
                }
                attempts.push(ProviderQueryAttempt {
                    provider_id: "lrclib".to_string(),
                    provider_name: "LRCLIB".to_string(),
                    query_kind: kind.to_string(),
                    query_string: qs,
                    http_status: status,
                    result_count: 0,
                    matched_title: None,
                    matched_artist: None,
                    confidence: None,
                    outcome: if net_err {
                        "Network error".to_string()
                    } else if status == Some(404) {
                        "No exact match".to_string()
                    } else {
                        format!("HTTP {}", status.unwrap_or(0))
                    },
                    latency_ms: latency,
                });
            }
        }

        let variants = TeluguTransliterator::build_query_variants(query, genre);
        let det = LyricsLanguageDetector::detect(&query.title, &query.artist, &query.album, genre, None);
        for (idx, variant) in variants.into_iter().enumerate() {
            let qs = if let Some(ref q) = variant.q {
                format!("q={}", url_encode_component(q))
            } else {
                let mut parts = Vec::new();
                if !variant.title.is_empty() {
                    parts.push(format!("track_name={}", url_encode_component(&variant.title)));
                }
                if !variant.artist.is_empty() {
                    parts.push(format!("artist_name={}", url_encode_component(&variant.artist)));
                }
                parts.join("&")
            };
            if qs.is_empty() {
                continue;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
            let start = Instant::now();
            let url = format!("https://lrclib.net/api/search?{qs}");
            let (data, status, net_err) = get_with_retry(client, &url, 2, Duration::from_secs(10)).await;
            let latency = start.elapsed().as_secs_f64() * 1000.0;
            if net_err {
                any_network_err = true;
                attempts.push(ProviderQueryAttempt {
                    provider_id: "lrclib".to_string(),
                    provider_name: "LRCLIB".to_string(),
                    query_kind: variant.kind,
                    query_string: variant.display_string(),
                    http_status: None,
                    result_count: 0,
                    matched_title: None,
                    matched_artist: None,
                    confidence: None,
                    outcome: "Network error".to_string(),
                    latency_ms: latency,
                });
                continue;
            }
            let recs: Vec<LrclibRecord> = if status == Some(200) {
                data.and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
            } else {
                Vec::new()
            };
            let count = recs.len();
            for r in recs {
                if let Some(id) = r.id {
                    if seen_ids.insert(id) {
                        candidates.push(r);
                    }
                } else {
                    candidates.push(r);
                }
            }
            let best_now = candidates
                .iter()
                .filter(|r| score_record(query, r, genre) >= 0.54)
                .max_by(|a, b| {
                    ranking_score(query, a, genre)
                        .partial_cmp(&ranking_score(query, b, genre))
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
            attempts.push(ProviderQueryAttempt {
                provider_id: "lrclib".to_string(),
                provider_name: "LRCLIB".to_string(),
                query_kind: variant.kind,
                query_string: variant.display_string(),
                http_status: status,
                result_count: count,
                matched_title: best_now.and_then(|r| r.track_name.clone().or_else(|| r.name.clone())),
                matched_artist: best_now.and_then(|r| r.artist_name.clone()),
                confidence: best_now.map(|r| score_record(query, r, genre)),
                outcome: if best_now.is_some() { "Matched" } else { "No confident match" }.to_string(),
                latency_ms: latency,
            });
            if idx <= 3 {
                if let Some(b) = best_now {
                    let has_w = b.has_word_sync == Some(true)
                        || b.lyricsfile.as_deref().map(|y| y.contains("words:")).unwrap_or(false);
                    if has_w && (!det.language.is_telugu() || has_telugu(b)) {
                        break;
                    }
                }
            }
        }

        if let Some(best) = candidates
            .into_iter()
            .filter(|r| score_record(query, r, genre) >= 0.54)
            .max_by(|a, b| {
                ranking_score(query, a, genre)
                    .partial_cmp(&ranking_score(query, b, genre))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        {
            if best.instrumental == Some(true)
                && best.synced_lyrics.as_deref().unwrap_or("").is_empty()
                && best.plain_lyrics.as_deref().unwrap_or("").is_empty()
                && best.lyricsfile.as_deref().unwrap_or("").is_empty()
            {
                return ProviderTraceResult {
                    outcome: ProviderFetchOutcome::Instrumental {
                        provider_id: "lrclib".to_string(),
                    },
                    attempts,
                };
            }
            if let Some(mut doc) = lrclib_record_to_doc(&best, query) {
                if doc.isrc.is_none() {
                    doc.isrc = query.isrc.clone();
                }
                let breakdown = LyricsConfidenceScorer::score(query, &doc, genre);
                return ProviderTraceResult {
                    outcome: ProviderFetchOutcome::Hit {
                        document: doc,
                        confidence: breakdown.total,
                        provider_id: "lrclib".to_string(),
                        breakdown,
                    },
                    attempts,
                };
            }
        }

        ProviderTraceResult {
            outcome: if any_network_err {
                ProviderFetchOutcome::TransientError("LRCLIB network error".to_string())
            } else {
                ProviderFetchOutcome::NotFound
            },
            attempts,
        }
    }

    pub async fn fetch_lyrics_ovh(
        client: &Client,
        track: &PlaybackSnapshot,
        query: &LyricsSearchQuery,
    ) -> ProviderTraceResult {
        let mut attempts = Vec::new();
        let primary_a = TrackTextNormalizer::primary_artist(&query.artist);
        let clean_t = TrackTextNormalizer::clean_title(&query.title);
        let base_t = TrackTextNormalizer::strip_subtitle(&query.title);
        let pairs = [
            ("Exact original", query.artist.as_str(), query.title.as_str()),
            ("Cleaned + primary artist", primary_a.as_str(), clean_t.as_str()),
            ("Base title + primary artist", primary_a.as_str(), base_t.as_str()),
        ];
        let mut seen = HashSet::new();
        let mut saw_net_err = false;
        for (kind, artist, title) in pairs {
            if artist.trim().is_empty() || title.trim().is_empty() {
                continue;
            }
            let key = format!("{}|{}", artist.to_lowercase(), title.to_lowercase());
            if !seen.insert(key) {
                continue;
            }
            tokio::time::sleep(Duration::from_millis(350)).await;
            let start = Instant::now();
            let url = format!(
                "https://api.lyrics.ovh/v1/{}/{}",
                url_encode_component(artist),
                url_encode_component(title)
            );
            let (data, status, net_err) = get_with_retry(client, &url, 1, Duration::from_secs(7)).await;
            let latency = start.elapsed().as_secs_f64() * 1000.0;
            if net_err {
                saw_net_err = true;
                attempts.push(ProviderQueryAttempt {
                    provider_id: "lyrics.ovh".to_string(),
                    provider_name: "Lyrics.ovh".to_string(),
                    query_kind: kind.to_string(),
                    query_string: format!("{artist} / {title}"),
                    http_status: None,
                    result_count: 0,
                    matched_title: None,
                    matched_artist: None,
                    confidence: None,
                    outcome: "Network error".to_string(),
                    latency_ms: latency,
                });
                continue;
            }
            if status == Some(200) {
                if let Some(bytes) = data {
                    if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                        if let Some(raw) = json.get("lyrics").and_then(|v| v.as_str()) {
                            let cleaned = clean_ovh_lyrics(raw);
                            if !cleaned.is_empty() {
                                let doc = LrcParser::parse_plain(&cleaned, title, artist, "Lyrics.ovh (unsynced)")
                                    .with_metadata(
                                        if track.album.is_empty() { None } else { Some(track.album.clone()) },
                                        if track.duration > 0.0 { Some(track.duration) } else { None },
                                        track.track_identifier.clone(),
                                        query.isrc.clone(),
                                    );
                                let bd = LyricsConfidenceScorer::score(query, &doc, track.track_genre.as_deref());
                                if bd.total >= 0.50 {
                                    attempts.push(ProviderQueryAttempt {
                                        provider_id: "lyrics.ovh".to_string(),
                                        provider_name: "Lyrics.ovh".to_string(),
                                        query_kind: kind.to_string(),
                                        query_string: format!("{artist} / {title}"),
                                        http_status: status,
                                        result_count: 1,
                                        matched_title: Some(title.to_string()),
                                        matched_artist: Some(artist.to_string()),
                                        confidence: Some(bd.total),
                                        outcome: "Hit (plain)".to_string(),
                                        latency_ms: latency,
                                    });
                                    return ProviderTraceResult {
                                        outcome: ProviderFetchOutcome::Hit {
                                            document: doc,
                                            confidence: bd.total,
                                            provider_id: "lyrics.ovh".to_string(),
                                            breakdown: bd,
                                        },
                                        attempts,
                                    };
                                }
                            }
                        }
                    }
                }
            }
            attempts.push(ProviderQueryAttempt {
                provider_id: "lyrics.ovh".to_string(),
                provider_name: "Lyrics.ovh".to_string(),
                query_kind: kind.to_string(),
                query_string: format!("{artist} / {title}"),
                http_status: status,
                result_count: 0,
                matched_title: None,
                matched_artist: None,
                confidence: None,
                outcome: if status == Some(404) { "No match" } else { "Empty response" }.to_string(),
                latency_ms: latency,
            });
        }
        ProviderTraceResult {
            outcome: if saw_net_err {
                ProviderFetchOutcome::TransientError("Lyrics.ovh unreachable".to_string())
            } else {
                ProviderFetchOutcome::NotFound
            },
            attempts,
        }
    }

    fn clean_ovh_lyrics(raw: &str) -> String {
        let mut text = raw.replace("\r\n", "\n").replace('\r', "\n");
        if text.starts_with("Paroles de la chanson ") {
            if let Some(nl) = text.find('\n') {
                text = text[nl + 1..].to_string();
            }
        }
        let mut compact = Vec::new();
        let mut last_blank = true;
        for line in text.lines().map(str::trim) {
            if line.is_empty() {
                if !last_blank {
                    compact.push("");
                }
                last_blank = true;
            } else {
                compact.push(line);
                last_blank = false;
            }
        }
        compact.join("\n").trim().to_string()
    }

    pub async fn fetch_musixmatch(
        client: &Client,
        api_key: &str,
        track: &PlaybackSnapshot,
        query: &LyricsSearchQuery,
    ) -> ProviderFetchOutcome {
        let key = api_key.trim();
        if key.is_empty() {
            return ProviderFetchOutcome::NotFound;
        }
        let mut url = format!(
            "https://api.musixmatch.com/ws/1.1/matcher.lyrics.get?apikey={}&q_track={}&q_artist={}",
            url_encode_component(key),
            url_encode_component(&query.title),
            url_encode_component(&query.artist)
        );
        if let Some(isrc) = normalize_isrc(query.isrc.as_deref()) {
            url.push_str(&format!("&track_isrc={isrc}"));
        }
        let (data, status, net_err) = get_with_retry(client, &url, 1, Duration::from_secs(8)).await;
        if net_err {
            return ProviderFetchOutcome::TransientError("Musixmatch network error".to_string());
        }
        if status != Some(200) {
            return ProviderFetchOutcome::NotFound;
        }
        let Some(bytes) = data else {
            return ProviderFetchOutcome::NotFound;
        };
        let Ok(json) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            return ProviderFetchOutcome::NotFound;
        };
        let code = json.pointer("/message/header/status_code").and_then(|v| v.as_i64());
        if code != Some(200) {
            return ProviderFetchOutcome::NotFound;
        }
        let Some(raw) = json.pointer("/message/body/lyrics/lyrics_body").and_then(|v| v.as_str()) else {
            return ProviderFetchOutcome::NotFound;
        };
        let cleaned = raw
            .lines()
            .filter(|l| {
                !l.contains("This Lyrics is NOT for Commercial use")
                    && !l.trim().starts_with("*******")
            })
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_string();
        if cleaned.is_empty() {
            return ProviderFetchOutcome::NotFound;
        }
        let doc = LrcParser::parse_plain(&cleaned, &track.title, &track.artist, "Musixmatch API")
            .with_metadata(
                if track.album.is_empty() { None } else { Some(track.album.clone()) },
                if track.duration > 0.0 { Some(track.duration) } else { None },
                track.track_identifier.clone(),
                query.isrc.clone(),
            );
        let bd = LyricsConfidenceScorer::score(query, &doc, track.track_genre.as_deref());
        ProviderFetchOutcome::Hit {
            document: doc,
            confidence: bd.total,
            provider_id: "musixmatch".to_string(),
            breakdown: bd,
        }
    }

    pub async fn fetch_cider_local(
        client: &Client,
        app_token: &str,
        track: &PlaybackSnapshot,
        query: &LyricsSearchQuery,
    ) -> ProviderFetchOutcome {
        let token = app_token.trim();
        if token.is_empty() {
            return ProviderFetchOutcome::NotFound;
        }
        let storefront_json = cider_amapi(client, "/v1/me/storefront", token).await;
        let Some(storefront) = storefront_json
            .as_ref()
            .and_then(|j| j.pointer("/data/data/0/id"))
            .and_then(|v| v.as_str())
        else {
            return ProviderFetchOutcome::NotFound;
        };
        let term = url_encode_component(&format!("{} {}", query.title, query.artist));
        let search_path = format!("/v1/catalog/{storefront}/search?term={term}&types=songs&limit=1");
        let search_json = cider_amapi(client, &search_path, token).await;
        let Some(song_id) = search_json
            .as_ref()
            .and_then(|j| j.pointer("/data/results/songs/data/0/id"))
            .and_then(|v| v.as_str())
        else {
            return ProviderFetchOutcome::NotFound;
        };
        for kind in ["syllable-lyrics", "lyrics"] {
            let path = format!("/v1/catalog/{storefront}/songs/{song_id}/{kind}");
            if let Some(json) = cider_amapi(client, &path, token).await {
                if let Some(ttml) = find_json_string("ttml", &json) {
                    let doc = parse_ttml(&ttml, &track.title, &track.artist, "Cider TTML", query.isrc.clone());
                    if !doc.lines.is_empty() {
                        let bd = LyricsConfidenceScorer::score(query, &doc, track.track_genre.as_deref());
                        return ProviderFetchOutcome::Hit {
                            document: doc,
                            confidence: bd.total,
                            provider_id: "cider".to_string(),
                            breakdown: bd,
                        };
                    }
                }
            }
        }
        ProviderFetchOutcome::NotFound
    }

    async fn cider_amapi(client: &Client, path: &str, token: &str) -> Option<serde_json::Value> {
        let resp = client
            .post("http://127.0.0.1:10767/api/v1/amapi/run-v3")
            .header("apptoken", token)
            .json(&serde_json::json!({ "path": path }))
            .timeout(Duration::from_secs(4))
            .send()
            .await
            .ok()?;
        if resp.status().as_u16() != 200 {
            return None;
        }
        resp.json().await.ok()
    }

    fn find_json_string(key: &str, val: &serde_json::Value) -> Option<String> {
        match val {
            serde_json::Value::Object(map) => {
                if let Some(serde_json::Value::String(s)) = map.get(key) {
                    return Some(s.clone());
                }
                for child in map.values() {
                    if let Some(found) = find_json_string(key, child) {
                        return Some(found);
                    }
                }
                None
            }
            serde_json::Value::Array(arr) => {
                for item in arr {
                    if let Some(found) = find_json_string(key, item) {
                        return Some(found);
                    }
                }
                None
            }
            _ => None,
        }
    }

    pub async fn enrich_isrc_musicbrainz(client: &Client, track: &PlaybackSnapshot) -> Option<String> {
        if let Some(existing) = normalize_isrc(track.isrc.as_deref()) {
            return Some(existing);
        }
        if track.title.is_empty() || track.artist.is_empty() {
            return None;
        }
        let base_t = TrackTextNormalizer::strip_subtitle(&track.title);
        let title = if LyricsLanguageDetector::contains_telugu_script(&base_t) {
            TeluguTransliterator::transliterate_to_latin(&base_t)
        } else {
            TrackTextNormalizer::clean_title(&track.title)
        };
        let artist = TrackTextNormalizer::primary_artist(&track.artist);
        let mb_q = format!("recording:\"{title}\" AND artist:\"{artist}\"");
        let url = format!(
            "https://musicbrainz.org/ws/2/recording/?query={}&inc=isrcs&fmt=json&limit=3",
            url_encode_component(&mb_q)
        );
        let (data, status, _) = get_with_retry(client, &url, 0, Duration::from_secs(4)).await;
        if status != Some(200) {
            return None;
        }
        let bytes = data?;
        let json: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
        let target_ms = if track.duration > 0.0 {
            Some(track.duration * 1000.0)
        } else {
            None
        };
        for rec in json.get("recordings")?.as_array()? {
            if let (Some(t_ms), Some(len_ms)) = (target_ms, rec.get("length").and_then(|v| v.as_f64())) {
                if (len_ms - t_ms).abs() > 6000.0 {
                    continue;
                }
            }
            if let Some(first) = rec.get("isrcs").and_then(|v| v.as_array()).and_then(|a| a.first()).and_then(|v| v.as_str()) {
                return normalize_isrc(Some(first));
            }
        }
        None
    }
}
