use std::path::PathBuf;

use crate::app::state::AppPreferences;
use crate::lyrics::models::LyricDocument;

pub const CREDENTIAL_SERVICE: &str = "AfterglowWindows";
pub const KEY_MUSIXMATCH: &str = "musixmatch.apiKey";
pub const KEY_CIDER: &str = "cider.appToken";

pub fn app_data_dir() -> PathBuf {
    #[cfg(feature = "desktop")]
    {
        if let Some(dir) = dirs::config_dir() {
            return dir.join("Afterglow");
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("Afterglow");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".afterglow");
    }
    PathBuf::from(".afterglow")
}

pub fn settings_path() -> PathBuf {
    app_data_dir().join("settings.json")
}

pub fn imported_lyrics_path() -> PathBuf {
    app_data_dir().join("lyrics.json")
}

pub fn lyrics_cache_path() -> PathBuf {
    app_data_dir().join("lyrics_cache_v2.json")
}

#[cfg(feature = "desktop")]
pub fn atomic_write_bytes(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

#[cfg(feature = "desktop")]
pub fn load_preferences() -> AppPreferences {
    let path = settings_path();
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return AppPreferences::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

#[cfg(feature = "desktop")]
pub fn save_preferences(prefs: &AppPreferences) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(prefs).map_err(|e| format!("Serialize prefs: {e}"))?;
    atomic_write_bytes(&settings_path(), &bytes).map_err(|e| format!("Write prefs: {e}"))
}

#[cfg(feature = "desktop")]
pub fn load_imported_lyrics() -> Vec<LyricDocument> {
    let Ok(raw) = std::fs::read_to_string(imported_lyrics_path()) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

#[cfg(feature = "desktop")]
pub fn save_imported_lyrics(docs: &[LyricDocument]) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(docs).map_err(|e| format!("Serialize lyrics: {e}"))?;
    atomic_write_bytes(&imported_lyrics_path(), &bytes).map_err(|e| format!("Write lyrics: {e}"))
}

#[cfg(not(feature = "desktop"))]
pub fn load_preferences() -> AppPreferences {
    AppPreferences::default()
}

#[cfg(not(feature = "desktop"))]
pub fn save_preferences(_prefs: &AppPreferences) -> Result<(), String> {
    Ok(())
}

#[cfg(not(feature = "desktop"))]
pub fn load_imported_lyrics() -> Vec<LyricDocument> {
    Vec::new()
}

#[cfg(not(feature = "desktop"))]
pub fn save_imported_lyrics(_docs: &[LyricDocument]) -> Result<(), String> {
    Ok(())
}

pub struct CredentialStore;

impl CredentialStore {
    pub fn read(account: &str) -> Option<String> {
        #[cfg(windows)]
        {
            return win_cred::read_secret(&format!("{CREDENTIAL_SERVICE}:{account}"));
        }
        #[cfg(not(windows))]
        {
            let _ = account;
            None
        }
    }

    pub fn write(account: &str, secret: &str) -> Result<(), String> {
        #[cfg(windows)]
        {
            return win_cred::write_secret(&format!("{CREDENTIAL_SERVICE}:{account}"), secret);
        }
        #[cfg(not(windows))]
        {
            let _ = (account, secret);
            Err("Windows Credential Manager is only available on Windows".to_string())
        }
    }

    pub fn delete(account: &str) -> Result<(), String> {
        #[cfg(windows)]
        {
            return win_cred::delete_secret(&format!("{CREDENTIAL_SERVICE}:{account}"));
        }
        #[cfg(not(windows))]
        {
            let _ = account;
            Ok(())
        }
    }
}

#[cfg(windows)]
mod win_cred {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PWSTR;
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::Security::Credentials::{
        CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
        CRED_TYPE_GENERIC,
    };

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    pub fn read_secret(target: &str) -> Option<String> {
        let wide = to_wide(target);
        let mut ptr: *mut CREDENTIALW = std::ptr::null_mut();
        unsafe {
            CredReadW(
                windows::core::PCWSTR(wide.as_ptr()),
                CRED_TYPE_GENERIC,
                0,
                &mut ptr,
            )
            .ok()?;
            if ptr.is_null() {
                return None;
            }
            let cred = &*ptr;
            let len = cred.CredentialBlobSize as usize;
            let slice = if len > 0 && !cred.CredentialBlob.is_null() {
                std::slice::from_raw_parts(cred.CredentialBlob, len)
            } else {
                &[]
            };
            let out = String::from_utf8(slice.to_vec()).ok().filter(|s| !s.is_empty());
            CredFree(ptr.cast());
            out
        }
    }

    pub fn write_secret(target: &str, secret: &str) -> Result<(), String> {
        let mut wide = to_wide(target);
        let mut user = to_wide("Afterglow");
        let bytes = secret.as_bytes();
        let cred = CREDENTIALW {
            Flags: 0,
            Type: CRED_TYPE_GENERIC,
            TargetName: PWSTR(wide.as_mut_ptr()),
            Comment: PWSTR::null(),
            LastWritten: FILETIME::default(),
            CredentialBlobSize: bytes.len() as u32,
            CredentialBlob: bytes.as_ptr() as *mut u8,
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            AttributeCount: 0,
            Attributes: std::ptr::null_mut(),
            TargetAlias: PWSTR::null(),
            UserName: PWSTR(user.as_mut_ptr()),
        };
        unsafe { CredWriteW(&cred, 0) }.map_err(|e| format!("CredWriteW failed: {e}"))
    }

    pub fn delete_secret(target: &str) -> Result<(), String> {
        let wide = to_wide(target);
        unsafe {
            let _ = CredDeleteW(windows::core::PCWSTR(wide.as_ptr()), CRED_TYPE_GENERIC, 0);
        }
        Ok(())
    }
}
