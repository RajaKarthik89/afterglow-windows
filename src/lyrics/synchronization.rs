use crate::lyrics::models::{LyricDocument, LyricLine, LyricTiming};
use crate::media::metadata::{PlaybackClock, PlaybackSnapshot};

#[derive(Clone, Debug, Default)]
pub struct LyricsSynchronizer {
    pub clock: PlaybackClock,
    pub audio_output_latency: f64,
    pub auto_bluetooth_delay: bool,
}

impl LyricsSynchronizer {
    pub fn sync_snapshot(&mut self, snapshot: &PlaybackSnapshot, uptime: f64) {
        self.clock.sync(
            snapshot.position,
            snapshot.duration,
            snapshot.is_playing,
            uptime,
            &snapshot.identity(),
        );
    }

    pub fn apply_seek(&mut self, position: f64, uptime: f64) {
        self.clock.handle_seek(position, uptime);
    }

    pub fn handle_system_wake(&mut self, uptime: f64) {
        self.clock.handle_system_wake(uptime);
    }

    pub fn reset(&mut self, uptime: f64) {
        self.clock.reset(None, 0.0, 0.0, false, uptime);
    }

    pub fn refresh_latency(&mut self, is_bluetooth: bool) {
        self.audio_output_latency = if self.auto_bluetooth_delay && is_bluetooth {
            0.20
        } else {
            0.0
        };
    }

    pub fn position_at(&self, uptime: f64, per_track_offset: f64) -> f64 {
        self.clock
            .position_at(uptime, per_track_offset, self.audio_output_latency)
    }

    pub fn active_line<'a>(
        &self,
        document: &'a LyricDocument,
        uptime: f64,
        per_track_offset: f64,
    ) -> Option<(usize, &'a LyricLine)> {
        if document.timing == LyricTiming::Plain {
            return None;
        }
        document.line_at(self.position_at(uptime, per_track_offset))
    }

    pub fn timing_precision_label(
        snapshot: Option<&PlaybackSnapshot>,
        uses_sample_preview: bool,
    ) -> String {
        if uses_sample_preview {
            return "Sample preview clock · 60 FPS".to_string();
        }
        let Some(snap) = snapshot else {
            return "Manual clock".to_string();
        };
        let bpm_suffix = snap
            .track_bpm
            .filter(|&b| (40.0..=220.0).contains(&b))
            .map(|b| format!(" · {:.0} BPM", b.round()))
            .unwrap_or_default();
        format!("{} GSMTC · interpolated (~50ms){bpm_suffix}", snap.player.label())
    }
}
