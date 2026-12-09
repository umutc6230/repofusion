use crate::paths::db_path;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedRepo {
    pub id: String,
    pub full_name: String,
    pub url: String,
    pub description: String,
    pub language: String,
    pub stars: i64,
    pub license: String,
    pub collection: String,
    pub summary_json: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedFusion {
    pub id: String,
    pub title: String,
    pub repo_names: Vec<String>,
    pub result_json: String,
    pub prd_markdown: String,
    pub created_at: String,
}

pub fn init_db() -> Result<(), String> {
    let conn = open_conn()?;
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS repos (
            id TEXT PRIMARY KEY,
            full_name TEXT NOT NULL UNIQUE,
            url TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            language TEXT NOT NULL DEFAULT '',
            stars INTEGER NOT NULL DEFAULT 0,
            license TEXT NOT NULL DEFAULT 'UNKNOWN',
            collection TEXT NOT NULL DEFAULT 'Genel',
            summary_json TEXT NOT NULL DEFAULT '{}',
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS fusions (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            repo_names_json TEXT NOT NULL,
            result_json TEXT NOT NULL,
            prd_markdown TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        PRAGMA user_version = 1;
        ",
    )
    .map_err(|e| {
        tl!(
            "Veritabanı tablo oluşturma hatası: {}",
            "Database table creation error: {}",
            e
        )
    })?;
    Ok(())
}

fn open_conn() -> Result<Connection, String> {
    Connection::open(db_path())
        .map_err(|e| tl!("Veritabanı açılamadı: {}", "Could not open database: {}", e))
}

pub fn upsert_repo(repo: &SavedRepo) -> Result<(), String> {
    let conn = open_conn()?;
    conn.execute(
        "INSERT INTO repos (id, full_name, url, description, language, stars, license, collection, summary_json, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT(full_name) DO UPDATE SET
           url=excluded.url,
           description=excluded.description,
           language=excluded.language,
           stars=excluded.stars,
           license=excluded.license,
           collection=excluded.collection,
           summary_json=excluded.summary_json,
           updated_at=excluded.updated_at",
        params![
            repo.id,
            repo.full_name,
            repo.url,
            repo.description,
            repo.language,
            repo.stars,
            repo.license,
            repo.collection,
            repo.summary_json,
            repo.updated_at
        ],
    )
    .map_err(|e| format!("Repo kaydedilemedi: {}", e))?;
    Ok(())
}

pub fn list_repos() -> Result<Vec<SavedRepo>, String> {
    let conn = open_conn()?;
    let mut stmt = conn
        .prepare("SELECT id, full_name, url, description, language, stars, license, collection, summary_json, updated_at FROM repos ORDER BY updated_at DESC")
        .map_err(|e| tl!("Sorgu hatası: {}", "Query error: {}", e))?;
    let rows = stmt
        .query_map([], |row| {
            Ok(SavedRepo {
                id: row.get(0)?,
                full_name: row.get(1)?,
                url: row.get(2)?,
                description: row.get(3)?,
                language: row.get(4)?,
                stars: row.get(5)?,
                license: row.get(6)?,
                collection: row.get(7)?,
                summary_json: row.get(8)?,
                updated_at: row.get(9)?,
            })
        })
        .map_err(|e| tl!("Repo listeleme hatası: {}", "Repo listing error: {}", e))?;

    // Bozuk tek satir tum listeyi dusurmesin.
    Ok(rows.flatten().collect())
}

pub fn delete_repo(full_name: &str) -> Result<(), String> {
    let conn = open_conn()?;
    conn.execute("DELETE FROM repos WHERE full_name = ?1", params![full_name])
        .map_err(|e| format!("Repo silinemedi: {}", e))?;
    Ok(())
}

pub fn save_fusion(fusion: &SavedFusion) -> Result<(), String> {
    let conn = open_conn()?;
    let repo_names_json = serde_json::to_string(&fusion.repo_names).unwrap_or_else(|_| "[]".into());
    conn.execute(
        "INSERT OR REPLACE INTO fusions (id, title, repo_names_json, result_json, prd_markdown, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            fusion.id,
            fusion.title,
            repo_names_json,
            fusion.result_json,
            fusion.prd_markdown,
            fusion.created_at
        ],
    )
    .map_err(|e| tl!("Füzyon kaydedilemedi: {}", "Could not save fusion: {}", e))?;
    Ok(())
}

pub fn list_fusions() -> Result<Vec<SavedFusion>, String> {
    let conn = open_conn()?;
    let mut stmt = conn
        .prepare("SELECT id, title, repo_names_json, result_json, prd_markdown, created_at FROM fusions ORDER BY created_at DESC")
        .map_err(|e| tl!("Sorgu hatası: {}", "Query error: {}", e))?;
    let rows = stmt
        .query_map([], |row| {
            let names_str: String = row.get(2)?;
            let repo_names: Vec<String> = serde_json::from_str(&names_str).unwrap_or_default();
            Ok(SavedFusion {
                id: row.get(0)?,
                title: row.get(1)?,
                repo_names,
                result_json: row.get(3)?,
                prd_markdown: row.get(4)?,
                created_at: row.get(5)?,
            })
        })
        .map_err(|e| tl!("Füzyon listeleme hatası: {}", "Fusion listing error: {}", e))?;

    // Bozuk tek satir tum listeyi dusurmesin.
    Ok(rows.flatten().collect())
}

pub fn delete_fusion(id: &str) -> Result<(), String> {
    let conn = open_conn()?;
    conn.execute("DELETE FROM fusions WHERE id = ?1", params![id])
        .map_err(|e| tl!("Füzyon silinemedi: {}", "Could not delete fusion: {}", e))?;
    Ok(())
}

pub fn get_setting(key: &str) -> Result<Option<String>, String> {
    let conn = open_conn()?;
    let mut stmt = conn
        .prepare("SELECT value FROM settings WHERE key = ?1")
        .map_err(|e| tl!("Ayar okuma hatası: {}", "Settings read error: {}", e))?;
    let mut rows = stmt
        .query(params![key])
        .map_err(|e| tl!("Ayar sorgu hatası: {}", "Settings query error: {}", e))?;
    if let Some(row) = rows.next().map_err(|e| e.to_string())? {
        Ok(Some(row.get(0).map_err(|e| e.to_string())?))
    } else {
        Ok(None)
    }
}

pub fn set_setting(key: &str, value: &str) -> Result<(), String> {
    let conn = open_conn()?;
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        params![key, value],
    )
    .map_err(|e| format!("Ayar kaydedilemedi: {}", e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_roundtrip() {
        let dir = std::env::temp_dir().join(format!("repofusion-test-{}", uuid::Uuid::new_v4()));
        std::env::set_var("REPOFUSION_DATA_DIR", &dir);
        init_db().unwrap();
        init_db().unwrap(); // idempotent

        let mut repo = SavedRepo {
            id: "1".into(),
            full_name: "a/b".into(),
            url: "https://github.com/a/b".into(),
            description: "d".into(),
            language: "Rust".into(),
            stars: 3,
            license: "MIT".into(),
            collection: "Genel".into(),
            summary_json: "{}".into(),
            updated_at: "2026-01-01T00:00:00Z".into(),
        };
        upsert_repo(&repo).unwrap();
        repo.id = "2".into();
        repo.stars = 5;
        upsert_repo(&repo).unwrap();
        let repos = list_repos().unwrap();
        assert_eq!(repos.len(), 1);
        assert_eq!(repos[0].stars, 5);

        let f = SavedFusion {
            id: "f1".into(),
            title: "T".into(),
            repo_names: vec!["a/b".into()],
            result_json: "{}".into(),
            prd_markdown: String::new(),
            created_at: "2026-01-01T00:00:00Z".into(),
        };
        save_fusion(&f).unwrap();
        assert_eq!(list_fusions().unwrap()[0].repo_names, vec!["a/b"]);
        set_setting("k", "v").unwrap();
        assert_eq!(get_setting("k").unwrap().as_deref(), Some("v"));
        delete_fusion("f1").unwrap();
        delete_repo("a/b").unwrap();
        assert!(list_fusions().unwrap().is_empty());
        assert!(list_repos().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
