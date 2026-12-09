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

fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s != "."
        && s != ".."
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
}

fn checked_pair(owner: &str, repo: &str, input: &str) -> Result<(String, String), String> {
    let repo = repo.trim().trim_end_matches(".git");
    let owner = owner.trim();
    if valid_name(owner) && valid_name(repo) {
        Ok((owner.to_string(), repo.to_string()))
    } else {
        Err(tl!(
            "Geçersiz repo adı: '{}'. Örnek: owner/repo",
            "Invalid repo name: '{}'. Example: owner/repo",
            input.trim()
        ))
    }
}

pub fn parse_github_url(input: &str) -> Result<(String, String), String> {
    let trimmed = input.trim().trim_end_matches('/');
    // owner/repo ve github.com/owner/repo kisa bicimleri
    let no_scheme = trimmed
        .strip_prefix("www.github.com/")
        .or_else(|| trimmed.strip_prefix("github.com/"))
        .unwrap_or(trimmed);
    if !no_scheme.contains("://") {
        let parts: Vec<&str> = no_scheme.split('/').collect();
        if parts.len() >= 2 {
            return checked_pair(parts[0], parts[1], input);
        }
    }

    let parsed = Url::parse(trimmed).map_err(|_| {
        tl!(
            "Geçersiz GitHub URL'si: '{}'. Örnek: https://github.com/owner/repo",
            "Invalid GitHub URL: '{}'. Example: https://github.com/owner/repo",
            input
        )
    })?;
    let host = parsed.host_str().unwrap_or("");
    if host != "github.com" && host != "www.github.com" {
        return Err(tl!(
            "Yalnızca github.com adresleri desteklenir: {}",
            "Only github.com addresses are supported: {}",
            host
        ));
    }
    let segments: Vec<&str> = parsed
        .path_segments()
        .map(|s| s.filter(|x| !x.is_empty()).collect())
        .unwrap_or_default();
    if segments.len() < 2 {
        return Err(tl!(
            "Repo sahibi ve adı bulunamadı: {}",
            "Repo owner and name not found: {}",
            input
        ));
    }
    checked_pair(segments[0], segments[1], input)
}

fn rate_limit_msg() -> String {
    tl!(
        "GitHub API hız limitine ulaşıldı. AI Ayarları'ndan ücretsiz bir GitHub Token ekleyebilirsiniz.",
        "GitHub API rate limit reached. You can add a free GitHub Token in AI Settings."
    )
}
const MAX_KEY_FILES: usize = 150;

const NOISE_DIRS: &[&str] = &[
    "node_modules",
    "vendor",
    "dist",
    "build",
    "target",
    "out",
    "third_party",
    "third-party",
    "testdata",
    "fixtures",
    "__snapshots__",
    "__mocks__",
    "assets",
    "static",
    "public",
    "images",
    "img",
    "screenshots",
    "locales",
    "i18n",
    "translations",
];
const NOISE_EXT: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "svg", "ico", "webp", "bmp", "mp4", "mp3", "wav", "woff", "woff2",
    "ttf", "otf", "eot", "lock", "map", "pdf", "zip", "gz", "tgz", "snap", "bin", "dat", "db",
    "sqlite", "pyc", "class", "jar", "so", "dll", "exe", "min.js", "min.css",
];
const NOISE_FILES: &[&str] = &[
    "package-lock.json",
    "yarn.lock",
    "pnpm-lock.yaml",
    "Cargo.lock",
    "go.sum",
    "poetry.lock",
    "composer.lock",
    "Gemfile.lock",
    ".gitignore",
    ".gitattributes",
    ".editorconfig",
];
const MANIFESTS: &[&str] = &[
    "package.json",
    "Cargo.toml",
    "pyproject.toml",
    "requirements.txt",
    "go.mod",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "Gemfile",
    "composer.json",
    "CMakeLists.txt",
    "Makefile",
    "Dockerfile",
    "docker-compose.yml",
    "setup.py",
    "deno.json",
    "mix.exs",
    "pubspec.yaml",
];
const CODE_EXT: &[&str] = &[
    "rs", "go", "py", "ts", "tsx", "js", "jsx", "mjs", "java", "kt", "swift", "c", "h", "cc",
    "cpp", "hpp", "cs", "rb", "php", "ex", "exs", "dart", "scala", "zig", "vue", "svelte", "lua",
    "clj", "cljs", "sql", "proto", "graphql",
];
const ENTRY_STEMS: &[&str] = &[
    "main", "lib", "index", "app", "mod", "server", "cli", "core", "api", "init", "__init__",
    "router", "routes", "handler", "handlers", "config", "engine",
];
const SOURCE_ROOTS: &[&str] = &[
    "src", "lib", "app", "crates", "cmd", "pkg", "packages", "internal", "core", "server",
    "client", "apps", "source",
];

fn file_score(path: &str) -> Option<i32> {
    let segs: Vec<&str> = path.split('/').collect();
    let name = *segs.last()?;
    let dirs = &segs[..segs.len() - 1];
    let lower = name.to_ascii_lowercase();
    if dirs
        .iter()
        .any(|d| d.starts_with('.') || NOISE_DIRS.contains(&d.to_ascii_lowercase().as_str()))
        || NOISE_FILES.contains(&name)
        || NOISE_EXT
            .iter()
            .any(|e| lower.ends_with(&format!(".{}", e)))
    {
        return None;
    }
    let depth = dirs.len() as i32;
    let ext = lower.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
    let stem = lower.split('.').next().unwrap_or("");
    let mut score = 40 - depth * 6;
    if depth == 0 && MANIFESTS.contains(&name) {
        score += 100;
    }
    if depth == 0 && lower.starts_with("readme") {
        score += 90;
    }
    if CODE_EXT.contains(&ext) {
        score += 25;
    }
    if ENTRY_STEMS.contains(&stem) {
        score += 20;
    }
    if dirs
        .first()
        .is_some_and(|d| SOURCE_ROOTS.contains(&d.to_ascii_lowercase().as_str()))
    {
        score += 15;
    }
    let low_value = [
        "test",
        "tests",
        "spec",
        "specs",
        "__tests__",
        "e2e",
        "bench",
        "benches",
        "example",
        "examples",
        "docs",
        "doc",
        "demo",
        "samples",
        "scripts",
        "ci",
    ];
    if dirs
        .iter()
        .any(|d| low_value.contains(&d.to_ascii_lowercase().as_str()))
        || lower.contains(".test.")
        || lower.contains(".spec.")
        || lower.contains("_test.")
    {
        score -= 35;
    }
    if matches!(ext, "md" | "txt" | "rst") && depth > 0 {
        score -= 15;
    }
    Some(score)
}

/// Agactaki gurultuyu (.github, kilit dosyalari, gorseller, testler) eler; manifest,
/// giris noktasi ve kaynak dosyalarini one alir. Yuzeysel dosyalar derindekilerden once gelir.
pub fn select_key_files(all: &[String], limit: usize) -> Vec<String> {
    let mut scored: Vec<(i32, &String)> = all
        .iter()
        .filter_map(|p| file_score(p).map(|s| (s, p)))
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
    scored
        .into_iter()
        .take(limit)
        .map(|(_, p)| p.clone())
        .collect()
}

/// README'den rozet, HTML ve bos satir yiginlarini atar; modele daha fazla anlamli metin kalir.
pub fn clean_readme(text: &str) -> String {
    let mut out = String::new();
    let mut blank = false;
    for line in text.lines() {
        let t = line.trim();
        let noise = t.starts_with('<')
            || t.starts_with("[![")
            || t.starts_with("![")
            || t.starts_with("<!--")
            || (t.starts_with('[') && t.contains("]: http"));
        if noise {
            continue;
        }
        if t.is_empty() {
            if !blank && !out.is_empty() {
                out.push('\n');
            }
            blank = true;
            continue;
        }
        blank = false;
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

fn build_client() -> Result<reqwest::Client, String> {
    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, HeaderValue::from_static("RepoFusion/0.2.0"));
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
        .map_err(|e| {
            tl!(
                "HTTP istemcisi oluşturulamadı: {}",
                "Could not create HTTP client: {}",
                e
            )
        })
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
    let b64 = body.content?.replace(['\n', '\r'], "");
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
                        && name
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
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
    let resp = client.get(&meta_url).send().await.map_err(|e| {
        tl!(
            "GitHub bağlantı hatası ({}/{}): {}",
            "GitHub connection error ({}/{}): {}",
            owner,
            repo,
            e
        )
    })?;

    let status = resp.status().as_u16();
    let rate_exhausted = resp
        .headers()
        .get("x-ratelimit-remaining")
        .is_some_and(|v| v.as_bytes() == b"0");
    match status {
        404 => {
            return Err(tl!(
                "Repo bulunamadı veya gizli: {}/{}",
                "Repo not found or private: {}/{}",
                owner,
                repo
            ))
        }
        429 => return Err(rate_limit_msg()),
        403 if rate_exhausted => return Err(rate_limit_msg()),
        403 => {
            return Err(tl!(
                "GitHub erişimi reddetti (403): {}/{}. Token izinlerini kontrol edin.",
                "GitHub denied access (403): {}/{}. Check your token permissions.",
                owner,
                repo
            ))
        }
        s if !(200..300).contains(&s) => {
            return Err(tl!(
                "GitHub API hatası ({}): {}/{}",
                "GitHub API error ({}): {}/{}",
                s,
                owner,
                repo
            ))
        }
        _ => {}
    }

    let meta: GhRepoResp = resp.json().await.map_err(|e| {
        tl!(
            "GitHub yanıtı çözümlenemedi: {}",
            "Could not parse GitHub response: {}",
            e
        )
    })?;

    let default_branch = meta.default_branch.unwrap_or_else(|| "main".to_string());
    let license = meta
        .license
        .and_then(|l| l.spdx_id)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "UNKNOWN".to_string());

    // Tum agac alinir, gurultu elenip en anlamli dosyalar secilir.
    let tree_url = format!(
        "https://api.github.com/repos/{}/{}/git/trees/{}?recursive=1",
        owner, repo, default_branch
    );
    let mut all_files = Vec::new();
    if let Ok(t_resp) = client.get(&tree_url).send().await {
        if t_resp.status().is_success() {
            if let Ok(t_body) = t_resp.json::<GhTreeResp>().await {
                all_files = t_body
                    .tree
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|i| i.kind == "blob")
                    .map(|i| i.path)
                    .collect();
            }
        }
    }
    let key_files = select_key_files(&all_files, MAX_KEY_FILES);

    // Fetch README
    let readme_url = format!("https://api.github.com/repos/{}/{}/readme", owner, repo);
    let mut readme_excerpt = String::new();
    if let Ok(r_resp) = client.get(&readme_url).send().await {
        if r_resp.status().is_success() {
            if let Ok(r_body) = r_resp.json::<GhContentResp>().await {
                if let Some(c) = r_body.content {
                    let b64 = c.replace(['\n', '\r'], "");
                    if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64) {
                        if let Ok(text) = String::from_utf8(bytes) {
                            readme_excerpt = clean_readme(&text).chars().take(4500).collect();
                        }
                    }
                }
            }
        }
    }

    // Fetch manifest dependencies
    let mut dependencies = Vec::new();
    for manifest in [
        "package.json",
        "Cargo.toml",
        "pyproject.toml",
        "requirements.txt",
    ] {
        if all_files.iter().any(|f| f == manifest) {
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
        assert_eq!(
            parse_github_url("github.com/a-b/c.d").unwrap(),
            ("a-b".into(), "c.d".into())
        );
        assert!(parse_github_url("../etc").is_err());
        assert!(parse_github_url("a/b?x=1").is_err());
        assert!(parse_github_url("tek-kelime").is_err());
    }

    #[test]
    fn test_select_key_files() {
        let all: Vec<String> = [
            ".github/workflows/ci.yml",
            ".changes/a.md",
            "Cargo.lock",
            "assets/logo.png",
            "README.md",
            "Cargo.toml",
            "src/main.rs",
            "src/deep/nested/util.rs",
            "tests/it.rs",
            "docs/guide.md",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let sel = select_key_files(&all, 5);
        assert_eq!(sel[0], "Cargo.toml");
        assert_eq!(sel[1], "README.md");
        assert_eq!(sel[2], "src/main.rs");
        assert!(!sel
            .iter()
            .any(|f| f.starts_with('.') || f.ends_with(".lock") || f.ends_with(".png")));
        assert!(
            sel.iter().position(|f| f == "src/deep/nested/util.rs")
                < sel
                    .iter()
                    .position(|f| f == "tests/it.rs")
                    .or(Some(usize::MAX))
        );
    }

    #[test]
    fn test_clean_readme() {
        let raw = "<p align=center><img src=x></p>\n[![CI](b)](c)\n# Baslik\n\n\n\nMetin\n";
        assert_eq!(clean_readme(raw), "# Baslik\n\nMetin\n");
    }

    #[test]
    fn test_extract_dependencies() {
        let pkg = r#"{"dependencies":{"react":"1"},"devDependencies":{"vite":"1"}}"#;
        assert_eq!(
            extract_dependencies("package.json", pkg),
            vec!["react", "vite"]
        );
        let cargo = "[package]\nname=\"x\"\n[dependencies]\nserde = \"1\"\n# yorum\ntokio = { version = \"1\" }\n";
        assert_eq!(
            extract_dependencies("Cargo.toml", cargo),
            vec!["serde", "tokio"]
        );
        let req = "# c\nhttpx>=0.27\nfastapi[all]==0.1\n";
        assert_eq!(
            extract_dependencies("requirements.txt", req),
            vec!["fastapi", "httpx"]
        );
    }
}
