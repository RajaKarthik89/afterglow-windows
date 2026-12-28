use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_ENTRIES: usize = 240;

#[derive(Default)]
pub struct DiagnosticsLog {
    entries: Mutex<VecDeque<String>>,
}

impl DiagnosticsLog {
    pub fn shared() -> &'static Self {
        static INSTANCE: OnceLock<DiagnosticsLog> = OnceLock::new();
        INSTANCE.get_or_init(Self::default)
    }

    pub fn record(&self, message: impl AsRef<str>) {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_millis())
            .unwrap_or(0);
        let h = (secs / 3600) % 24;
        let m = (secs / 60) % 60;
        let s = secs % 60;
        let line = format!("[{h:02}:{m:02}:{s:02}.{millis:03}] {}", message.as_ref());
        if let Ok(mut guard) = self.entries.lock() {
            if guard.len() >= MAX_LOG_ENTRIES {
                guard.pop_front();
            }
            guard.push_back(line.clone());
        }
        eprintln!("AfterglowLyrics: {line}");
    }

    pub fn entries(&self) -> Vec<String> {
        self.entries
            .lock()
            .map(|g| g.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn clear(&self) {
        if let Ok(mut g) = self.entries.lock() {
            g.clear();
        }
    }
}

pub fn install_panic_hook(log_dir: PathBuf) {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = fs::create_dir_all(&log_dir);
        let crash_path = log_dir.join(format!("crash_{stamp}.log"));
        let report = format!(
            "Afterglow crash report ({stamp})\n{info}\nBacktrace:\n{}\n",
            std::backtrace::Backtrace::capture()
        );
        let _ = fs::write(crash_path, report);
        DiagnosticsLog::shared().record(format!("PANIC: {info}"));
        prev(info);
    }));
}

#[cfg(feature = "desktop")]
pub fn init_tracing() {
    use tracing_subscriber::EnvFilter;
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}
