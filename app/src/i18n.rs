use rusqlite::{params, Connection};
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};
use tauri::{AppHandle, Emitter, Manager};

include!(concat!(env!("OUT_DIR"), "/generated_locales.rs"));

static CURRENT_LANG: OnceLock<RwLock<String>> = OnceLock::new();
static CACHE: OnceLock<RwLock<HashMap<String, HashMap<String, String>>>> = OnceLock::new();
static DB_PATH: OnceLock<PathBuf> = OnceLock::new();

#[derive(Serialize)]
pub struct LanguageInfo {
    pub code: &'static str,
    pub name: &'static str,
}

fn current_lang() -> &'static RwLock<String> {
    CURRENT_LANG.get_or_init(|| RwLock::new("id".to_string()))
}

fn cache() -> &'static RwLock<HashMap<String, HashMap<String, String>>> {
    CACHE.get_or_init(|| {
        let mut map = HashMap::new();
        // Muat 'en' (fallback) dan 'id' (default) ke RAM saat awal
        for lang in ["en", "id"] {
            if let Some(parsed) = parse_locale(lang) {
                map.insert(lang.to_string(), parsed);
            }
        }
        RwLock::new(map)
    })
}

fn parse_locale(lang: &str) -> Option<HashMap<String, String>> {
    LOCALES
        .binary_search_by_key(&lang, |&(code, _, _)| code)
        .ok()
        .and_then(|idx| serde_json::from_str::<HashMap<String, String>>(LOCALES[idx].2).ok())
}

pub fn init_i18n_db(app: &AppHandle) {
    let mut path = app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from("."));
    let _ = std::fs::create_dir_all(&path);
    path.push("vibrowse.db");

    if let Ok(conn) = Connection::open(&path) {
        let _ = conn.pragma_update(None, "journal_mode", "WAL");
        let _ = conn.execute(
            "CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            )",
            [],
        );

        let saved_lang: Result<String, _> = conn.query_row(
            "SELECT value FROM app_settings WHERE key = 'language'",
            [],

            |row| row.get(0),
        );

        if let Ok(lang) = saved_lang {
            if LOCALES.binary_search_by_key(&lang.as_str(), |&(code, _, _)| code).is_ok() {
                let _ = get_translations(lang.clone());
                if let Ok(mut w) = current_lang().write() {
                    *w = lang;
                }
            }
        }
    }

    let _ = DB_PATH.set(path);
}

fn save_language_to_db(lang: &str) {
    if let Some(path) = DB_PATH.get() {
        if let Ok(conn) = Connection::open(path) {
            let _ = conn.execute(
                "INSERT INTO app_settings (key, value) VALUES ('language', ?1)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![lang],
            );
        }
    }
}

#[tauri::command]
pub fn get_current_language() -> String {
    current_lang()
        .read()
        .map(|l| l.clone())
        .unwrap_or_else(|_| "id".to_string())
}

#[tauri::command]
pub fn get_available_languages() -> Vec<LanguageInfo> {
    LOCALES
        .iter()
        .map(|&(code, name, _)| LanguageInfo { code, name })
        .collect()
}

#[tauri::command]
pub fn get_translations(lang: String) -> HashMap<String, String> {
    if let Ok(r) = cache().read() {
        if let Some(dict) = r.get(&lang) {
            return dict.clone();
        }
    }

    if let Some(parsed) = parse_locale(&lang) {
        if let Ok(mut w) = cache().write() {
            w.insert(lang, parsed.clone());
        }
        return parsed;
    }

    HashMap::new()
}

#[tauri::command]
pub fn set_language(app: AppHandle, lang: String) {
    if LOCALES.binary_search_by_key(&lang.as_str(), |&(code, _, _)| code).is_err() {
        return;
    }

    let _ = get_translations(lang.clone());

    if let Ok(mut w) = current_lang().write() {
        *w = lang.clone();
    }

    save_language_to_db(&lang);
    let _ = app.emit("language-changed", lang);
}

#[allow(dead_code)]
pub fn t(key: &str) -> String {
    let lang = get_current_language();

    if let Ok(r) = cache().read() {
        if let Some(dict) = r.get(&lang) {
            if let Some(val) = dict.get(key) {
                return val.clone();
            }
        }
        if let Some(en) = r.get("en") {
            if let Some(val) = en.get(key) {
                return val.clone();
            }
        }
    }

    key.to_string()
}