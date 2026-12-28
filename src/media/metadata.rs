use crate::lyrics::matching::TrackTextNormalizer;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlayerChoice {
    Automatic,
    Music,
    Spotify,
    Other,
}

impl PlayerChoice {
    pub const SELECTABLE: [Self; 3] = [Self::Automatic, Self::Music, Self::Spotify];

    pub fn label(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Music => "Apple Music",
            Self::Spotify => "Spotify",
            Self::Other => "Other Media App",
        }
    }

    pub fn from_source_app_id(app_id: &str) -> Self {
        let lower = app_id.to_lowercase();
        if lower.contains("spotify") {
            Self::Spotify
        } else if lower.contains("applemusic")
            || lower.contains("appleinc.applemusicwin")
            || lower.contains("itunes")
            || lower.contains("apple.music")
        {
            Self::Music
        } else {
            Self::Other
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MediaSessionState {
    Connected,
    NoActiveSession,
    NotRunning,
    NotSupported,
    Error(String),
}

impl MediaSessionState {
    pub fn label(&self) -> String {
        match self {
            Self::Connected => "Connected".to_string(),
            Self::NoActiveSession => "No active session".to_string(),
            Self::NotRunning => "Not running".to_string(),
            Self::NotSupported => "Not supported on this OS".to_string(),
            Self::Error(msg) => format!("Error: {msg}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlaybackSnapshot {
    pub player: PlayerChoice,
    pub source_app_id: Option<String>,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub position: f64,
    pub duration: f64,
    pub is_playing: bool,
    pub track_identifier: Option<String>,
    pub isrc: Option<String>,
    pub artwork_url: Option<String>,
    pub artwork_bytes: Option<Vec<u8>>,
    pub track_bpm: Option<f64>,
    pub track_genre: Option<String>,
    pub track_year: Option<i32>,
    pub local_file_path: Option<String>,
    pub updated_at: f64,
}

impl Default for PlaybackSnapshot {
    fn default() -> Self {
        Self {
            player: PlayerChoice::Automatic,
            source_app_id: None,
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            position: 0.0,
            duration: 0.0,
            is_playing: false,
            track_identifier: None,
            isrc: None,
            artwork_url: None,
            artwork_bytes: None,
            track_bpm: None,
            track_genre: None,
            track_year: None,
            local_file_path: None,
            updated_at: 0.0,
        }
    }
}

impl PlaybackSnapshot {
    pub fn identity(&self) -> String {
        identity_key(&self.artist, &self.title)
    }

    pub fn position_at(&self, uptime: f64, offset: f64) -> f64 {
        let elapsed = if self.is_playing {
            (uptime - self.updated_at).max(0.0)
        } else {
            0.0
        };
        let raw = (self.position + elapsed + offset).max(0.0);
        if self.duration > 0.0 {
            raw.min(self.duration)
        } else {
            raw
        }
    }
}

pub fn identity_key(artist: &str, title: &str) -> String {
    let na = TrackTextNormalizer::normalize(artist);
    let nt = TrackTextNormalizer::normalize(title);
    format!("{na}|{nt}")
}

#[derive(Clone, Debug)]
pub struct PlaybackClock {
    pub anchor_position: f64,
    pub anchor_uptime: f64,
    pub is_playing: bool,
    pub duration: f64,
    pub last_reported_position: f64,
    pub active_identity: Option<String>,
}

impl Default for PlaybackClock {
    fn default() -> Self {
        Self {
            anchor_position: 0.0,
            anchor_uptime: 0.0,
            is_playing: false,
            duration: 0.0,
            last_reported_position: -1.0,
            active_identity: None,
        }
    }
}

impl PlaybackClock {
    pub fn reset(
        &mut self,
        identity: Option<String>,
        position: f64,
        duration: f64,
        is_playing: bool,
        uptime: f64,
    ) {
        self.active_identity = identity;
        self.duration = duration.max(0.0);
        self.anchor_position = self.clamp(position);
        self.anchor_uptime = uptime;
        self.is_playing = is_playing;
        self.last_reported_position = position;
    }

    pub fn sync(
        &mut self,
        reported: f64,
        duration: f64,
        is_playing: bool,
        uptime: f64,
        identity: &str,
    ) {
        let clamped_dur = duration.max(0.0);
        if self.active_identity.as_deref() != Some(identity) {
            self.reset(Some(identity.to_string()), reported, clamped_dur, is_playing, uptime);
            return;
        }
        self.duration = clamped_dur;
        if self.is_playing != is_playing {
            self.anchor_position = self.clamp(reported);
            self.anchor_uptime = uptime;
            self.is_playing = is_playing;
            self.last_reported_position = reported;
            return;
        }
        let predicted = self.position_at(uptime, 0.0, 0.0);
        let drift = reported - predicted;
        let fresh = (reported - self.last_reported_position).abs() > 0.005;
        self.last_reported_position = reported;

        if !is_playing || drift.abs() > 0.75 {
            self.anchor_position = self.clamp(reported);
            self.anchor_uptime = uptime;
        } else if fresh && drift.abs() > 0.12 {
            let slewed = predicted + drift * 0.45;
            self.anchor_position = self.clamp(slewed);
            self.anchor_uptime = uptime;
        }
    }

    pub fn handle_seek(&mut self, position: f64, uptime: f64) {
        self.anchor_position = self.clamp(position);
        self.anchor_uptime = uptime;
        self.last_reported_position = self.anchor_position;
    }

    pub fn handle_system_wake(&mut self, uptime: f64) {
        if self.is_playing {
            self.anchor_position = self.clamp(self.last_reported_position);
        }
        self.anchor_uptime = uptime;
    }

    pub fn position_at(&self, uptime: f64, offset: f64, output_latency: f64) -> f64 {
        let elapsed = if self.is_playing {
            (uptime - self.anchor_uptime).max(0.0)
        } else {
            0.0
        };
        self.clamp(self.anchor_position + elapsed + offset - output_latency)
    }

    fn clamp(&self, value: f64) -> f64 {
        let floored = value.max(0.0);
        if self.duration > 0.0 {
            floored.min(self.duration)
        } else {
            floored
        }
    }
}

pub struct BrowserMediaParser;

impl BrowserMediaParser {
    const SUFFIXES: &'static [&'static str] = &[
        " - YouTube Music",
        " - YouTube",
        " | SoundCloud",
        " — YouTube",
        " – YouTube",
        " - Listen on SoundCloud",
        " - Web Player",
    ];

    const NOISE_MARKERS: &'static [&'static str] = &[
        "(official music video)",
        "[official music video]",
        "(official video)",
        "[official video]",
        "(official audio)",
        "[official audio]",
        "(official lyric video)",
        "(lyric video)",
        "[lyric video]",
        "(lyrics video)",
        "(lyrics)",
        "[lyrics]",
        "(visualizer)",
        "(hd)",
        "(4k)",
        "[4k]",
    ];

    pub fn parse(raw_title: &str, url: Option<&str>) -> Option<(String, String)> {
        let mut cleaned = raw_title.trim().to_string();
        if cleaned.is_empty() {
            return None;
        }
        if cleaned.starts_with('(') {
            if let Some(close) = cleaned.find(')') {
                let digits = &cleaned[1..close];
                if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
                    cleaned = cleaned[close + 1..].trim_start().to_string();
                }
            }
        }
        let is_music_site = match url {
            Some(u) => {
                let ul = u.to_lowercase();
                ul.contains("youtube.com")
                    || ul.contains("music.youtube.com")
                    || ul.contains("soundcloud.com")
                    || ul.contains("music.apple.com")
                    || ul.contains("open.spotify.com")
            }
            None => cleaned.contains(" - YouTube") || cleaned.contains("YouTube Music"),
        };
        if !is_music_site {
            return None;
        }
        for suffix in Self::SUFFIXES {
            if let Some(stripped) = cleaned.strip_suffix(suffix) {
                cleaned = stripped.trim().to_string();
            }
        }
        let low = cleaned.to_lowercase();
        if cleaned.is_empty() || low == "youtube" || low == "youtube music" || low == "home" {
            return None;
        }
        for marker in Self::NOISE_MARKERS {
            let lower = cleaned.to_lowercase();
            if let Some(pos) = lower.find(marker) {
                let end = pos + marker.len();
                let before = cleaned[..pos].trim_end();
                let after = cleaned[end..].trim_start();
                cleaned = if after.is_empty() {
                    before.to_string()
                } else {
                    format!("{before} {after}")
                };
            }
        }
        if let Some(pipe) = cleaned.find(" | ") {
            cleaned = cleaned[..pipe].trim().to_string();
        }
        let cleaned = cleaned.trim().to_string();
        if cleaned.is_empty() {
            return None;
        }
        for sep in [" - ", " – ", " — "] {
            if let Some((artist, rest)) = cleaned.split_once(sep) {
                let a = artist.trim();
                let t = rest.trim();
                if !a.is_empty() && !t.is_empty() {
                    return Some((a.to_string(), t.to_string()));
                }
            }
        }
        Some((String::new(), cleaned))
    }
}

pub fn select_candidate<'a>(
    candidates: &'a [PlaybackSnapshot],
    preferred_choice: PlayerChoice,
    preferred_player: Option<PlayerChoice>,
    previous_player: Option<PlayerChoice>,
) -> Option<&'a PlaybackSnapshot> {
    let filtered: Vec<&PlaybackSnapshot> = candidates
        .iter()
        .filter(|s| {
            !s.title.trim().is_empty()
                && (preferred_choice == PlayerChoice::Automatic || s.player == preferred_choice)
        })
        .collect();
    if filtered.is_empty() {
        return None;
    }
    if let Some(pref) = preferred_player {
        if let Some(hit) = filtered.iter().find(|s| s.player == pref && s.is_playing) {
            return Some(*hit);
        }
    }
    if let Some(hit) = filtered.iter().find(|s| s.is_playing) {
        return Some(*hit);
    }
    if let Some(pref) = preferred_player {
        if let Some(hit) = filtered.iter().find(|s| s.player == pref) {
            return Some(*hit);
        }
    }
    if let Some(prev) = previous_player {
        if let Some(hit) = filtered.iter().find(|s| s.player == prev) {
            return Some(*hit);
        }
    }
    filtered.first().copied()
}
