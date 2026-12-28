use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::lyrics::matching::normalize_isrc;
use crate::lyrics::models::{LyricDocument, LyricTiming};
use crate::media::metadata::PlaybackSnapshot;

const MAX_CACHE_ENTRIES: usize = 320;
const MAX_ISRC_ENTRIES: usize = 500;
const WORD_HIT_TTL_SECS: u64 = 14 * 24 * 3600;
const STANDARD_HIT_TTL_SECS: u64 = 7 * 24 * 3600;
const MISS_TTL_SECS: u64 = 3600;

#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CacheEntry {
    pub document: Option<LyricDocument>,
    pub instrumental: bool,
    pub provider_id: String,
    pub confidence: f64,
    pub cached_at_epoch_secs: u64,
    pub resolved_isrc: Option<String>,
}

#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UniversalLyricsCache {
    pub schema_version: u32,
    pub entries: HashMap<String, CacheEntry>,
    pub isrc_map: HashMap<String, String>,
}

impl UniversalLyricsCache {
    pub fn new() -> Self {
        Self {
            schema_version: 3,
            entries: HashMap::new(),
            isrc_map: HashMap::new(),
        }
    }

    pub fn cache_key(provider_id: &str, track: &PlaybackSnapshot, isrc: Option<&str>) -> String {
        if let Some(norm) = normalize_isrc(isrc) {
            format!("{provider_id}|isrc:{norm}")
        } else {
            format!("{provider_id}|{}|{}", track.identity(), track.duration.round() as i64)
        }
    }

    pub fn lookup(&mut self, key: &str, now_secs: u64) -> Option<CacheEntry> {
        let entry = self.entries.get(key)?.clone();
        let ttl = if let Some(ref doc) = entry.document {
            if doc.timing == LyricTiming::Word {
                WORD_HIT_TTL_SECS
            } else {
                STANDARD_HIT_TTL_SECS
            }
        } else if entry.instrumental {
            STANDARD_HIT_TTL_SECS
        } else {
            MISS_TTL_SECS
        };
        if now_secs.saturating_sub(entry.cached_at_epoch_secs) > ttl {
            self.entries.remove(key);
            return None;
        }
        Some(entry)
    }

    pub fn store(&mut self, key: String, entry: CacheEntry) {
        self.entries.insert(key, entry);
        if self.entries.len() > MAX_CACHE_ENTRIES {
            let mut keys: Vec<(String, u64)> = self
                .entries
                .iter()
                .map(|(k, v)| (k.clone(), v.cached_at_epoch_secs))
                .collect();
            keys.sort_by_key(|(_, t)| *t);
            let remove_count = self.entries.len() - MAX_CACHE_ENTRIES;
            for (old_k, _) in keys.into_iter().take(remove_count) {
                self.entries.remove(&old_k);
            }
        }
    }

    pub fn lookup_isrc(&self, identity: &str) -> Option<String> {
        self.isrc_map.get(identity).cloned()
    }

    pub fn store_isrc(&mut self, identity: String, isrc: &str) {
        let Some(norm) = normalize_isrc(Some(isrc)) else {
            return;
        };
        self.isrc_map.insert(identity, norm);
        if self.isrc_map.len() > MAX_ISRC_ENTRIES {
            let excess = self.isrc_map.len() - MAX_ISRC_ENTRIES;
            let drop_keys: Vec<String> = self.isrc_map.keys().take(excess).cloned().collect();
            for k in drop_keys {
                self.isrc_map.remove(&k);
            }
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.isrc_map.clear();
    }

    pub fn now_epoch_secs() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    #[cfg(feature = "desktop")]
    pub fn load_from_disk(path: &std::path::Path) -> Self {
        let Ok(bytes) = std::fs::read(path) else {
            return Self::new();
        };
        let Ok(mut cache) = serde_json::from_slice::<Self>(&bytes) else {
            return Self::new();
        };
        if cache.schema_version < 3 {
            cache
                .entries
                .retain(|_, v| v.document.is_some() || v.instrumental);
            cache.schema_version = 3;
        }
        cache
    }

    #[cfg(feature = "desktop")]
    pub fn save_to_disk(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        let data = serde_json::to_vec(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(&tmp, data)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }
}
