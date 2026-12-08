use crate::github::RepoSnapshot;
use crate::license::{analyze_licenses, LicenseWarning};
use crate::paths::models_cache_path;
use crate::secrets::get_secret_raw;
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::time::Instant;
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    pub provider: String, // "openrouter" | "ollama" | "openai" | "deepseek" | "groq" | "custom"
    pub model_id: String,
    pub custom_base_url: Option<String>,
    pub temperature: f32,
    pub max_tokens: u32,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            provider: "openrouter".to_string(),
            model_id: "google/gemini-2.0-flash-exp:free".to_string(),
            custom_base_url: None,
            temperature: 0.4,
            max_tokens: 4096,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub context_length: u64,
    pub prompt_price_per_m: f64,     // -1.0 = unknown
    pub completion_price_per_m: f64, // -1.0 = unknown
    pub is_free: bool,
    pub supports_structured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ModelsCache {
    fetched_at: String,
    models: Vec<ModelInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelsResponse {
    pub models: Vec<ModelInfo>,
    pub fetched_at: String,
    pub from_cache: bool,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiTestResult {
    pub ok: bool,
    pub message: String,
    pub elapsed_ms: u128,
    pub prompt_tokens: Option<u64>,
    pub completion_tokens: Option<u64>,
    pub cost_usd: Option<f64>,
    pub finish_reason: Option<String>,
    pub sample_output: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceItem {
    pub feature: String,
    pub evidence_path: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoAnalysis {
    pub full_name: String,
    pub summary: String,
    pub architecture: String,
    pub strengths: Vec<String>,
    pub evidenced_features: Vec<EvidenceItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixRow {
    pub capability: String,
    pub coverage: Vec<String>, // aligns with repo order
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductIdea {
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub target_audience: String,
    pub value_proposition: String,
    pub repo_contributions: Vec<String>,
    pub difficulty: String,
    pub potential: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FusionResult {
    pub repos: Vec<RepoSnapshot>,
    pub repo_analyses: Vec<RepoAnalysis>,
    pub feature_matrix: Vec<MatrixRow>,
    pub similarity_notes: String,
    pub license_warnings: Vec<LicenseWarning>,
    pub ideas: Vec<ProductIdea>,
    pub cost_usd: Option<f64>,
}

pub fn validate_base_url(raw: &str) -> Result<String, String> {
    let parsed = Url::parse(raw.trim()).map_err(|_| "Gecersiz Base URL bicimi".to_string())?;
    let scheme = parsed.scheme();
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("URL icinde kullanici bilgisi bulunamaz".to_string());
    }
    if scheme == "https" {
        return Ok(raw.trim().trim_end_matches('/').to_string());
    }
    if scheme == "http" {
        let host = parsed.host_str().unwrap_or("");
        let is_loopback = host == "localhost"
            || host
                .parse::<std::net::IpAddr>()
                .map(|ip| ip.is_loopback())
                .unwrap_or(false);
        if is_loopback {
            return Ok(raw.trim().trim_end_matches('/').to_string());
        }
        return Err("HTTP yalnizca yerel loopback (localhost / 127.0.0.1) icin izinlidir".to_string());
    }
    Err("Yalnizca https:// (veya yerel http://localhost) desteklenir".to_string())
}

pub fn provider_base_url(cfg: &AiConfig) -> Result<String, String> {
    match cfg.provider.as_str() {
        "openrouter" => Ok("https://openrouter.ai/api/v1".to_string()),
        "ollama" => Ok(cfg
            .custom_base_url
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(validate_base_url)
            .transpose()?
            .unwrap_or_else(|| "http://127.0.0.1:11434/v1".to_string())),
        "openai" => Ok("https://api.openai.com/v1".to_string()),
        "deepseek" => Ok("https://api.deepseek.com/v1".to_string()),
        "groq" => Ok("https://api.groq.com/openai/v1".to_string()),
        "custom" => {
            let raw = cfg
                .custom_base_url
                .as_deref()
                .ok_or_else(|| "Ozel saglayici icin Base URL gereklidir".to_string())?;
            validate_base_url(raw)
        }
        other => Err(format!("Bilinmeyen saglayici: {}", other)),
    }
}

pub fn classify_http_error(status: u16, body: &str) -> String {
    match status {
        401 => "API anahtari gecersiz (401). AI Ayarlarindan anahtarinizi kontrol edin.".to_string(),
        402 => "Hesap kredisi yetersiz (402). Bakiye yukleyin veya ucretsiz bir model secin.".to_string(),
        403 => "Erisim reddedildi veya moderasyon engeli (403).".to_string(),
        404 => "Secili model veya uc nokta bulunamadi (404). Model listesini yenileyin.".to_string(),
        408 => "Istek zaman asimina ugradi (408). Tekrar deneyin.".to_string(),
        429 => "Hiz limiti asildi (429). Biraz bekleyip tekrar deneyin.".to_string(),
        500..=599 => format!("Saglayici sunucu hatasi ({}). Daha sonra tekrar deneyin.", status),
        _ => format!("API hatasi ({}): {}", status, body.chars().take(200).collect::<String>()),
    }
}

fn fallback_models(provider: &str) -> Vec<ModelInfo> {
    if provider == "ollama" {
        return vec![
            ModelInfo {
                id: "qwen2.5-coder:7b".into(),
                name: "Qwen 2.5 Coder 7B (Yerel)".into(),
                provider: "ollama".into(),
                context_length: 32768,
                prompt_price_per_m: 0.0,
                completion_price_per_m: 0.0,
                is_free: true,
                supports_structured: true,
            },
            ModelInfo {
                id: "llama3.1:8b".into(),
                name: "Llama 3.1 8B (Yerel)".into(),
                provider: "ollama".into(),
                context_length: 131072,
                prompt_price_per_m: 0.0,
                completion_price_per_m: 0.0,
                is_free: true,
                supports_structured: true,
            },
        ];
    }
    vec![
        ModelInfo {
            id: "google/gemini-2.0-flash-exp:free".into(),
            name: "Gemini 2.0 Flash (Free)".into(),
            provider: provider.into(),
            context_length: 1000000,
            prompt_price_per_m: 0.0,
            completion_price_per_m: 0.0,
            is_free: true,
            supports_structured: true,
        },
        ModelInfo {
            id: "openai/gpt-4o-mini".into(),
            name: "GPT-4o mini".into(),
            provider: provider.into(),
            context_length: 128000,
            prompt_price_per_m: 0.15,
            completion_price_per_m: 0.60,
            is_free: false,
            supports_structured: true,
        },
    ]
}

fn parse_price_per_m(val: Option<&Value>) -> f64 {
    let raw = match val {
        Some(Value::String(s)) => s.parse::<f64>().ok(),
        Some(Value::Number(n)) => n.as_f64(),
        _ => None,
    };
    match raw {
        Some(v) if v < 0.0 => -1.0,
        Some(v) => (v * 1_000_000.0 * 10000.0).round() / 10000.0,
        None => -1.0,
    }
}

pub async fn fetch_models(cfg: &AiConfig, force_refresh: bool) -> ModelsResponse {
    let cache_path = models_cache_path(&cfg.provider);
    if !force_refresh && cache_path.exists() {
        if let Ok(raw) = fs::read_to_string(&cache_path) {
            if let Ok(cached) = serde_json::from_str::<ModelsCache>(&raw) {
                if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&cached.fetched_at) {
                    if Utc::now().signed_duration_since(dt.with_timezone(&Utc)) < Duration::hours(24)
                    {
                        return ModelsResponse {
                            models: cached.models,
                            fetched_at: cached.fetched_at,
                            from_cache: true,
                            warning: None,
                        };
                    }
                }
            }
        }
    }

    let fetched = fetch_models_live(cfg).await;
    match fetched {
        Ok(models) if !models.is_empty() => {
            let now = Utc::now().to_rfc3339();
            let cache = ModelsCache {
                fetched_at: now.clone(),
                models: models.clone(),
            };
            if let Ok(json_str) = serde_json::to_string(&cache) {
                let tmp = cache_path.with_extension("json.tmp");
                if fs::write(&tmp, json_str).is_ok() {
                    let _ = fs::rename(&tmp, &cache_path);
                }
            }
            ModelsResponse {
                models,
                fetched_at: now,
                from_cache: false,
                warning: None,
            }
        }
        Err(err) => {
            // Try stale cache
            if let Ok(raw) = fs::read_to_string(&cache_path) {
                if let Ok(cached) = serde_json::from_str::<ModelsCache>(&raw) {
                    return ModelsResponse {
                        models: cached.models,
                        fetched_at: cached.fetched_at,
                        from_cache: true,
                        warning: Some(format!("Canli liste alinamadi ({}), eski onbellek kullaniliyor.", err)),
                    };
                }
            }
            ModelsResponse {
                models: fallback_models(&cfg.provider),
                fetched_at: Utc::now().to_rfc3339(),
                from_cache: false,
                warning: Some(format!("Canli liste alinamadi ({}), cevrimdisi yedek liste gosteriliyor.", err)),
            }
        }
        Ok(_) => ModelsResponse {
            models: fallback_models(&cfg.provider),
            fetched_at: Utc::now().to_rfc3339(),
            from_cache: false,
            warning: Some("Saglayici bos model listesi dondurdu.".to_string()),
        },
    }
}

async fn fetch_models_live(cfg: &AiConfig) -> Result<Vec<ModelInfo>, String> {
    let base = provider_base_url(cfg)?;
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;

    if cfg.provider == "ollama" {
        let tags_url = base.trim_end_matches("/v1").to_string() + "/api/tags";
        let resp = client.get(&tags_url).send().await.map_err(|e| e.to_string())?;
        if !resp.status().is_success() {
            return Err(format!("Ollama yanit vermedi ({})", resp.status().as_u16()));
        }
        let body: Value = resp.json().await.map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        if let Some(arr) = body.get("models").and_then(|v| v.as_array()) {
            for m in arr {
                if let Some(name) = m.get("name").and_then(|v| v.as_str()) {
                    out.push(ModelInfo {
                        id: name.to_string(),
                        name: name.to_string(),
                        provider: "ollama".to_string(),
                        context_length: 32768,
                        prompt_price_per_m: 0.0,
                        completion_price_per_m: 0.0,
                        is_free: true,
                        supports_structured: true,
                    });
                }
            }
        }
        return Ok(out);
    }

    let url = format!("{}/models", base);
    let mut req = client.get(&url);
    if let Some((key, _)) = get_secret_raw(&cfg.provider) {
        req = req.bearer_auth(key);
    }
    let resp = req.send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(classify_http_error(resp.status().as_u16(), ""));
    }
    let body: Value = resp.json().await.map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    if let Some(arr) = body.get("data").and_then(|v| v.as_array()) {
        for item in arr {
            let id = match item.get("id").and_then(|v| v.as_str()) {
                Some(s) => s.to_string(),
                None => continue,
            };
            let name = item
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or(&id)
                .to_string();
            let context_length = item
                .get("context_length")
                .and_then(|v| v.as_u64())
                .unwrap_or(32768);
            let pricing = item.get("pricing");
            let prompt_p = parse_price_per_m(pricing.and_then(|p| p.get("prompt")));
            let comp_p = parse_price_per_m(pricing.and_then(|p| p.get("completion")));
            let is_free = id.ends_with(":free") || (prompt_p == 0.0 && comp_p == 0.0);
            let supports_structured = item
                .get("supported_parameters")
                .and_then(|v| v.as_array())
                .map(|params| {
                    params.iter().any(|p| {
                        let s = p.as_str().unwrap_or("");
                        s == "response_format" || s == "structured_outputs"
                    })
                })
                .unwrap_or(true);
            out.push(ModelInfo {
                id,
                name,
                provider: cfg.provider.clone(),
                context_length,
                prompt_price_per_m: prompt_p,
                completion_price_per_m: comp_p,
                is_free,
                supports_structured,
            });
        }
    }
    Ok(out)
}

async fn chat_completion(
    cfg: &AiConfig,
    system_prompt: &str,
    user_prompt: &str,
    expect_json: bool,
) -> Result<(String, Option<u64>, Option<u64>, Option<f64>, Option<String>), String> {
    let base = provider_base_url(cfg)?;
    let url = format!("{}/chat/completions", base);
    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(12))
        .timeout(std::time::Duration::from_secs(90))
        .build()
        .map_err(|e| format!("HTTP istemci hatasi: {}", e))?;

    let mut body = json!({
        "model": cfg.model_id,
        "temperature": cfg.temperature,
        "max_tokens": cfg.max_tokens,
        "messages": [
            { "role": "system", "content": system_prompt },
            { "role": "user", "content": user_prompt }
        ]
    });

    if expect_json {
        body["response_format"] = json!({ "type": "json_object" });
        if cfg.provider == "openrouter" {
            body["provider"] = json!({ "require_parameters": true });
        }
    }

    let mut req = client.post(&url).json(&body);
    if cfg.provider == "openrouter" {
        req = req
            .header("HTTP-Referer", "https://github.com/umutc6230/repofusion")
            .header("X-Title", "RepoFusion");
    }
    if cfg.provider != "ollama" {
        let (key, _) = get_secret_raw(&cfg.provider).ok_or_else(|| {
            format!(
                "'{}' saglayicisi icin API anahtari bulunamadi. AI Ayarlarindan ekleyin.",
                cfg.provider
            )
        })?;
        req = req.bearer_auth(key);
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("AI ag hatasi: {}", e))?;
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap_or_default();
    if !(200..300).contains(&status) {
        return Err(classify_http_error(status, &text));
    }

    let v: Value = serde_json::from_str(&text)
        .map_err(|e| format!("AI yaniti JSON degil: {}", e))?;
    let content = v["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let finish_reason = v["choices"][0]["finish_reason"]
        .as_str()
        .map(|s| s.to_string());
    let prompt_tokens = v["usage"]["prompt_tokens"].as_u64();
    let completion_tokens = v["usage"]["completion_tokens"].as_u64();
    let cost_usd = v["usage"]["cost"].as_f64();

    if finish_reason.as_deref() == Some("length") {
        return Err(
            "Model cikti limitine (max_tokens) ulastigi icin yanit yarim kaldi. AI Ayarlarindan max_tokens degerini artirin."
                .to_string(),
        );
    }

    Ok((content, prompt_tokens, completion_tokens, cost_usd, finish_reason))
}

pub async fn test_connection(cfg: &AiConfig) -> AiTestResult {
    let start = Instant::now();
    let mut test_cfg = cfg.clone();
    test_cfg.max_tokens = 256;
    match chat_completion(
        &test_cfg,
        "Sadece gecerli JSON dondur: {\"status\":\"ok\",\"note\":\"baglanti basarili\"}",
        "Test istegi. JSON dondur.",
        true,
    )
    .await
    {
        Ok((content, pt, ct, cost, fr)) => AiTestResult {
            ok: true,
            message: "Baglanti ve JSON cikti testi basarili.".to_string(),
            elapsed_ms: start.elapsed().as_millis(),
            prompt_tokens: pt,
            completion_tokens: ct,
            cost_usd: cost,
            finish_reason: fr,
            sample_output: Some(content.chars().take(180).collect()),
        },
        Err(e) => AiTestResult {
            ok: false,
            message: e,
            elapsed_ms: start.elapsed().as_millis(),
            prompt_tokens: None,
            completion_tokens: None,
            cost_usd: None,
            finish_reason: None,
            sample_output: None,
        },
    }
}

fn strip_code_fences(raw: &str) -> String {
    let t = raw.trim();
    if t.starts_with("```") {
        let mut lines = t.lines();
        lines.next();
        let mut body: Vec<&str> = lines.collect();
        if body.last().map(|l| l.trim() == "```").unwrap_or(false) {
            body.pop();
        }
        return body.join("\n");
    }
    t.to_string()
}

pub async fn run_fusion(
    cfg: &AiConfig,
    snapshots: Vec<RepoSnapshot>,
) -> Result<FusionResult, String> {
    if snapshots.is_empty() {
        return Err("En az bir repo gereklidir.".to_string());
    }

    let license_pairs: Vec<(String, String)> = snapshots
        .iter()
        .map(|r| (r.full_name.clone(), r.license.clone()))
        .collect();
    let license_warnings = analyze_licenses(&license_pairs);

    let mut repo_context = String::new();
    for (idx, r) in snapshots.iter().enumerate() {
        repo_context.push_str(&format!(
            "\n--- REPO {}: {} ---\nURL: {}\nDil: {} | Yildiz: {} | Lisans: {}\nAciklama: {}\nBagimliliklar: {}\nOrnek Dosyalar: {}\nREADME Ozeti:\n{}\n",
            idx + 1,
            r.full_name,
            r.url,
            r.language,
            r.stars,
            r.license,
            r.description,
            r.dependencies.join(", "),
            r.key_files.iter().take(45).cloned().collect::<Vec<_>>().join(", "),
            r.readme_excerpt.chars().take(2200).collect::<String>()
        ));
    }

    let system_prompt = r#"Sen kidemli bir urun mimari ve teknik analistsin.
Kullanicinin verdigi GitHub repolarini analiz edip birlesimlerinden 3 yeni, gercekci ve yuksek potansiyelli urun fikri uretiyorsun.
KURALLAR:
1. Tum ciktilar Turkce olmali.
2. Her repo icin cikardigin ozelliklerde mutlaka verilen "Ornek Dosyalar" listesinden gercek bir dosya yolu kaniti goster (uydurma dosya yolu yazma).
3. Sadece gecerli bir JSON nesnesi dondur, baska aciklama ekleme.

JSON semasi:
{
  "repo_analyses": [
    {
      "full_name": "owner/repo",
      "summary": "2-3 cumlelik net ozet",
      "architecture": "mimari ve teknoloji ozeti",
      "strengths": ["guclu yon 1", "guclu yon 2"],
      "evidenced_features": [
        { "feature": "Ozellik adi", "evidence_path": "gercek/dosya/yolu", "note": "kisa kanit notu" }
      ]
    }
  ],
  "feature_matrix": [
    { "capability": "Ortak veya ayirt edici yetenek", "coverage": ["Var / Kisa not", "Yok", "Kismi"] }
  ],
  "similarity_notes": "Repolarin ortak noktalari, cakisan yonleri ve birbirini tamamlayan bosluklarin ozeti",
  "ideas": [
    {
      "id": "idea-1",
      "name": "Urun Adi",
      "tagline": "Tek satirlik deger onerisi",
      "target_audience": "Hedef kitle",
      "value_proposition": "Neden bu birlesim benzersiz bir urun cikarir?",
      "repo_contributions": ["repo1'den alinacak parca", "repo2'den alinacak parca"],
      "difficulty": "Dusuk | Orta | Yuksek",
      "potential": "Orta | Yuksek | Cok Yuksek"
    }
  ]
}"#;

    let user_prompt = format!(
        "Asagidaki {} GitHub reposunu analiz et, ozellik matrisini cikar ve tam 3 yeni urun fikri uret:\n{}",
        snapshots.len(),
        repo_context
    );

    let (raw_content, _, _, cost_usd, _) =
        chat_completion(cfg, system_prompt, &user_prompt, true).await?;
    let cleaned = strip_code_fences(&raw_content);

    #[derive(Deserialize)]
    struct LlmFusionPayload {
        repo_analyses: Vec<RepoAnalysis>,
        feature_matrix: Vec<MatrixRow>,
        similarity_notes: String,
        ideas: Vec<ProductIdea>,
    }

    let parsed: LlmFusionPayload = serde_json::from_str(&cleaned).map_err(|e| {
        format!(
            "Model ciktisi beklenen JSON formatinda degil: {}. Ham cikti basi: {}",
            e,
            cleaned.chars().take(240).collect::<String>()
        )
    })?;

    Ok(FusionResult {
        repos: snapshots,
        repo_analyses: parsed.repo_analyses,
        feature_matrix: parsed.feature_matrix,
        similarity_notes: parsed.similarity_notes,
        license_warnings,
        ideas: parsed.ideas,
        cost_usd,
    })
}

pub async fn generate_prd_markdown(
    cfg: &AiConfig,
    idea: &ProductIdea,
    repos: &[RepoSnapshot],
    license_warnings: &[LicenseWarning],
) -> Result<(String, Option<f64>), String> {
    let repo_list = repos
        .iter()
        .map(|r| format!("- {} ({}, {})", r.full_name, r.language, r.license))
        .collect::<Vec<_>>()
        .join("\n");
    let lic_list = license_warnings
        .iter()
        .map(|w| format!("- [{}] {}: {}", w.severity, w.title, w.detail))
        .collect::<Vec<_>>()
        .join("\n");

    let system_prompt = "Sen kidemli bir Product Manager'sin. Verilen urun fikri ve kaynak repolara dayanarak net, uygulanabilir, Turkce bir Markdown PRD ve fazlara ayrilmis gorev listesi yaz. Gereksiz dolgu yapma.";
    let user_prompt = format!(
        "Urun Adi: {}\nSlogan: {}\nHedef Kitle: {}\nDeger Onerisi: {}\nRepo Katkilari:\n{}\n\nKaynak Repolar:\n{}\n\nLisans Uyarilari:\n{}\n\nSu basliklarla Markdown PRD uret:\n1. Ozet ve Problem\n2. Hedef Kullanicilar\n3. Cekirdek Ozellikler (MVP)\n4. Teknik Mimari ve Repo Birlesim Plani\n5. Lisans ve Hukuki Dikkat Noktalari\n6. Uygulama Gorev Listesi (Faz 1, Faz 2, Faz 3 - checkbox `- [ ]` biciminde)",
        idea.name,
        idea.tagline,
        idea.target_audience,
        idea.value_proposition,
        idea.repo_contributions.join("\n- "),
        repo_list,
        lic_list
    );

    let (md, _, _, cost, _) = chat_completion(cfg, system_prompt, &user_prompt, false).await?;
    Ok((md, cost))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_base_url() {
        assert!(validate_base_url("https://openrouter.ai/api/v1").is_ok());
        assert!(validate_base_url("http://127.0.0.1:11434/v1").is_ok());
        assert!(validate_base_url("http://localhost:11434/v1").is_ok());
        assert!(validate_base_url("http://example.com/v1").is_err());
        assert!(validate_base_url("https://user:pass@example.com/v1").is_err());
    }

    #[test]
    fn test_parse_price_per_m() {
        assert_eq!(parse_price_per_m(Some(&json!("0"))), 0.0);
        assert_eq!(parse_price_per_m(Some(&json!("0.00000015"))), 0.15);
        assert_eq!(parse_price_per_m(Some(&json!("-1"))), -1.0);
        assert_eq!(parse_price_per_m(None), -1.0);
    }

    #[test]
    fn test_classify_http_error() {
        assert!(classify_http_error(401, "").contains("401"));
        assert!(classify_http_error(429, "").contains("429"));
        assert!(classify_http_error(503, "").contains("503"));
    }
}
