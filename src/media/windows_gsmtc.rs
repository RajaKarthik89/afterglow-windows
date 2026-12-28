use crate::media::apple_music::normalize_apple_music_snapshot;
use crate::media::media_detection::{MediaBackend, MediaPollResult};
use crate::media::metadata::{MediaSessionState, PlayerChoice};
use crate::media::spotify::normalize_spotify_snapshot;

pub struct WindowsGsmtcBackend;

impl WindowsGsmtcBackend {
    pub fn new() -> Self {
        Self
    }
}

impl Default for WindowsGsmtcBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl MediaBackend for WindowsGsmtcBackend {
    fn poll_sessions(&mut self, choice: PlayerChoice, previous: Option<PlayerChoice>) -> MediaPollResult {
        #[cfg(windows)]
        {
            return gsmtc_win::poll(choice, previous);
        }
        #[cfg(not(windows))]
        {
            let _ = (choice, previous, normalize_apple_music_snapshot, normalize_spotify_snapshot);
            MediaPollResult {
                snapshot: None,
                spotify_state: MediaSessionState::NotSupported,
                music_state: MediaSessionState::NotSupported,
                active_sessions_count: 0,
                error_note: Some("Windows GSMTC media sessions require Windows 10/11".to_string()),
            }
        }
    }

    fn toggle_play_pause(&self, target: PlayerChoice) {
        #[cfg(windows)]
        gsmtc_win::send_transport(target, gsmtc_win::TransportOp::TogglePlayPause);
        #[cfg(not(windows))]
        let _ = target;
    }

    fn next_track(&self, target: PlayerChoice) {
        #[cfg(windows)]
        gsmtc_win::send_transport(target, gsmtc_win::TransportOp::Next);
        #[cfg(not(windows))]
        let _ = target;
    }

    fn previous_track(&self, target: PlayerChoice) {
        #[cfg(windows)]
        gsmtc_win::send_transport(target, gsmtc_win::TransportOp::Previous);
        #[cfg(not(windows))]
        let _ = target;
    }

    fn seek(&self, target: PlayerChoice, position_seconds: f64) {
        #[cfg(windows)]
        gsmtc_win::send_transport(target, gsmtc_win::TransportOp::Seek(position_seconds));
        #[cfg(not(windows))]
        let _ = (target, position_seconds);
    }
}

#[cfg(windows)]
mod gsmtc_win {
    use std::time::{SystemTime, UNIX_EPOCH};

    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSession,
        GlobalSystemMediaTransportControlsSessionManager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus,
    };
    use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};

    use crate::media::apple_music::normalize_apple_music_snapshot;
    use crate::media::media_detection::MediaPollResult;
    use crate::media::metadata::{
        select_candidate, BrowserMediaParser, MediaSessionState, PlaybackSnapshot, PlayerChoice,
    };
    use crate::media::spotify::normalize_spotify_snapshot;

    pub enum TransportOp {
        TogglePlayPause,
        Next,
        Previous,
        Seek(f64),
    }

    fn monotonic_secs() -> f64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0)
    }

    pub fn poll(choice: PlayerChoice, previous: Option<PlayerChoice>) -> MediaPollResult {
        let manager = match GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
            .and_then(|op| op.get())
        {
            Ok(m) => m,
            Err(err) => {
                return MediaPollResult {
                    snapshot: None,
                    spotify_state: MediaSessionState::Error(err.to_string()),
                    music_state: MediaSessionState::Error(err.to_string()),
                    active_sessions_count: 0,
                    error_note: Some(format!("GSMTC unavailable: {err}")),
                };
            }
        };

        let sessions = match manager.GetSessions() {
            Ok(list) => list,
            Err(err) => {
                return MediaPollResult {
                    snapshot: None,
                    spotify_state: MediaSessionState::Error(err.to_string()),
                    music_state: MediaSessionState::Error(err.to_string()),
                    active_sessions_count: 0,
                    error_note: Some(format!("GSMTC session read failed: {err}")),
                };
            }
        };

        let count = sessions.Size().unwrap_or(0) as usize;
        let mut spotify_state = MediaSessionState::NotRunning;
        let mut music_state = MediaSessionState::NotRunning;
        let mut snapshots = Vec::new();
        let now = monotonic_secs();

        for i in 0..count {
            let Ok(session) = sessions.GetAt(i as u32) else {
                continue;
            };
            let app_id = session
                .SourceAppUserModelId()
                .map(|s| s.to_string())
                .unwrap_or_default();
            let player = PlayerChoice::from_source_app_id(&app_id);
            if player == PlayerChoice::Spotify {
                spotify_state = MediaSessionState::Connected;
            }
            if player == PlayerChoice::Music {
                music_state = MediaSessionState::Connected;
            }

            if let Some(mut snap) = read_session(&session, &app_id, player, now) {
                match player {
                    PlayerChoice::Spotify => normalize_spotify_snapshot(&mut snap),
                    PlayerChoice::Music => normalize_apple_music_snapshot(&mut snap),
                    PlayerChoice::Other => {
                        if snap.artist.is_empty() {
                            if let Some((a, t)) = BrowserMediaParser::parse(&snap.title, None) {
                                snap.artist = a;
                                snap.title = t;
                            }
                        }
                    }
                    PlayerChoice::Automatic => {}
                }
                snapshots.push(snap);
            }
        }

        let current_player = manager
            .GetCurrentSession()
            .ok()
            .and_then(|s| s.SourceAppUserModelId().ok())
            .map(|id| PlayerChoice::from_source_app_id(&id.to_string()));

        let selected = select_candidate(&snapshots, choice, current_player, previous).cloned();
        let error_note = if selected.is_none() && count == 0 {
            Some("No active Windows media session detected".to_string())
        } else {
            None
        };

        MediaPollResult {
            snapshot: selected,
            spotify_state,
            music_state,
            active_sessions_count: count,
            error_note,
        }
    }

    fn read_session(
        session: &GlobalSystemMediaTransportControlsSession,
        app_id: &str,
        player: PlayerChoice,
        now: f64,
    ) -> Option<PlaybackSnapshot> {
        let props = session.TryGetMediaPropertiesAsync().ok()?.get().ok()?;
        let title = props.Title().map(|s| s.to_string()).unwrap_or_default();
        if title.trim().is_empty() {
            return None;
        }
        let artist = props.Artist().map(|s| s.to_string()).unwrap_or_default();
        let album = props.AlbumTitle().map(|s| s.to_string()).unwrap_or_default();
        let mut genre_opt = None;
        if let Ok(genres) = props.Genres() {
            if let Ok(first) = genres.GetAt(0) {
                let g = first.to_string();
                if !g.is_empty() {
                    genre_opt = Some(g);
                }
            }
        }

        let info = session.GetPlaybackInfo().ok();
        let is_playing = info
            .and_then(|i| i.PlaybackStatus().ok())
            .map(|s| s == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
            .unwrap_or(false);

        let timeline = session.GetTimelineProperties().ok();
        let (position, duration) = if let Some(tl) = timeline {
            let start = tl.StartTime().map(|d| d.Duration).unwrap_or(0);
            let end = tl.EndTime().map(|d| d.Duration).unwrap_or(0);
            let pos = tl.Position().map(|d| d.Duration).unwrap_or(0);
            let pos_sec = ((pos - start).max(0) as f64) / 10_000_000.0;
            let dur_sec = ((end - start).max(0) as f64) / 10_000_000.0;
            (pos_sec, dur_sec)
        } else {
            (0.0, 0.0)
        };

        let artwork_bytes = props
            .Thumbnail()
            .ok()
            .and_then(|thumb| read_thumbnail_bytes(&thumb));

        Some(PlaybackSnapshot {
            player,
            source_app_id: Some(app_id.to_string()),
            title,
            artist,
            album,
            position,
            duration,
            is_playing,
            track_identifier: Some(format!("gsmtc:{app_id}:{artist}|{title}")),
            isrc: None,
            artwork_url: None,
            artwork_bytes,
            track_bpm: None,
            track_genre: genre_opt,
            track_year: None,
            local_file_path: None,
            updated_at: now,
        })
    }

    fn read_thumbnail_bytes(thumb: &IRandomAccessStreamReference) -> Option<Vec<u8>> {
        let stream = thumb.OpenReadAsync().ok()?.get().ok()?;
        let size = stream.Size().ok()?;
        if size == 0 || size > 12_000_000 {
            return None;
        }
        let reader = DataReader::CreateDataReader(&stream).ok()?;
        let loaded = reader.LoadAsync(size as u32).ok()?.get().ok()?;
        let mut buf = vec![0u8; loaded as usize];
        reader.ReadBytes(&mut buf).ok()?;
        Some(buf)
    }

    pub fn send_transport(target: PlayerChoice, op: TransportOp) {
        let Ok(manager) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
            .and_then(|a| a.get())
        else {
            return;
        };
        let Ok(sessions) = manager.GetSessions() else {
            return;
        };
        let count = sessions.Size().unwrap_or(0);
        let mut chosen: Option<GlobalSystemMediaTransportControlsSession> = None;
        for i in 0..count {
            if let Ok(s) = sessions.GetAt(i) {
                let id = s
                    .SourceAppUserModelId()
                    .map(|x| x.to_string())
                    .unwrap_or_default();
                let p = PlayerChoice::from_source_app_id(&id);
                if target == PlayerChoice::Automatic || p == target {
                    chosen = Some(s);
                    break;
                }
            }
        }
        let Some(session) = chosen.or_else(|| manager.GetCurrentSession().ok()) else {
            return;
        };
        match op {
            TransportOp::TogglePlayPause => {
                let _ = session.TryTogglePlayPauseAsync();
            }
            TransportOp::Next => {
                let _ = session.TrySkipNextAsync();
            }
            TransportOp::Previous => {
                let _ = session.TrySkipPreviousAsync();
            }
            TransportOp::Seek(seconds) => {
                let ticks = (seconds.max(0.0) * 10_000_000.0).round() as i64;
                let _ = session.TryChangePlaybackPositionAsync(ticks);
            }
        }
    }
}
