use std::fs;
use std::path::PathBuf;

/// Uygulamanin yanindaki klasor (portable kok):
/// - release: `<exe_dir>`
/// - debug/dev: `<cwd>`
fn base_dir() -> PathBuf {
    if cfg!(debug_assertions) {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    } else {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."))
    }
}

/// Portable veri klasoru: `<base>/data`. `REPOFUSION_DATA_DIR` testler ve canli deneme icin
/// baska bir klasore yonlendirir.
pub fn data_dir() -> PathBuf {
    let dir = std::env::var_os("REPOFUSION_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| base_dir().join("data"));
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Kullanicinin gorecegi PRD ciktilari: `<base>/exports` (veri klasorunun kardesi).
pub fn exports_dir() -> PathBuf {
    let data = data_dir();
    let dir = data
        .parent()
        .map(|p| p.join("exports"))
        .unwrap_or_else(|| data.join("exports"));
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn db_path() -> PathBuf {
    data_dir().join("repofusion.db")
}

pub fn secrets_path() -> PathBuf {
    data_dir().join("secrets.bin")
}

pub fn models_cache_path(provider_id: &str) -> PathBuf {
    let safe: String = provider_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    data_dir().join(format!("models-{}.json", safe))
}
