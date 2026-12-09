use crate::paths::secrets_path;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct SecretStore {
    keys: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyStatus {
    pub has_key: bool,
    pub masked: Option<String>,
    pub source: String, // "stored" | "env" | "none"
    /// Kayitli anahtar isletim sistemi korumasiyla mi sifreli (Windows DPAPI). macOS/Linux'ta
    /// portable dosya yalnizca 0600 izinli ve base64'tur; arayuz bunu acikca uyarir.
    pub encrypted: bool,
}

pub fn mask_secret(secret: &str) -> String {
    let trimmed = secret.trim();
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 8 {
        return "****".to_string();
    }
    let prefix: String = chars[..4].iter().collect();
    let suffix: String = chars[chars.len() - 4..].iter().collect();
    format!("{}...{}", prefix, suffix)
}

pub fn clean_env_value(val: &str) -> String {
    val.trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim()
        .to_string()
}

#[cfg(windows)]
fn encrypt_bytes(plain: &[u8]) -> Result<Vec<u8>, String> {
    use std::ptr;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CryptProtectData, CRYPT_INTEGER_BLOB};

    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: plain.len() as u32,
        pbData: plain.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };

    let ok = unsafe {
        CryptProtectData(
            &in_blob,
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            0,
            &mut out_blob,
        )
    };
    if ok == 0 {
        return Err(tl!(
            "DPAPI şifreleme başarısız oldu",
            "DPAPI encryption failed"
        ));
    }
    let result = unsafe {
        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let v = slice.to_vec();
        LocalFree(out_blob.pbData as *mut _);
        v
    };
    Ok(result)
}

#[cfg(windows)]
fn decrypt_bytes(cipher: &[u8]) -> Result<Vec<u8>, String> {
    use std::ptr;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB};

    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: cipher.len() as u32,
        pbData: cipher.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };

    let ok = unsafe {
        CryptUnprotectData(
            &in_blob,
            ptr::null_mut(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            0,
            &mut out_blob,
        )
    };
    if ok == 0 {
        return Err(
            tl!("Anahtar bu bilgisayara bağlı olduğu için çözülemedi; lütfen tekrar girin.", "The key is bound to another computer and could not be decrypted; please enter it again."),
        );
    }
    let result = unsafe {
        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let v = slice.to_vec();
        LocalFree(out_blob.pbData as *mut _);
        v
    };
    Ok(result)
}

#[cfg(not(windows))]
fn encrypt_bytes(plain: &[u8]) -> Result<Vec<u8>, String> {
    // shortcut: macOS/Linux'ta sifreleme yok, yalnizca base64 + 0600 izin. Arayuz uyarir ve
    // ortam degiskeni onerir; gercek koruma icin OS anahtar zinciri (keyring) eklenmeli.
    use base64::Engine;
    Ok(base64::engine::general_purpose::STANDARD
        .encode(plain)
        .into_bytes())
}

#[cfg(not(windows))]
fn decrypt_bytes(cipher: &[u8]) -> Result<Vec<u8>, String> {
    use base64::Engine;
    let s = std::str::from_utf8(cipher)
        .map_err(|_| tl!("Anahtar dosyası okunamadı", "Could not read the key file"))?;
    base64::engine::general_purpose::STANDARD
        .decode(s.trim())
        .map_err(|_| {
            tl!(
                "Anahtar dosyası çözülemedi",
                "Could not decode the key file"
            )
        })
}

/// Okunamayan anahtar dosyasini (baska PC'ye tasinmis DPAPI verisi gibi) yeni kayit ustune
/// yazmadan once yedekler; boylece veri sessizce kaybolmaz.
fn load_store_for_write() -> SecretStore {
    match load_store() {
        Ok(s) => s,
        Err(_) => {
            let path = secrets_path();
            let _ = fs::rename(&path, path.with_extension("bin.unreadable.bak"));
            SecretStore::default()
        }
    }
}

fn load_store() -> Result<SecretStore, String> {
    let path = secrets_path();
    if !path.exists() {
        return Ok(SecretStore::default());
    }
    let raw = fs::read(&path).map_err(|e| {
        tl!(
            "Anahtar dosyası okunamadı: {}",
            "Could not read the key file: {}",
            e
        )
    })?;
    if raw.is_empty() {
        return Ok(SecretStore::default());
    }
    let plain = decrypt_bytes(&raw)?;
    serde_json::from_slice(&plain).map_err(|e| format!("Anahtar verisi bozuk: {}", e))
}

fn save_store(store: &SecretStore) -> Result<(), String> {
    let path = secrets_path();
    let plain = serde_json::to_vec(store)
        .map_err(|e| tl!("Serileştirme hatası: {}", "Serialization error: {}", e))?;
    let cipher = encrypt_bytes(&plain)?;
    let tmp = path.with_extension("bin.tmp");
    fs::write(&tmp, &cipher).map_err(|e| format!("Anahtar yazilamadi: {}", e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
    }
    fs::rename(&tmp, &path).map_err(|e| format!("Anahtar kaydedilemedi: {}", e))?;
    Ok(())
}

pub fn set_secret(key_name: &str, value: &str) -> Result<(), String> {
    let cleaned = value.trim().to_string();
    if cleaned.is_empty() {
        return Err(tl!("Anahtar boş olamaz", "Key cannot be empty"));
    }
    let mut store = load_store_for_write();
    store.keys.insert(key_name.to_string(), cleaned);
    save_store(&store)
}

pub fn delete_secret(key_name: &str) -> Result<(), String> {
    let mut store = load_store_for_write();
    store.keys.remove(key_name);
    save_store(&store)
}

fn env_var_for(key_name: &str) -> Option<&'static str> {
    match key_name {
        "openrouter" => Some("OPENROUTER_API_KEY"),
        "openai" => Some("OPENAI_API_KEY"),
        "gemini" => Some("GEMINI_API_KEY"),
        "deepseek" => Some("DEEPSEEK_API_KEY"),
        "groq" => Some("GROQ_API_KEY"),
        "github" => Some("GITHUB_TOKEN"),
        _ => None,
    }
}

pub fn get_secret_raw(key_name: &str) -> Option<(String, String)> {
    if let Ok(store) = load_store() {
        if let Some(v) = store.keys.get(key_name) {
            if !v.trim().is_empty() {
                return Some((v.clone(), "stored".to_string()));
            }
        }
    }
    if let Some(env_name) = env_var_for(key_name) {
        if let Ok(v) = std::env::var(env_name) {
            let cleaned = clean_env_value(&v);
            if !cleaned.is_empty() {
                return Some((cleaned, "env".to_string()));
            }
        }
    }
    None
}

pub fn get_key_status(key_name: &str) -> KeyStatus {
    match get_secret_raw(key_name) {
        Some((val, source)) => KeyStatus {
            has_key: true,
            masked: Some(mask_secret(&val)),
            source,
            encrypted: cfg!(windows),
        },
        None => KeyStatus {
            has_key: false,
            masked: None,
            source: "none".to_string(),
            encrypted: cfg!(windows),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mask_secret() {
        assert_eq!(mask_secret("sk-or-v1-1234567890abcd"), "sk-o...abcd");
        assert_eq!(mask_secret("short"), "****");
    }

    #[test]
    fn test_clean_env_value() {
        assert_eq!(clean_env_value("  \"sk-or-123\"  "), "sk-or-123");
        assert_eq!(clean_env_value("'ghp_abc'"), "ghp_abc");
    }
}
