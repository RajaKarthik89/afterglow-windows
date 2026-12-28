use crate::media::metadata::PlaybackSnapshot;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowsAppleMusicCapabilities {
    pub exposes_gsmtc_metadata: bool,
    pub exposes_artwork_thumbnail: bool,
    pub exposes_timeline: bool,
    pub exposes_lyrics_text: bool,
    pub exposes_bpm_or_local_path: bool,
    pub supports_musickit_native: bool,
}

impl WindowsAppleMusicCapabilities {
    pub const WINDOWS_CURRENT: Self = Self {
        exposes_gsmtc_metadata: true,
        exposes_artwork_thumbnail: true,
        exposes_timeline: true,
        exposes_lyrics_text: false,
        exposes_bpm_or_local_path: false,
        supports_musickit_native: false,
    };

    pub fn summary_lines(&self) -> &'static [&'static str] {
        &[
            "Apple Music for Windows metadata / artwork / playback state: Supported via Windows GSMTC",
            "Playback position & transport controls: Supported via GSMTC timeline (interpolated via PlaybackClock)",
            "Apple MusicKit framework: Apple-platform-only (not available on Windows)",
            "Lyrics text, timestamps, BPM & local file paths: Not exposed by Apple Music for Windows GSMTC; Afterglow uses local sidecars, LRCLIB, Lyrics.ovh, or BYO APIs (Musixmatch/Cider)",
        ]
    }
}

pub fn normalize_apple_music_snapshot(snapshot: &mut PlaybackSnapshot) {
    snapshot.title = snapshot.title.trim().to_string();
    snapshot.artist = snapshot.artist.trim().to_string();
    snapshot.album = snapshot.album.trim().to_string();
    if let Some((artist_part, album_part)) = snapshot.artist.split_once(" — ").map(|(a, b)| (a.trim().to_string(), b.trim().to_string())) {
        if snapshot.album.is_empty() {
            snapshot.artist = artist_part;
            snapshot.album = album_part;
        }
    }
}
