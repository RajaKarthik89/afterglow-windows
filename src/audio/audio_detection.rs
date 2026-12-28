use std::sync::{Arc, Mutex};

use crate::audio::audio_analysis::AudioAnalysisFrame;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AudioCaptureBackend {
    WasapiLoopback,
    WasapiProcessLoopback,
    Off,
}

impl AudioCaptureBackend {
    pub const ALL: [Self; 3] = [Self::WasapiProcessLoopback, Self::WasapiLoopback, Self::Off];

    pub fn label(self) -> &'static str {
        match self {
            Self::WasapiProcessLoopback => "WASAPI Process Loopback",
            Self::WasapiLoopback => "WASAPI System Loopback",
            Self::Off => "Metadata Only",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AudioMonitoringMode {
    Automatic,
    SpecificApp,
    SystemWide,
}

impl AudioMonitoringMode {
    pub const ALL: [Self; 3] = [Self::Automatic, Self::SpecificApp, Self::SystemWide];

    pub fn label(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::SpecificApp => "Specific App",
            Self::SystemWide => "System Audio",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetectedAudioSource {
    pub pid: u32,
    pub app_id: Option<String>,
    pub name: String,
    pub is_playing_audio: bool,
    pub supports_direct_metadata: bool,
}

impl DetectedAudioSource {
    pub fn id(&self) -> String {
        format!("{}:{}", self.app_id.as_deref().unwrap_or("pid"), self.pid)
    }
}

#[derive(Clone, Default)]
pub struct AudioFrameMailbox {
    inner: Arc<Mutex<AudioAnalysisFrame>>,
}

impl AudioFrameMailbox {
    pub fn write(&self, frame: AudioAnalysisFrame) {
        if let Ok(mut g) = self.inner.lock() {
            *g = frame;
        }
    }

    pub fn read(&self) -> AudioAnalysisFrame {
        self.inner
            .lock()
            .map(|g| g.clone())
            .unwrap_or_else(|_| AudioAnalysisFrame::silent())
    }
}
