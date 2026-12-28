use crate::audio::audio_detection::{
    AudioCaptureBackend, AudioFrameMailbox, AudioMonitoringMode, DetectedAudioSource,
};

pub struct WindowsAudioCapture {
    pub backend: AudioCaptureBackend,
    pub mode: AudioMonitoringMode,
    pub selected_pid: Option<u32>,
    pub is_capturing: bool,
    pub status_note: String,
    pub mailbox: AudioFrameMailbox,
    #[cfg(windows)]
    stop_flag: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    #[cfg(windows)]
    worker: Option<std::thread::JoinHandle<()>>,
}

impl Default for WindowsAudioCapture {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowsAudioCapture {
    pub fn new() -> Self {
        Self {
            backend: AudioCaptureBackend::WasapiLoopback,
            mode: AudioMonitoringMode::Automatic,
            selected_pid: None,
            is_capturing: false,
            status_note: if cfg!(windows) {
                "WASAPI audio detection ready".to_string()
            } else {
                "WASAPI capture unavailable on non-Windows host".to_string()
            },
            mailbox: AudioFrameMailbox::default(),
            #[cfg(windows)]
            stop_flag: None,
            #[cfg(windows)]
            worker: None,
        }
    }

    pub fn enumerate_sources(&self) -> Vec<DetectedAudioSource> {
        #[cfg(windows)]
        {
            return win_impl::list_audio_sessions();
        }
        #[cfg(not(windows))]
        {
            Vec::new()
        }
    }

    pub fn is_bluetooth_output() -> bool {
        #[cfg(windows)]
        {
            return win_impl::is_default_output_bluetooth();
        }
        #[cfg(not(windows))]
        {
            false
        }
    }

    pub fn start(&mut self) {
        self.stop();
        if self.backend == AudioCaptureBackend::Off {
            self.status_note = "Metadata only (local audio capture disabled)".to_string();
            return;
        }
        #[cfg(windows)]
        {
            let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let thread_flag = flag.clone();
            let mailbox = self.mailbox.clone();
            let mode = self.mode;
            let pid = self.selected_pid;
            let backend = self.backend;
            let handle = std::thread::Builder::new()
                .name("afterglow-wasapi-loopback".to_string())
                .spawn(move || {
                    if let Err(err) = win_impl::run_loopback_capture(mailbox, thread_flag, backend, mode, pid) {
                        crate::utils::logging::DiagnosticsLog::shared()
                            .record(format!("WASAPI capture ended: {err}"));
                    }
                });
            match handle {
                Ok(h) => {
                    self.stop_flag = Some(flag);
                    self.worker = Some(h);
                    self.is_capturing = true;
                    self.status_note = format!("{} active (local FFT, zero recording)", self.backend.label());
                }
                Err(err) => {
                    self.status_note = format!("Failed to launch audio thread: {err}");
                }
            }
        }
        #[cfg(not(windows))]
        {
            self.status_note = "WASAPI loopback capture requires Windows 10/11".to_string();
        }
    }

    pub fn stop(&mut self) {
        #[cfg(windows)]
        {
            if let Some(flag) = self.stop_flag.take() {
                flag.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            if let Some(worker) = self.worker.take() {
                let _ = worker.join();
            }
        }
        self.is_capturing = false;
        self.mailbox
            .write(crate::audio::audio_analysis::AudioAnalysisFrame::silent());
    }
}

impl Drop for WindowsAudioCapture {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(windows)]
mod win_impl {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use windows::core::Interface;
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Media::Audio::{
        eConsole, eRender, AudioSessionStateActive, IAudioCaptureClient, IAudioClient,
        IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator, MMDeviceEnumerator,
        AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX,
    };
    use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_MULTITHREADED,
    };

    use crate::audio::audio_analysis::AudioSpectrumAnalyzer;
    use crate::audio::audio_detection::{
        AudioCaptureBackend, AudioFrameMailbox, AudioMonitoringMode, DetectedAudioSource,
    };

    pub fn is_default_output_bluetooth() -> bool {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            let should_uninit = hr.is_ok();
            let result = (|| -> windows::core::Result<bool> {
                let enumerator: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
                let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
                let store = device.OpenPropertyStore(windows::Win32::System::Com::STGM_READ)?;
                let val = store.GetValue(&PKEY_Device_FriendlyName)?;
                let name_ptr = PropVariantToStringAlloc(&val)?;
                let name = name_ptr.to_string().unwrap_or_default().to_lowercase();
                CoTaskMemFree(Some(name_ptr.0.cast()));
                Ok(name.contains("bluetooth")
                    || name.contains("airpods")
                    || name.contains("buds")
                    || name.contains("wf-1000")
                    || name.contains("wh-1000")
                    || name.contains("bose")
                    || name.contains("hands-free"))
            })()
            .unwrap_or(false);
            if should_uninit {
                CoUninitialize();
            }
            result
        }
    }

    pub fn list_audio_sessions() -> Vec<DetectedAudioSource> {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            let should_uninit = hr.is_ok();
            let mut out = Vec::new();
            let self_pid = std::process::id();
            let _ = (|| -> windows::core::Result<()> {
                let enumerator: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
                let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
                let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
                let sessions = manager.GetSessionEnumerator()?;
                let count = sessions.GetCount()?;
                for idx in 0..count {
                    let ctrl = sessions.GetSession(idx)?;
                    let ctrl2: IAudioSessionControl2 = ctrl.cast()?;
                    let pid = ctrl2.GetProcessId()?;
                    if pid == 0 || pid == self_pid {
                        continue;
                    }
                    let state = ctrl.GetState()?;
                    let display = ctrl.GetDisplayName()?.to_string().unwrap_or_default();
                    let name = if display.is_empty() || display.starts_with('@') {
                        format!("PID {pid}")
                    } else {
                        display
                    };
                    out.push(DetectedAudioSource {
                        pid,
                        app_id: None,
                        name,
                        is_playing_audio: state == AudioSessionStateActive,
                        supports_direct_metadata: false,
                    });
                }
                Ok(())
            })();
            if should_uninit {
                CoUninitialize();
            }
            out.sort_by(|a, b| {
                b.is_playing_audio
                    .cmp(&a.is_playing_audio)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });
            out
        }
    }

    pub fn run_loopback_capture(
        mailbox: AudioFrameMailbox,
        stop_flag: Arc<AtomicBool>,
        _backend: AudioCaptureBackend,
        _mode: AudioMonitoringMode,
        _pid: Option<u32>,
    ) -> windows::core::Result<()> {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            let should_uninit = hr.is_ok();
            let started = Instant::now();
            let res = (|| -> windows::core::Result<()> {
                let enumerator: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
                let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
                let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
                let mix_format_ptr: *mut WAVEFORMATEX = client.GetMixFormat()?;
                let mix_format = *mix_format_ptr;
                let sample_rate = mix_format.nSamplesPerSec as f64;
                let channels = mix_format.nChannels.max(1) as usize;
                let bits = mix_format.wBitsPerSample;

                let buffer_duration_100ns = 1_000_000;
                let init_res = client.Initialize(
                    AUDCLNT_SHAREMODE_SHARED,
                    AUDCLNT_STREAMFLAGS_LOOPBACK,
                    buffer_duration_100ns,
                    0,
                    mix_format_ptr,
                    None,
                );
                CoTaskMemFree(Some(mix_format_ptr.cast()));
                init_res?;

                let capture: IAudioCaptureClient = client.GetService()?;
                client.Start()?;

                let mut analyzer = AudioSpectrumAnalyzer::new(1024);
                let mut mono_buf: Vec<f32> = Vec::with_capacity(2048);

                while !stop_flag.load(Ordering::Relaxed) {
                    let mut packet_frames = capture.GetNextPacketSize()?;
                    if packet_frames == 0 {
                        std::thread::sleep(Duration::from_millis(8));
                        continue;
                    }
                    while packet_frames > 0 && !stop_flag.load(Ordering::Relaxed) {
                        let mut data_ptr: *mut u8 = std::ptr::null_mut();
                        let mut num_frames = 0u32;
                        let mut flags = 0u32;
                        capture.GetBuffer(&mut data_ptr, &mut num_frames, &mut flags, None, None)?;
                        let frames = num_frames as usize;
                        mono_buf.clear();
                        if !data_ptr.is_null() && frames > 0 {
                            if bits == 32 {
                                let floats = std::slice::from_raw_parts(
                                    data_ptr.cast::<f32>(),
                                    frames * channels,
                                );
                                for f in 0..frames.min(1024) {
                                    let mut sum = 0.0_f32;
                                    for c in 0..channels {
                                        sum += floats[f * channels + c];
                                    }
                                    mono_buf.push(sum / channels as f32);
                                }
                            } else if bits == 16 {
                                let pcm = std::slice::from_raw_parts(
                                    data_ptr.cast::<i16>(),
                                    frames * channels,
                                );
                                for f in 0..frames.min(1024) {
                                    let mut sum = 0.0_f32;
                                    for c in 0..channels {
                                        sum += pcm[f * channels + c] as f32 / 32768.0;
                                    }
                                    mono_buf.push(sum / channels as f32);
                                }
                            }
                        }
                        capture.ReleaseBuffer(num_frames)?;
                        if !mono_buf.is_empty() {
                            let now = started.elapsed().as_secs_f64();
                            mailbox.write(analyzer.analyze(&mono_buf, sample_rate, now));
                        }
                        packet_frames = capture.GetNextPacketSize()?;
                    }
                }
                let _ = client.Stop();
                Ok(())
            })();
            if should_uninit {
                CoUninitialize();
            }
            res
        }
    }
}
