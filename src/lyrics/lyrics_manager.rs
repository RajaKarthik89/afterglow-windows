use crate::lyrics::models::{LyricDocument, ProviderQueryAttempt};
use crate::lyrics::multilingual::{LanguageDetectionResult, LyricScript};

#[derive(Clone, Debug)]
pub struct UniversalLyricsDiagnostics {
    pub attempted_providers: Vec<String>,
    pub winning_provider: Option<String>,
    pub resolved_isrc: Option<String>,
    pub isrc_source: String,
    pub from_cache: bool,
    pub cache_status: String,
    pub confidence: Option<f64>,
    pub confidence_summary: Option<String>,
    pub attempts: Vec<ProviderQueryAttempt>,
    pub failure_reason: Option<String>,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct UniversalLyricsResult {
    pub document: Option<LyricDocument>,
    pub instrumental: bool,
    pub diagnostics: UniversalLyricsDiagnostics,
}

#[derive(Clone, Debug)]
pub struct LyricsDiagnosticsReport {
    pub source_app: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: Option<String>,
    pub duration: f64,
    pub isrc: Option<String>,
    pub isrc_source: String,
    pub detected_language: LanguageDetectionResult,
    pub sidecar_status: String,
    pub local_library_status: String,
    pub cache_status: String,
    pub providers_queried: Vec<String>,
    pub attempts: Vec<ProviderQueryAttempt>,
    pub winning_provider: Option<String>,
    pub winning_source_name: Option<String>,
    pub lyrics_available: bool,
    pub lyrics_script: Option<LyricScript>,
    pub line_count: usize,
    pub word_mark_count: usize,
    pub timestamp_status: String,
    pub confidence: Option<f64>,
    pub confidence_summary: Option<String>,
    pub final_result: String,
    pub failure_reason: Option<String>,
}

impl LyricsDiagnosticsReport {
    pub fn formatted_text(&self) -> String {
        let mut lines = vec![
            format!("Song: {}", if self.title.is_empty() { "None" } else { &self.title }),
            format!("Artist: {}", if self.artist.is_empty() { "Unknown" } else { &self.artist }),
            format!("Album: {}", if self.album.is_empty() { "Unknown" } else { &self.album }),
            format!("Source: {}", self.source_app),
            format!("Genre: {}", self.genre.as_deref().unwrap_or("Unavailable")),
            format!(
                "Duration: {}",
                if self.duration > 0.0 {
                    format!("{:.1}s", self.duration)
                } else {
                    "Unavailable".to_string()
                }
            ),
            format!(
                "Language: {} [{}] — {}",
                self.detected_language.language.display_label(),
                self.detected_language.script.label(),
                self.detected_language.reason
            ),
            format!(
                "ISRC: {}",
                self.isrc
                    .as_deref()
                    .map(|i| format!("{i} ({})", self.isrc_source))
                    .unwrap_or_else(|| "Unavailable".to_string())
            ),
            format!("Sidecar lyrics: {}", self.sidecar_status),
            format!("Local library: {}", self.local_library_status),
            format!("Cache status: {}", self.cache_status),
            format!(
                "Providers queried: {}",
                if self.providers_queried.is_empty() {
                    "None".to_string()
                } else {
                    self.providers_queried.join(", ")
                }
            ),
            format!("Timestamp availability: {}", self.timestamp_status),
            format!("Final result: {}", self.final_result),
        ];
        if let Some(ref w) = self.winning_provider {
            lines.push(format!("Winning provider: {w}"));
        }
        if let Some(ref r) = self.failure_reason {
            lines.push(format!("Failure reason: {r}"));
        }
        lines.join("\n")
    }
}

pub fn should_replace_document(current: Option<&LyricDocument>, candidate: &LyricDocument) -> bool {
    match current {
        None => true,
        Some(existing) => candidate.timing.rank() > existing.timing.rank(),
    }
}

#[cfg(feature = "desktop")]
pub async fn resolve_remote_lyrics(
    client: &reqwest::Client,
    cache: &std::sync::Arc<tokio::sync::Mutex<crate::lyrics::cache::UniversalLyricsCache>>,
    health: &std::sync::Arc<tokio::sync::Mutex<crate::lyrics::providers::ProviderHealthTracker>>,
    track: &crate::media::metadata::PlaybackSnapshot,
    local_candidate: Option<LyricDocument>,
    lrclib_enabled: bool,
    lyrics_ovh_enabled: bool,
    musixmatch_api_key: &str,
    cider_app_token: &str,
    enrich_isrc: bool,
    offline_only: bool,
    bypass_cache: bool,
) -> UniversalLyricsResult {
    use std::time::Instant;

    use crate::lyrics::cache::{CacheEntry, UniversalLyricsCache};
    use crate::lyrics::matching::{normalize_isrc, LyricsConfidenceScorer};
    use crate::lyrics::models::{LyricTiming, LyricsSearchQuery};
    use crate::lyrics::providers::remote;
    use crate::lyrics::providers::ProviderFetchOutcome;

    let mut attempted = Vec::new();
    let mut notes = Vec::new();
    let mut trace_attempts = Vec::new();
    let mut cache_status = if bypass_cache { "Bypassed" } else { "Miss" }.to_string();

    if let Some(ref local) = local_candidate {
        attempted.push("local".to_string());
        if local.timing == LyricTiming::Word {
            let q = LyricsSearchQuery {
                title: track.title.clone(),
                artist: track.artist.clone(),
                album: track.album.clone(),
                duration: if track.duration > 0.0 { Some(track.duration) } else { None },
                isrc: track.isrc.clone(),
            };
            let bd = LyricsConfidenceScorer::score(&q, local, track.track_genre.as_deref());
            return UniversalLyricsResult {
                document: Some(local.clone()),
                instrumental: false,
                diagnostics: UniversalLyricsDiagnostics {
                    attempted_providers: attempted,
                    winning_provider: Some("local".to_string()),
                    resolved_isrc: local.isrc.clone().or_else(|| track.isrc.clone()),
                    isrc_source: "Local".to_string(),
                    from_cache: false,
                    cache_status: "Local hit (word-synced)".to_string(),
                    confidence: Some(bd.total),
                    confidence_summary: Some(bd.summary()),
                    attempts: trace_attempts,
                    failure_reason: None,
                    notes: vec!["Matched local word-timed lyrics".to_string()],
                },
            };
        }
    }

    let mut resolved_isrc = normalize_isrc(track.isrc.as_deref());
    let mut isrc_source = if resolved_isrc.is_some() {
        "Metadata"
    } else {
        "Unavailable"
    }
    .to_string();

    if resolved_isrc.is_none() {
        let guard = cache.lock().await;
        if let Some(c_isrc) = guard.lookup_isrc(&track.identity()) {
            resolved_isrc = Some(c_isrc);
            isrc_source = "Cached (MusicBrainz)".to_string();
        }
    }

    if resolved_isrc.is_none() && enrich_isrc && !offline_only {
        if let Some(mb_isrc) = remote::enrich_isrc_musicbrainz(client, track).await {
            let mut guard = cache.lock().await;
            guard.store_isrc(track.identity(), &mb_isrc);
            resolved_isrc = Some(mb_isrc.clone());
            isrc_source = "MusicBrainz".to_string();
            notes.push(format!("Resolved ISRC {mb_isrc}"));
        }
    }

    let query = LyricsSearchQuery {
        title: track.title.clone(),
        artist: track.artist.clone(),
        album: track.album.clone(),
        duration: if track.duration > 0.0 { Some(track.duration) } else { None },
        isrc: resolved_isrc.clone(),
    };

    let mut best_doc = local_candidate;
    let mut best_provider = best_doc.as_ref().map(|_| "local".to_string());
    let mut best_conf = best_doc
        .as_ref()
        .map(|d| LyricsConfidenceScorer::score(&query, d, track.track_genre.as_deref()).total);
    let mut best_summary = best_doc
        .as_ref()
        .map(|d| LyricsConfidenceScorer::score(&query, d, track.track_genre.as_deref()).summary());
    let mut from_cache = false;
    let mut saw_transient = None;

    let order: Vec<(&str, &str, bool, bool)> = vec![
        ("cider", "Cider Local API", !cider_app_token.trim().is_empty(), true),
        ("lrclib", "LRCLIB", lrclib_enabled, true),
        ("musixmatch", "Musixmatch API", !musixmatch_api_key.trim().is_empty(), false),
        ("lyrics.ovh", "Lyrics.ovh", lyrics_ovh_enabled, false),
    ];

    for (pid, pname, enabled, supports_sync) in order {
        if !enabled {
            continue;
        }
        if let Some(ref cur) = best_doc {
            if cur.timing != LyricTiming::Plain && !supports_sync {
                notes.push(format!("{pname}: skipped (synced lyrics already found)"));
                continue;
            }
        }
        attempted.push(pid.to_string());
        let id_key = UniversalLyricsCache::cache_key(pid, track, None);
        let prim_key = UniversalLyricsCache::cache_key(pid, track, resolved_isrc.as_deref());
        let now_epoch = UniversalLyricsCache::now_epoch_secs();

        if !bypass_cache {
            let mut c_guard = cache.lock().await;
            let hit = c_guard
                .lookup(&prim_key, now_epoch)
                .or_else(|| c_guard.lookup(&id_key, now_epoch));
            if let Some(entry) = hit {
                if entry.instrumental && best_doc.is_none() {
                    return UniversalLyricsResult {
                        document: None,
                        instrumental: true,
                        diagnostics: UniversalLyricsDiagnostics {
                            attempted_providers: attempted,
                            winning_provider: Some(pid.to_string()),
                            resolved_isrc,
                            isrc_source,
                            from_cache: true,
                            cache_status: "Hit (instrumental)".to_string(),
                            confidence: Some(1.0),
                            confidence_summary: Some("Instrumental".to_string()),
                            attempts: trace_attempts,
                            failure_reason: Some("Track marked instrumental".to_string()),
                            notes,
                        },
                    };
                }
                if let Some(doc) = entry.document {
                    cache_status = format!("Hit ({pname}, {})", doc.timing.label());
                    if should_replace_document(best_doc.as_ref(), &doc) {
                        best_doc = Some(doc);
                        best_provider = Some(pid.to_string());
                        best_conf = Some(entry.confidence);
                        best_summary = Some(format!("Cached · {pname}"));
                        from_cache = true;
                    }
                    if best_doc.as_ref().map(|d| d.timing) == Some(LyricTiming::Word) {
                        break;
                    }
                    continue;
                }
                cache_status = format!("Negative cache hit ({pname})");
                continue;
            }
        }

        if offline_only {
            continue;
        }
        {
            let mut h_guard = health.lock().await;
            if h_guard.should_skip(pid, Instant::now()) {
                notes.push(format!("{pname}: cooldown active"));
                continue;
            }
        }

        let started = Instant::now();
        let trace = match pid {
            "lrclib" => remote::fetch_lrclib(client, track, &query).await,
            "lyrics.ovh" => remote::fetch_lyrics_ovh(client, track, &query).await,
            "musixmatch" => crate::lyrics::providers::ProviderTraceResult {
                outcome: remote::fetch_musixmatch(client, musixmatch_api_key, track, &query).await,
                attempts: Vec::new(),
            },
            "cider" => crate::lyrics::providers::ProviderTraceResult {
                outcome: remote::fetch_cider_local(client, cider_app_token, track, &query).await,
                attempts: Vec::new(),
            },
            _ => continue,
        };
        let latency = started.elapsed().as_secs_f64() * 1000.0;
        trace_attempts.extend(trace.attempts);

        match trace.outcome {
            ProviderFetchOutcome::Hit { document, confidence, provider_id, breakdown } => {
                health.lock().await.record_success(&provider_id, pname, latency);
                let entry = CacheEntry {
                    document: Some(document.clone()),
                    instrumental: false,
                    provider_id: provider_id.clone(),
                    confidence,
                    cached_at_epoch_secs: now_epoch,
                    resolved_isrc: resolved_isrc.clone(),
                };
                let mut c_guard = cache.lock().await;
                c_guard.store(prim_key.clone(), entry.clone());
                if prim_key != id_key {
                    c_guard.store(id_key, entry);
                }
                drop(c_guard);
                if should_replace_document(best_doc.as_ref(), &document) {
                    best_doc = Some(document);
                    best_provider = Some(provider_id);
                    best_conf = Some(confidence);
                    best_summary = Some(breakdown.summary());
                    from_cache = false;
                }
                if best_doc.as_ref().map(|d| d.timing) == Some(LyricTiming::Word) {
                    break;
                }
            }
            ProviderFetchOutcome::Instrumental { provider_id } => {
                health.lock().await.record_success(&provider_id, pname, latency);
                let entry = CacheEntry {
                    document: None,
                    instrumental: true,
                    provider_id: provider_id.clone(),
                    confidence: 1.0,
                    cached_at_epoch_secs: now_epoch,
                    resolved_isrc: resolved_isrc.clone(),
                };
                cache.lock().await.store(prim_key, entry);
                if best_doc.is_none() {
                    return UniversalLyricsResult {
                        document: None,
                        instrumental: true,
                        diagnostics: UniversalLyricsDiagnostics {
                            attempted_providers: attempted,
                            winning_provider: Some(provider_id),
                            resolved_isrc,
                            isrc_source,
                            from_cache: false,
                            cache_status,
                            confidence: Some(1.0),
                            confidence_summary: Some("Instrumental".to_string()),
                            attempts: trace_attempts,
                            failure_reason: Some("Track marked instrumental".to_string()),
                            notes,
                        },
                    };
                }
            }
            ProviderFetchOutcome::NotFound => {
                health.lock().await.record_success(pid, pname, latency);
                let entry = CacheEntry {
                    document: None,
                    instrumental: false,
                    provider_id: pid.to_string(),
                    confidence: 0.0,
                    cached_at_epoch_secs: now_epoch,
                    resolved_isrc: resolved_isrc.clone(),
                };
                cache.lock().await.store(prim_key, entry);
                notes.push(format!("{pname}: not found"));
            }
            ProviderFetchOutcome::TransientError(msg) => {
                saw_transient = Some(msg.clone());
                health.lock().await.record_failure(pid, pname, latency, true, Instant::now());
                notes.push(format!("{pname}: {msg}"));
            }
        }
    }

    let failure_reason = if let Some(ref doc) = best_doc {
        if doc.timing == LyricTiming::Plain {
            Some("No synchronized timestamps available (displaying unsynchronized lyrics)".to_string())
        } else {
            None
        }
    } else if offline_only {
        Some("Offline-only mode enabled and no cached lyrics found".to_string())
    } else if let Some(err) = saw_transient {
        Some(format!("Provider error: {err}"))
    } else {
        Some(format!("No matching lyrics found across {}", attempted.join(", ")))
    };

    UniversalLyricsResult {
        document: best_doc,
        instrumental: false,
        diagnostics: UniversalLyricsDiagnostics {
            attempted_providers: attempted,
            winning_provider: best_provider,
            resolved_isrc,
            isrc_source,
            from_cache,
            cache_status,
            confidence: best_conf,
            confidence_summary: best_summary,
            attempts: trace_attempts,
            failure_reason,
            notes,
        },
    }
}
