#[macro_use]
mod i18n;
mod ai;
mod db;
mod github;
mod license;
mod paths;
mod secrets;

use ai::{AiConfig, AiTestResult, FusionResult, ModelsResponse, ProductIdea};
use chrono::Utc;
use db::{SavedFusion, SavedRepo};
use github::RepoSnapshot;
use license::LicenseWarning;
use secrets::KeyStatus;
use serde::Serialize;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use tauri::{AppHandle, Emitter};
use tokio::sync::Notify;
use uuid::Uuid;

fn cancelled_msg() -> String {
    tl!("Sentez iptal edildi.", "Synthesis cancelled.")
}
static CANCEL_FLAG: AtomicBool = AtomicBool::new(false);
static STARTUP_ERROR: OnceLock<String> = OnceLock::new();

fn cancel_notify() -> &'static Notify {
    static N: OnceLock<Notify> = OnceLock::new();
    N.get_or_init(Notify::new)
}

/// Uzun suren adimi "Iptal" dugmesiyle yarida kesilebilir yapar.
async fn cancellable<T>(fut: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    let notified = cancel_notify().notified();
    tokio::pin!(notified);
    notified.as_mut().enable(); // bayrak kontrolunden once kaydol: arada gelen iptal kaybolmaz
    if CANCEL_FLAG.load(Ordering::SeqCst) {
        return Err(cancelled_msg());
    }
    tokio::select! {
        r = fut => r,
        _ = notified => Err(cancelled_msg()),
    }
}

#[derive(Serialize, Clone)]
struct FusionProgress {
    stage: &'static str, // "github" | "ai" | "done"
    current: usize,
    total: usize,
    label: String,
}

fn emit_progress(
    app: &AppHandle,
    stage: &'static str,
    current: usize,
    total: usize,
    label: String,
) {
    let _ = app.emit(
        "fusion-progress",
        FusionProgress {
            stage,
            current,
            total,
            label,
        },
    );
}

fn load_ai_config() -> Result<AiConfig, String> {
    if let Some(raw) = db::get_setting("ai_config")? {
        if let Ok(cfg) = serde_json::from_str::<AiConfig>(&raw) {
            return Ok(cfg);
        }
    }
    Ok(AiConfig::default())
}

#[tauri::command]
async fn get_ai_config() -> Result<AiConfig, String> {
    load_ai_config()
}

#[tauri::command]
fn set_ui_lang(lang: String) {
    i18n::set_en(lang.starts_with("en"));
}

#[tauri::command]
fn startup_error() -> Option<String> {
    STARTUP_ERROR.get().cloned()
}

#[tauri::command]
async fn save_ai_config(config: AiConfig) -> Result<(), String> {
    if let Some(ref u) = config.custom_base_url {
        if !u.trim().is_empty() {
            ai::validate_base_url(u)?;
        }
    }
    let raw = serde_json::to_string(&config).map_err(|e| e.to_string())?;
    db::set_setting("ai_config", &raw)
}

#[tauri::command]
async fn get_key_status(provider: String) -> Result<KeyStatus, String> {
    Ok(secrets::get_key_status(&provider))
}

#[tauri::command]
async fn set_api_key(provider: String, key: String) -> Result<KeyStatus, String> {
    secrets::set_secret(&provider, &key)?;
    Ok(secrets::get_key_status(&provider))
}

#[tauri::command]
async fn delete_api_key(provider: String) -> Result<KeyStatus, String> {
    secrets::delete_secret(&provider)?;
    Ok(secrets::get_key_status(&provider))
}

#[tauri::command]
async fn fetch_ai_models(config: AiConfig, force_refresh: bool) -> Result<ModelsResponse, String> {
    Ok(ai::fetch_models(&config, force_refresh).await)
}

#[tauri::command]
async fn test_ai_connection(config: AiConfig) -> Result<AiTestResult, String> {
    Ok(ai::test_connection(&config).await)
}

#[tauri::command]
fn cancel_fusion() {
    CANCEL_FLAG.store(true, Ordering::SeqCst);
    cancel_notify().notify_waiters();
}

#[tauri::command]
async fn analyze_and_fuse(
    app: AppHandle,
    urls: Vec<String>,
    collection: Option<String>,
) -> Result<FusionResult, String> {
    CANCEL_FLAG.store(false, Ordering::SeqCst);
    let cleaned: Vec<String> = urls
        .into_iter()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .collect();
    if cleaned.is_empty() {
        return Err("En az bir GitHub repo URL'si girin.".to_string());
    }

    let total = cleaned.len();
    let mut snapshots = Vec::new();
    for (i, url) in cleaned.iter().enumerate() {
        emit_progress(&app, "github", i + 1, total, url.clone());
        let snap = cancellable(github::fetch_repo_snapshot(url)).await?;
        let saved = SavedRepo {
            id: Uuid::new_v4().to_string(),
            full_name: snap.full_name.clone(),
            url: snap.url.clone(),
            description: snap.description.clone(),
            language: snap.language.clone(),
            stars: snap.stars,
            license: snap.license.clone(),
            collection: collection.clone().unwrap_or_else(|| "Genel".to_string()),
            summary_json: serde_json::to_string(&snap).unwrap_or_else(|_| "{}".into()),
            updated_at: Utc::now().to_rfc3339(),
        };
        if let Err(e) = db::upsert_repo(&saved) {
            eprintln!("repo kaydedilemedi: {e}");
        }
        snapshots.push(snap);
    }

    let cfg = load_ai_config()?;
    emit_progress(&app, "ai", total, total, cfg.model_id.clone());
    let result = cancellable(ai::run_fusion(&cfg, snapshots)).await?;

    let fusion_id = Uuid::new_v4().to_string();
    let title = result
        .ideas
        .first()
        .map(|i| i.name.clone())
        .unwrap_or_else(|| "RepoFusion Analizi".to_string());
    emit_progress(&app, "done", total, total, title.clone());
    let saved_fusion = SavedFusion {
        id: fusion_id,
        title,
        repo_names: result.repos.iter().map(|r| r.full_name.clone()).collect(),
        result_json: serde_json::to_string(&result).unwrap_or_else(|_| "{}".into()),
        prd_markdown: String::new(),
        created_at: Utc::now().to_rfc3339(),
    };
    if let Err(e) = db::save_fusion(&saved_fusion) {
        eprintln!("fuzyon kaydedilemedi: {e}");
    }

    Ok(result)
}

#[tauri::command]
async fn generate_prd(
    idea: ProductIdea,
    repos: Vec<RepoSnapshot>,
    license_warnings: Vec<LicenseWarning>,
) -> Result<String, String> {
    let cfg = load_ai_config()?;
    let (md, _cost) = ai::generate_prd_markdown(&cfg, &idea, &repos, &license_warnings).await?;

    let saved_fusion = SavedFusion {
        id: Uuid::new_v4().to_string(),
        title: format!("PRD: {}", idea.name),
        repo_names: repos.iter().map(|r| r.full_name.clone()).collect(),
        result_json: serde_json::to_string(&idea).unwrap_or_else(|_| "{}".into()),
        prd_markdown: md.clone(),
        created_at: Utc::now().to_rfc3339(),
    };
    if let Err(e) = db::save_fusion(&saved_fusion) {
        eprintln!("PRD kaydedilemedi: {e}");
    }

    Ok(md)
}

fn slugify(title: &str) -> String {
    let mut out = String::new();
    for c in title.to_lowercase().chars() {
        let mapped = match c {
            'ç' => 'c',
            'ğ' => 'g',
            'ı' | 'i' => 'i',
            'ö' => 'o',
            'ş' => 's',
            'ü' => 'u',
            c if c.is_ascii_alphanumeric() => c,
            _ => '-',
        };
        if mapped != '-' || !out.ends_with('-') {
            out.push(mapped);
        }
    }
    let s = out.trim_matches('-').chars().take(60).collect::<String>();
    if s.is_empty() {
        "prd".to_string()
    } else {
        s
    }
}

fn unique_path(dir: &Path, stem: &str) -> PathBuf {
    let mut p = dir.join(format!("{stem}.md"));
    let mut n = 2;
    while p.exists() {
        p = dir.join(format!("{stem}-{n}.md"));
        n += 1;
    }
    p
}

/// PRD'yi portable `exports/` klasorune yazar ve tam yolu dondurur.
#[tauri::command]
fn export_prd(title: String, markdown: String) -> Result<String, String> {
    if markdown.trim().is_empty() {
        return Err(tl!(
            "Dışa aktarılacak PRD yok.",
            "There is no PRD to export."
        ));
    }
    let path = unique_path(&paths::exports_dir(), &slugify(&title));
    std::fs::write(&path, markdown).map_err(|e| {
        tl!(
            "PRD dosyası yazılamadı: {e}",
            "Could not write PRD file: {e}"
        )
    })?;
    Ok(path.display().to_string())
}

const ALLOWED_HOSTS: &[&str] = &["github.com", "www.github.com", "x.com", "openrouter.ai"];

enum OpenTarget {
    Url(String),
    Reveal(PathBuf),
}

/// Yalnizca bilinen https adreslerine ve `exports/` icindeki dosyalara izin verir.
fn resolve_open_target(target: &str) -> Result<OpenTarget, String> {
    if let Ok(u) = url::Url::parse(target) {
        if u.scheme() == "https" {
            let host = u.host_str().unwrap_or("");
            return if ALLOWED_HOSTS.contains(&host) {
                Ok(OpenTarget::Url(u.to_string()))
            } else {
                Err(tl!(
                    "Bu adres açılmasına izin verilmiyor: {host}",
                    "Opening this address is not allowed: {host}"
                ))
            };
        }
    }
    let exports = paths::exports_dir().canonicalize().map_err(|e| {
        tl!(
            "exports klasörü bulunamadı: {e}",
            "exports folder not found: {e}"
        )
    })?;
    let p = Path::new(target)
        .canonicalize()
        .map_err(|_| tl!("Dosya bulunamadı.", "File not found."))?;
    if !p.starts_with(&exports) {
        return Err(tl!(
            "Yalnızca exports klasöründeki dosyalar açılabilir.",
            "Only files in the exports folder can be opened."
        ));
    }
    // \\?\ onekini explorer anlamaz
    let plain = p.display().to_string();
    Ok(OpenTarget::Reveal(PathBuf::from(
        plain.strip_prefix(r"\\?\").unwrap_or(&plain),
    )))
}

#[tauri::command]
fn open_external(target: String) -> Result<(), String> {
    use std::process::Command;
    let resolved = resolve_open_target(&target)?;
    #[cfg(windows)]
    let res = {
        use std::os::windows::process::CommandExt;
        match &resolved {
            OpenTarget::Url(u) => Command::new("explorer").arg(u).spawn(),
            // Windows yollari cift tirnak iceremez; raw_arg guvenli.
            OpenTarget::Reveal(p) => Command::new("explorer")
                .raw_arg(format!("/select,\"{}\"", p.display()))
                .spawn(),
        }
    };
    #[cfg(target_os = "macos")]
    let res = match &resolved {
        OpenTarget::Url(u) => Command::new("open").arg(u).spawn(),
        OpenTarget::Reveal(p) => Command::new("open").arg("-R").arg(p).spawn(),
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let res = match &resolved {
        OpenTarget::Url(u) => Command::new("xdg-open").arg(u).spawn(),
        OpenTarget::Reveal(p) => Command::new("xdg-open")
            .arg(p.parent().unwrap_or(p))
            .spawn(),
    };
    res.map(|_| ())
        .map_err(|e| tl!("Açılamadı: {e}", "Could not open: {e}"))
}

#[tauri::command]
async fn list_saved_repos() -> Result<Vec<SavedRepo>, String> {
    db::list_repos()
}

#[tauri::command]
async fn delete_saved_repo(full_name: String) -> Result<(), String> {
    db::delete_repo(&full_name)
}

#[tauri::command]
async fn list_saved_fusions() -> Result<Vec<SavedFusion>, String> {
    db::list_fusions()
}

#[tauri::command]
async fn delete_saved_fusion(id: String) -> Result<(), String> {
    db::delete_fusion(&id)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if let Err(e) = db::init_db() {
        eprintln!("{e}");
        let _ = STARTUP_ERROR.set(tl!(
            "{e}. Uygulama klasörü yazılabilir olmalı (ör. Masaüstü veya Belgeler altında çalıştırın).", "{e}. The app folder must be writable (e.g. run it from Desktop or Documents)."
        ));
    }

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_ai_config,
            startup_error,
            set_ui_lang,
            save_ai_config,
            get_key_status,
            set_api_key,
            delete_api_key,
            fetch_ai_models,
            test_ai_connection,
            analyze_and_fuse,
            cancel_fusion,
            generate_prd,
            export_prd,
            open_external,
            list_saved_repos,
            delete_saved_repo,
            list_saved_fusions,
            delete_saved_fusion,
        ])
        .run(tauri::generate_context!())
        .expect("RepoFusion başlatılırken hata oluştu");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slugify() {
        assert_eq!(
            slugify("PRD: Yerel Asistan Stüdyosu Çığ!"),
            "prd-yerel-asistan-studyosu-cig"
        );
        assert_eq!(slugify("***"), "prd");
    }

    #[test]
    fn test_resolve_open_target() {
        assert!(matches!(
            resolve_open_target("https://x.com/umutc6230"),
            Ok(OpenTarget::Url(_))
        ));
        assert!(resolve_open_target("https://evil.example.com").is_err());
        assert!(resolve_open_target("http://github.com").is_err());
        assert!(resolve_open_target("C:\\Windows\\System32\\calc.exe").is_err());
    }

    #[tokio::test]
    async fn test_cancellable() {
        CANCEL_FLAG.store(false, Ordering::SeqCst);
        assert_eq!(cancellable(async { Ok::<_, String>(1) }).await, Ok(1));
        let slow = cancellable(async {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            Ok::<_, String>(2)
        });
        let canceller = async {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            cancel_fusion();
        };
        let (r, _) = tokio::join!(slow, canceller);
        assert_eq!(r, Err(cancelled_msg()));
        assert_eq!(
            cancellable(async { Ok::<_, String>(3) }).await,
            Err(cancelled_msg())
        );
        CANCEL_FLAG.store(false, Ordering::SeqCst);
    }
}

/// Canli uctan uca deneme: gercek GitHub + kayitli AI ayari. Varsayilan test kosusunda calismaz.
/// Calistirma: REPOFUSION_DATA_DIR=<veri kopyasi> LIVE_OUT=<json yolu>
///   cargo test --lib live_fusion_e2e -- --ignored --nocapture
#[cfg(test)]
mod live {
    #[tokio::test]
    #[ignore]
    async fn live_fusion_e2e() {
        // LIVE_LANG=en: hata metinleri, AI cikti dili ve PRD basliklari Ingilizce.
        crate::i18n::set_en(std::env::var("LIVE_LANG").is_ok_and(|l| l == "en"));
        let urls = [
            "https://github.com/tauri-apps/tauri",
            "https://github.com/ollama/ollama",
            "https://github.com/sqlite/sqlite",
        ];
        let mut snaps = Vec::new();
        for u in urls {
            let s = crate::github::fetch_repo_snapshot(u).await.expect("github");
            println!(
                "{} | {} | {} dosya | ilk 5: {:?}",
                s.full_name,
                s.license,
                s.key_files.len(),
                &s.key_files[..5.min(s.key_files.len())]
            );
            snaps.push(s);
        }
        let cfg = crate::load_ai_config().unwrap();
        println!("model: {} max_tokens: {}", cfg.model_id, cfg.max_tokens);
        let t = std::time::Instant::now();
        let res = crate::ai::run_fusion(&cfg, snaps).await.expect("fusion");
        println!("sure: {:?} maliyet: {:?}", t.elapsed(), res.cost_usd);
        for ra in &res.repo_analyses {
            let ok = ra.evidenced_features.iter().filter(|e| e.verified).count();
            println!(
                "{}: kanit {}/{}",
                ra.full_name,
                ok,
                ra.evidenced_features.len()
            );
            for e in &ra.evidenced_features {
                println!(
                    "   [{}] {} -> {}",
                    if e.verified { "OK" } else { "??" },
                    e.feature,
                    e.evidence_path
                );
            }
        }
        for i in &res.ideas {
            println!("FIKIR {}: {} - {}", i.id, i.name, i.tagline);
        }
        println!(
            "lisans: {:?}",
            res.license_warnings
                .iter()
                .map(|w| &w.title)
                .collect::<Vec<_>>()
        );
        let (md, _) = crate::ai::generate_prd_markdown(
            &cfg,
            &res.ideas[0],
            &res.repos,
            &res.license_warnings,
        )
        .await
        .expect("prd");
        println!("PRD {} karakter", md.chars().count());
        if let Some(out) = std::env::var_os("LIVE_OUT") {
            let v = serde_json::json!({ "fusion": res, "prd": md });
            std::fs::write(out, serde_json::to_string_pretty(&v).unwrap()).unwrap();
        }
    }
}
