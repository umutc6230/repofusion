use std::fs;
use std::path::PathBuf;

/// Portable data directory:
/// - In release/portable builds: `<exe_dir>/data`
/// - In debug/dev builds: `<cwd>/data` (project root)
pub fn data_dir() -> PathBuf {
    let base = if cfg!(debug_assertions) {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    } else {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."))
    };

    let dir = base.join("data");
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
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    data_dir().join(format!("models-{}.json", safe))
}
