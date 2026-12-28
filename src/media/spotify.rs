use crate::media::metadata::PlaybackSnapshot;

pub fn normalize_spotify_snapshot(snapshot: &mut PlaybackSnapshot) {
    snapshot.title = snapshot.title.trim().to_string();
    snapshot.artist = snapshot.artist.trim().to_string();
    snapshot.album = snapshot.album.trim().to_string();
    if snapshot.track_identifier.is_none() && !snapshot.title.is_empty() {
        snapshot.track_identifier = Some(format!("spotify:{}", snapshot.identity()));
    }
}

pub fn spotify_capabilities() -> &'static [&'static str] {
    &[
        "Track title, artist, album & playback state: Supported via Windows GSMTC",
        "Album artwork thumbnail: Supported via GSMTC stream (may be cropped to square)",
        "Playback position & duration: Supported via GSMTC timeline (interpolated via PlaybackClock)",
        "Transport controls (play/pause, next, prev, seek): Supported when Spotify exposes session controls",
        "Lyrics text: Not exposed by Spotify Desktop; retrieved via local library, LRCLIB, Lyrics.ovh, or BYO APIs",
    ]
}
