use crate::adblock::{AdBlocker, AdblockStatusDto};
use crate::downloader::{DetectedMedia, DownloadManager};
use crate::single_instance::SingleInstanceGuard;
use crate::storage::{BrowserSettings, Storage};
use crate::updater::UpdateInfo;
use crate::util::extract_host;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub const MAIN_WINDOW_ID: &str = "main";
pub const NEWTAB_URL: &str = "vibrowse://newtab";
pub const DOWNLOADS_URL: &str = "vibrowse://downloads";
pub const ABOUT_URL: &str = "vibrowse://about";
pub const TOP_BAR_BASE_HEIGHT: f64 = 84.0;
pub const BOOKMARKS_BAR_HEIGHT: f64 = 30.0;
pub const DEFAULT_BANNER_HEIGHT: f64 = 34.0;
pub const SIDE_PANEL_WIDTH: f64 = 360.0;

pub fn is_internal_url(url: &str) -> bool {
    url == NEWTAB_URL || url == DOWNLOADS_URL || url == ABOUT_URL
}

pub fn tab_label(tab_id: &str) -> String {
    format!("tab-{}", tab_id)
}

pub fn chrome_label(window_id: &str) -> String {
    if window_id == MAIN_WINDOW_ID {
        "chrome".to_string()
    } else {
        format!("chrome-{}", window_id)
    }
}

pub fn panel_label(window_id: &str) -> String {
    if window_id == MAIN_WINDOW_ID {
        "panel".to_string()
    } else {
        format!("panel-{}", window_id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabDto {
    pub id: String,
    pub title: String,
    pub url: String,
    pub favicon: String,
    pub is_incognito: bool,
    pub is_sleeping: bool,
    pub is_loading: bool,
    pub pinned: bool,
    pub zoom: f64,
    pub is_bookmarked: bool,
    pub last_blocked_popup: Option<String>,
    pub detected_media: Vec<DetectedMedia>,
}

pub struct TabRecord {
    pub id: String,
    pub window_id: String,
    pub title: String,
    pub url: String,
    pub is_incognito: bool,
    pub is_sleeping: bool,
    pub is_loading: bool,
    pub is_playing_audio: bool,
    pub pinned: bool,
    pub zoom: f64,
    pub last_active: Instant,
    pub has_webview: bool,
    pub last_blocked_popup: Option<String>,
    pub detected_media: Vec<DetectedMedia>,
}

impl TabRecord {
    pub fn webview_label(&self) -> String {
        tab_label(&self.id)
    }

    pub fn to_dto(&self, is_bookmarked: bool) -> TabDto {
        let favicon = if self.url.starts_with("http://") || self.url.starts_with("https://") {
            extract_host(&self.url)
                .map(|h| format!("https://www.google.com/s2/favicons?domain={}&sz=32", h))
                .unwrap_or_default()
        } else {
            String::new()
        };
        TabDto {
            id: self.id.clone(),
            title: self.title.clone(),
            url: self.url.clone(),
            favicon,
            is_incognito: self.is_incognito,
            is_sleeping: self.is_sleeping,
            is_loading: self.is_loading,
            pinned: self.pinned,
            zoom: self.zoom,
            is_bookmarked,
            last_blocked_popup: self.last_blocked_popup.clone(),
            detected_media: self.detected_media.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ClosedTab {
    pub url: String,
    pub is_incognito: bool,
}

#[derive(Debug, Clone)]
pub struct WindowState {
    pub id: String,
    pub active_tab_id: Option<String>,
    pub active_panel: Option<String>,
    pub is_fullscreen: bool,
    pub closed_tabs: Vec<ClosedTab>,
}

impl WindowState {
    pub fn new(id: String) -> Self {
        Self {
            id,
            active_tab_id: None,
            active_panel: None,
            is_fullscreen: false,
            closed_tabs: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserSnapshot {
    pub window_id: String,
    pub tabs: Vec<TabDto>,
    pub active_tab_id: Option<String>,
    pub active_panel: Option<String>,
    pub settings: BrowserSettings,
    pub adblock_blocked_count: u64,
    pub adblock_status: AdblockStatusDto,
    pub sleeping_tabs_count: usize,
    pub active_webviews_count: usize,
    pub estimated_ram_saved_mb: usize,
    pub is_fullscreen: bool,
    pub is_default_browser: bool,
    pub show_default_banner: bool,
    pub available_update: Option<UpdateInfo>,
    pub show_update_banner: bool,
    pub update_downloading: bool,
    pub update_progress: u8,
}

pub struct InnerState {
    pub windows: Vec<WindowState>,
    pub tabs: Vec<TabRecord>,
    pub settings: BrowserSettings,
    pub is_default_browser: bool,
    pub show_default_banner: bool,
    pub available_update: Option<UpdateInfo>,
    pub show_update_banner: bool,
    pub update_downloading: bool,
    pub update_progress: u8,
}

impl InnerState {
    pub fn tab(&self, id: &str) -> Option<&TabRecord> {
        self.tabs.iter().find(|t| t.id == id)
    }

    pub fn tab_mut(&mut self, id: &str) -> Option<&mut TabRecord> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    pub fn tab_window_id(&self, tab_id: &str) -> Option<String> {
        self.tab(tab_id).map(|t| t.window_id.clone())
    }

    pub fn window(&self, win_id: &str) -> Option<&WindowState> {
        self.windows.iter().find(|w| w.id == win_id)
    }

    pub fn window_mut(&mut self, win_id: &str) -> Option<&mut WindowState> {
        self.windows.iter_mut().find(|w| w.id == win_id)
    }

    pub fn window_ids(&self) -> Vec<String> {
        self.windows.iter().map(|w| w.id.clone()).collect()
    }

    pub fn default_window_id(&self) -> Option<String> {
        self.windows.last().map(|w| w.id.clone())
    }

    pub fn is_tab_active_in_any_window(&self, tab_id: &str) -> bool {
        self.windows
            .iter()
            .any(|w| w.active_tab_id.as_deref() == Some(tab_id))
    }
}

pub struct AppState {
    pub inner: Mutex<InnerState>,
    pub storage: Arc<Storage>,
    pub adblock: AdBlocker,
    pub dm: DownloadManager,
    pub single_instance: SingleInstanceGuard,
    pub app_data_dir: PathBuf,
}

impl AppState {
    pub fn new(
        storage: Storage,
        app_data_dir: PathBuf,
        single_instance: SingleInstanceGuard,
    ) -> Self {
        let storage = Arc::new(storage);
        let settings = storage.load_settings();
        let is_default = crate::default_browser::is_default_browser();
        let show_banner = settings.check_default_browser && !is_default;
        Self {
            inner: Mutex::new(InnerState {
                windows: Vec::new(),
                tabs: Vec::new(),
                settings,
                is_default_browser: is_default,
                show_default_banner: show_banner,
                available_update: None,
                show_update_banner: false,
                update_downloading: false,
                update_progress: 0,
            }),
            dm: DownloadManager::new(app_data_dir.clone(), storage.clone()),
            storage,
            adblock: AdBlocker::new(app_data_dir.clone()),
            single_instance,
            app_data_dir,
        }
    }

    /// Returns a dedicated data directory for non-default profiles so cookies/logins are isolated.
    pub fn active_profile_data_dir(&self) -> Option<PathBuf> {
        let id = self
            .inner
            .lock()
            .unwrap()
            .settings
            .active_profile_id
            .clone();
        if id.is_empty() || id == "default" {
            None
        } else {
            let dir = self.app_data_dir.join("profiles").join(id);
            let _ = std::fs::create_dir_all(&dir);
            Some(dir)
        }
    }

    pub fn snapshot_for_window(&self, window_id: &str) -> BrowserSnapshot {
        let bookmarked = self.storage.bookmarked_urls_set();
        let inner = self.inner.lock().unwrap();
        let win = inner.window(window_id);
        let tabs: Vec<TabDto> = inner
            .tabs
            .iter()
            .filter(|t| t.window_id == window_id)
            .map(|t| t.to_dto(bookmarked.contains(&t.url)))
            .collect();
        let sleeping_tabs_count = inner.tabs.iter().filter(|t| t.is_sleeping).count();
        let active_webviews_count = inner
            .tabs
            .iter()
            .filter(|t| t.has_webview && !t.is_sleeping)
            .count();
        BrowserSnapshot {
            window_id: window_id.to_string(),
            tabs,
            active_tab_id: win.and_then(|w| w.active_tab_id.clone()),
            active_panel: win.and_then(|w| w.active_panel.clone()),
            settings: inner.settings.clone(),
            adblock_blocked_count: self.adblock.total_blocked(),
            adblock_status: self.adblock.status(),
            sleeping_tabs_count,
            active_webviews_count,
            estimated_ram_saved_mb: sleeping_tabs_count * 75,
            is_fullscreen: win.map(|w| w.is_fullscreen).unwrap_or(false),
            is_default_browser: inner.is_default_browser,
            show_default_banner: inner.show_default_banner,
            available_update: inner.available_update.clone(),
            show_update_banner: inner.show_update_banner,
            update_downloading: inner.update_downloading,
            update_progress: inner.update_progress,
        }
    }

    pub fn top_bar_height(&self) -> f64 {
        let inner = self.inner.lock().unwrap();
        let mut h = TOP_BAR_BASE_HEIGHT;
        if inner.settings.show_bookmarks_bar {
            h += BOOKMARKS_BAR_HEIGHT;
        }
        if inner.show_default_banner {
            h += DEFAULT_BANNER_HEIGHT;
        }
        if inner.show_update_banner {
            h += DEFAULT_BANNER_HEIGHT;
        }
        h
    }

    pub fn side_panel_width(&self, window_id: &str) -> f64 {
        let inner = self.inner.lock().unwrap();
        if inner
            .window(window_id)
            .and_then(|w| w.active_panel.as_ref())
            .is_some()
        {
            SIDE_PANEL_WIDTH
        } else {
            0.0
        }
    }
}
