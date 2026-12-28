use std::collections::HashMap;

use crate::media::metadata::{select_candidate, MediaSessionState, PlaybackSnapshot, PlayerChoice};

#[derive(Clone, Debug)]
pub struct MediaPollResult {
    pub snapshot: Option<PlaybackSnapshot>,
    pub spotify_state: MediaSessionState,
    pub music_state: MediaSessionState,
    pub active_sessions_count: usize,
    pub error_note: Option<String>,
}

pub trait MediaBackend: Send + Sync {
    fn poll_sessions(&mut self, choice: PlayerChoice, previous: Option<PlayerChoice>) -> MediaPollResult;
    fn toggle_play_pause(&self, target: PlayerChoice);
    fn next_track(&self, target: PlayerChoice);
    fn previous_track(&self, target: PlayerChoice);
    fn seek(&self, target: PlayerChoice, position_seconds: f64);
}

pub struct UniversalMediaMonitor {
    artwork_cache: HashMap<String, Vec<u8>>,
    artwork_order: Vec<String>,
    max_artwork_entries: usize,
}

impl Default for UniversalMediaMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl UniversalMediaMonitor {
    pub fn new() -> Self {
        Self {
            artwork_cache: HashMap::new(),
            artwork_order: Vec::new(),
            max_artwork_entries: 40,
        }
    }

    pub fn choose_best(
        &self,
        sessions: &[PlaybackSnapshot],
        choice: PlayerChoice,
        previous: Option<PlayerChoice>,
    ) -> Option<PlaybackSnapshot> {
        select_candidate(sessions, choice, None, previous).cloned()
    }

    pub fn cache_artwork(&mut self, key: String, bytes: Vec<u8>) {
        if !self.artwork_cache.contains_key(&key) {
            self.artwork_order.push(key.clone());
        }
        self.artwork_cache.insert(key, bytes);
        while self.artwork_order.len() > self.max_artwork_entries {
            let old = self.artwork_order.remove(0);
            self.artwork_cache.remove(&old);
        }
    }

    pub fn get_artwork(&self, key: &str) -> Option<&[u8]> {
        self.artwork_cache.get(key).map(Vec::as_slice)
    }
}
