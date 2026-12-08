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
use uuid::Uuid;

#[tauri::command]
async fn get_ai_config() -> Result<AiConfig, String> {
    if let Some(raw) = db::get_setting("ai_config")? {
        if let Ok(cfg) = serde_json::from_str::<AiConfig>(&raw) {
            return Ok(cfg);
        }
    }
    Ok(AiConfig::default())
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
async fn analyze_and_fuse(
    urls: Vec<String>,
    collection: Option<String>,
) -> Result<FusionResult, String> {
    let cleaned: Vec<String> = urls
        .into_iter()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .collect();
    if cleaned.is_empty() {
        return Err("En az bir GitHub repo URL'si girin.".to_string());
    }

    let mut snapshots = Vec::new();
    for url in &cleaned {
        let snap = github::fetch_repo_snapshot(url).await?;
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
        let _ = db::upsert_repo(&saved);
        snapshots.push(snap);
    }

    let cfg = get_ai_config().await?;
    let result = ai::run_fusion(&cfg, snapshots).await?;

    let fusion_id = Uuid::new_v4().to_string();
    let title = result
        .ideas
        .first()
        .map(|i| i.name.clone())
        .unwrap_or_else(|| "RepoFusion Analizi".to_string());
    let saved_fusion = SavedFusion {
        id: fusion_id,
        title,
        repo_names: result.repos.iter().map(|r| r.full_name.clone()).collect(),
        result_json: serde_json::to_string(&result).unwrap_or_else(|_| "{}".into()),
        prd_markdown: String::new(),
        created_at: Utc::now().to_rfc3339(),
    };
    let _ = db::save_fusion(&saved_fusion);

    Ok(result)
}

#[tauri::command]
async fn generate_prd(
    idea: ProductIdea,
    repos: Vec<RepoSnapshot>,
    license_warnings: Vec<LicenseWarning>,
) -> Result<String, String> {
    let cfg = get_ai_config().await?;
    let (md, _cost) = ai::generate_prd_markdown(&cfg, &idea, &repos, &license_warnings).await?;

    let saved_fusion = SavedFusion {
        id: Uuid::new_v4().to_string(),
        title: format!("PRD: {}", idea.name),
        repo_names: repos.iter().map(|r| r.full_name.clone()).collect(),
        result_json: serde_json::to_string(&idea).unwrap_or_else(|_| "{}".into()),
        prd_markdown: md.clone(),
        created_at: Utc::now().to_rfc3339(),
    };
    let _ = db::save_fusion(&saved_fusion);

    Ok(md)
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
    let _ = db::init_db();

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_ai_config,
            save_ai_config,
            get_key_status,
            set_api_key,
            delete_api_key,
            fetch_ai_models,
            test_ai_connection,
            analyze_and_fuse,
            generate_prd,
            list_saved_repos,
            delete_saved_repo,
            list_saved_fusions,
            delete_saved_fusion,
        ])
        .run(tauri::generate_context!())
        .expect("RepoFusion baslatilirken hata olustu");
}
