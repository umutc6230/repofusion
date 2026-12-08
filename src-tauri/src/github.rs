use crate::secrets::get_secret_raw;
use base64::Engine;
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, AUTHORIZATION, USER_AGENT};
use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoSnapshot {
    pub full_name: String,
    pub url: String,
    pub description: String,
    pub language: String,
    pub stars: i64,
    pub forks: i64,
    pub license: String,
    pub topics: Vec<String>,
    pub default_branch: String,
    pub key_files: Vec<String>,
    pub readme_excerpt: String,
    pub dependencies: Vec<String>,
}

pub fn parse_github_url(input: &str) -> Result<(String, String), String> {
    let trimmed = input.trim().trim_end_matches('/');
    // Allow owner/repo shorthand
    if !trimmed.contains("://") && trimmed.split('/').count() == 2 {
        let parts: Vec<&str> = trimmed.split('/').collect();
        let owner = parts[0].trim();
        let repo = parts[1].trim().trim_end_matches(".git");
        if !owner.is_empty() && !repo.is_empty() {
            return Ok((owner.to_string(), repo.to_string()));
        }
    }

    let parsed = Url::parse(trimmed).map_err(|_| {
        format!(
            "Gecersiz GitHub URL'si: '{}'. Ornek: https://github.com/owner/repo",
            input
        )
    })?;
    let host = parsed.host_str().unwrap_or("");
    if host != "github.com" && host != "www.github.com" {
        return Err(format!("Yalnizca github.com adresleri desteklenir: {}", host));
    }
    let segments: Vec<&str> = parsed
        .path_segments()
        .map(|s| s.filter(|x| !x.is_empty()).collect())
        .unwrap_or_default();
    if segments.len() < 2 {
        return Err(format!("Repo sahibi ve adi bulunamadi: {}", input));
    }
    let owner = segments[0].to_string();
    let repo = segments[1].trim_end_matches(".git").to_string();
    Ok((owner, repo))
}

fn build_client() -> Result<reqwest::Client, String> {
    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, HeaderValue::from_static("RepoFusion/0.1.0"));
    headers.insert(
        ACCEPT,
        HeaderValue::from_static("application/vnd.github+json"),
    );
    if let Some((token, _)) = get_secret_raw("github") {
        if let Ok(val) = HeaderValue::from_str(&format!("Bearer {}", token)) {
            headers.insert(AUTHORIZATION, val);
        }
    }
    reqwest::Client::builder()
        .default_headers(headers)
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| format!("HTTP istemcisi olusturulamadi: {}", e))
}

#[derive(Deserialize)]
struct GhRepoResp {
    full_name: String,
    html_url: String,
    description: Option<String>,
    language: Option<String>,
    stargazers_count: Option<i64>,
    forks_count: Option<i64>,
    default_branch: Option<String>,
    topics: Option<Vec<String>>,
    license: Option<GhLicense>,
}

#[derive(Deserialize)]
struct GhLicense {
    spdx_id: Option<String>,
}

#[derive(Deserialize)]
struct GhTreeResp {
    tree: Option<Vec<GhTreeItem>>,
}

#[derive(Deserialize)]
struct GhTreeItem {
    path: String,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
struct GhContentResp {
    content: Option<String>,
}

async fn fetch_text_file(
    client: &reqwest::Client,
    owner: &str,
    repo: &str,
    path: &str,
) -> Option<String> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/contents/{}",
        owner, repo, path
    );
    let resp = client.get(&url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let body: GhContentResp = resp.json().await.ok()?;
    let b64 = body.content?.replace('\n', "").replace('\r', "");
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64).ok()?;
    String::from_utf8(bytes).ok()
}

fn extract_dependencies(manifest_name: &str, content: &str) -> Vec<String> {
    let mut deps = Vec::new();
    match manifest_name {
        "package.json" => {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(content) {
                for key in ["dependencies", "devDependencies"] {
                    if let Some(obj) = v.get(key).and_then(|x| x.as_object()) {
                        for k in obj.keys().take(20) {
                            deps.push(k.clone());
                        }
                    }
                }
            }
        }
        "Cargo.toml" => {
            let mut in_deps = false;
            for line in content.lines() {
                let t = line.trim();
                if t.starts_with('[') {
                    in_deps = t.contains("dependencies");
                    continue;
                }
                if in_deps {
                    if let Some((name, _)) = t.split_once('=') {
                        let n = name.trim();
                        if !n.is_empty() && !n.starts_with('#') {
                            deps.push(n.to_string());
                        }
                    }
                }
            }
        }
        "requirements.txt" => {
            for line in content.lines().take(25) {
                let t = line.trim();
                if t.is_empty() || t.starts_with('#') {
                    continue;
                }
                let name = t
                    .split(&['=', '>', '<', '~', '[', ';'][..])
                    .next()
                    .unwrap_or("")
                    .trim();
                if !name.is_empty() {
                    deps.push(name.to_string());
                }
            }
        }
        "pyproject.toml" => {
            for line in content.lines() {
                let t = line.trim();
                if t.starts_with('"') && t.len() > 3 {
                    let cleaned = t.trim_matches(&['"', ',', ' '][..]);
                    let name = cleaned
                        .split(&['=', '>', '<', '~', '[', ';'][..])
                        .next()
                        .unwrap_or("")
                        .trim();
                    if !name.is_empty()
                        && name.len() < 40
                        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                    {
                        deps.push(name.to_string());
                    }
                }
            }
        }
        _ => {}
    }
    deps.sort();
    deps.dedup();
    deps.truncate(30);
    deps
}

pub async fn fetch_repo_snapshot(input_url: &str) -> Result<RepoSnapshot, String> {
    let (owner, repo) = parse_github_url(input_url)?;
    let client = build_client()?;

    let meta_url = format!("https://api.github.com/repos/{}/{}", owner, repo);
    let resp = client
        .get(&meta_url)
        .send()
        .await
        .map_err(|e| format!("GitHub baglanti hatasi ({}/{}): {}", owner, repo, e))?;

    let status = resp.status();
    if status.as_u16() == 404 {
        return Err(format!("Repo bulunamadi veya gizli: {}/{}", owner, repo));
    }
    if status.as_u16() == 403 {
        return Err("GitHub API hiz limitine ulasildi. Ayarlar ekranindan ucretsiz GitHub Token ekleyebilirsiniz.".to_string());
    }
    if !status.is_success() {
        return Err(format!("GitHub API hatasi ({}): {}/{}", status.as_u16(), owner, repo));
    }

    let meta: GhRepoResp = resp
        .json()
        .await
        .map_err(|e| format!("GitHub yaniti cozumlenemedi: {}", e))?;

    let default_branch = meta.default_branch.unwrap_or_else(|| "main".to_string());
    let license = meta
        .license
        .and_then(|l| l.spdx_id)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "UNKNOWN".to_string());

    // Fetch file tree (shallow/recursive capped)
    let tree_url = format!(
        "https://api.github.com/repos/{}/{}/git/trees/{}?recursive=1",
        owner, repo, default_branch
    );
    let mut key_files = Vec::new();
    if let Ok(t_resp) = client.get(&tree_url).send().await {
        if t_resp.status().is_success() {
            if let Ok(t_body) = t_resp.json::<GhTreeResp>().await {
                if let Some(items) = t_body.tree {
                    for item in items.into_iter().filter(|i| i.kind == "blob").take(120) {
                        key_files.push(item.path);
                    }
                }
            }
        }
    }

    // Fetch README
    let readme_url = format!("https://api.github.com/repos/{}/{}/readme", owner, repo);
    let mut readme_excerpt = String::new();
    if let Ok(r_resp) = client.get(&readme_url).send().await {
        if r_resp.status().is_success() {
            if let Ok(r_body) = r_resp.json::<GhContentResp>().await {
                if let Some(c) = r_body.content {
                    let b64 = c.replace('\n', "").replace('\r', "");
                    if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64) {
                        if let Ok(text) = String::from_utf8(bytes) {
                            readme_excerpt = text.chars().take(4500).collect();
                        }
                    }
                }
            }
        }
    }

    // Fetch manifest dependencies
    let mut dependencies = Vec::new();
    for manifest in ["package.json", "Cargo.toml", "pyproject.toml", "requirements.txt"] {
        if key_files.iter().any(|f| f == manifest) {
            if let Some(content) = fetch_text_file(&client, &owner, &repo, manifest).await {
                dependencies.extend(extract_dependencies(manifest, &content));
            }
        }
    }
    dependencies.sort();
    dependencies.dedup();
    dependencies.truncate(35);

    Ok(RepoSnapshot {
        full_name: meta.full_name,
        url: meta.html_url,
        description: meta.description.unwrap_or_default(),
        language: meta.language.unwrap_or_else(|| "Bilinmiyor".to_string()),
        stars: meta.stargazers_count.unwrap_or(0),
        forks: meta.forks_count.unwrap_or(0),
        license,
        topics: meta.topics.unwrap_or_default(),
        default_branch,
        key_files,
        readme_excerpt,
        dependencies,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_github_url_formats() {
        assert_eq!(
            parse_github_url("https://github.com/tauri-apps/tauri").unwrap(),
            ("tauri-apps".into(), "tauri".into())
        );
        assert_eq!(
            parse_github_url("https://github.com/tauri-apps/tauri.git/").unwrap(),
            ("tauri-apps".into(), "tauri".into())
        );
        assert_eq!(
            parse_github_url("owner/repo").unwrap(),
            ("owner".into(), "repo".into())
        );
        assert!(parse_github_url("https://gitlab.com/a/b").is_err());
    }
}
