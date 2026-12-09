//! The Rune UI: one state struct, event bridge, actions and six views.

use rune::{App, AppSpec, Cx, El, FileDialogOptions, Key, KeyEvent, TextEdit, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec, Tx, col, el, row, text, text_input};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;

use crate::compat::{self, Emitter, Manager, UiEvent};
use crate::design;
use crate::{commands, dump, history, ledger, search_commands, settings, updater, PluckState};

// ---------------------------------------------------------------------------
// Data

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Pluck,
    Queue,
    History,
    Saved,
    Search,
    Settings,
}

impl Screen {
    fn label(self) -> &'static str {
        match self {
            Screen::Pluck => "Pluck",
            Screen::Queue => "Queue",
            Screen::History => "Files",
            Screen::Saved => "Saved",
            Screen::Search => "Search",
            Screen::Settings => "Settings",
        }
    }
}

const SCREENS: [Screen; 6] = [
    Screen::Pluck,
    Screen::Queue,
    Screen::History,
    Screen::Saved,
    Screen::Search,
    Screen::Settings,
];

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Meta {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub title: String,
    pub thumbnail: Option<String>,
    pub duration: Option<f64>,
    #[serde(default)]
    pub heights: Vec<u32>,
    pub entry_count: Option<u64>,
    #[serde(default)]
    pub entries: Vec<String>,
    #[serde(default)]
    pub source: String,
    pub id: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Tile {
    pub url: String,
    pub title: String,
    pub status: String,
    pub meta: Option<Meta>,
    pub selected: bool,
    pub dup: Option<DupView>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: u64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub progress: f64,
    #[serde(default)]
    pub speed: f64,
    #[serde(default)]
    pub eta: f64,
    #[serde(default)]
    pub items: Vec<String>,
    #[serde(default)]
    pub failure_kind: String,
    #[serde(default)]
    pub friendly: String,
    #[serde(default)]
    pub paused: bool,
    #[serde(default)]
    pub done: bool,
    #[serde(default)]
    pub cancelled: bool,
}

#[derive(Clone, Debug)]
pub struct QueueItem {
    pub id: String,
    pub url: String,
    pub title: String,
    pub quality: String,
    pub thumbnail: String,
    pub playlist_mode: bool,
    pub source: String,
    pub added_at: i64,
}

impl QueueItem {
    fn from_value(v: &Value) -> Option<Self> {
        Some(Self {
            id: v.get("itemId").and_then(Value::as_str).unwrap_or_default().to_string(),
            url: v.get("url").and_then(Value::as_str).unwrap_or_default().to_string(),
            title: v.get("title").and_then(Value::as_str).unwrap_or("Untitled").to_string(),
            quality: v.get("quality").and_then(Value::as_str).unwrap_or("480").to_string(),
            thumbnail: v.get("thumbnailUrl").and_then(Value::as_str).unwrap_or_default().to_string(),
            playlist_mode: v.get("playlistMode").and_then(Value::as_bool).unwrap_or(false),
            source: v.get("source").and_then(Value::as_str).unwrap_or_default().to_string(),
            added_at: v.get("addedAt").and_then(Value::as_i64).unwrap_or(0),
        })
    }

    fn to_value(&self) -> Value {
        serde_json::json!({
            "itemId": self.id,
            "url": self.url,
            "title": self.title,
            "quality": self.quality,
            "thumbnailUrl": self.thumbnail,
            "playlistMode": self.playlist_mode,
            "source": self.source,
            "addedAt": self.added_at,
        })
    }
}

#[derive(Clone, Debug)]
pub struct CookieRow {
    pub name: String,
    pub path: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedRow {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub url: String,
    pub thumbnail_url: Option<String>,
    #[serde(default)]
    pub site: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchRow {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    pub poster: Option<String>,
    #[serde(default)]
    pub site: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EpisodeRow {
    #[serde(default)]
    pub number: String,
    #[serde(default)]
    pub id: String,
    pub title: Option<String>,
    #[serde(default)]
    pub selected: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonView {
    pub number: u32,
    #[serde(default)]
    pub episodes: Vec<EpisodeRow>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Detail {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub seasons: Vec<SeasonView>,
}

#[derive(Clone, Debug)]
pub struct SiteRow {
    pub key: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DupView {
    #[serde(default)] pub title: String,
    #[serde(default)] pub file_name: String,
    #[serde(default)] pub source: String,
    pub downloaded_at: Option<i64>,
}

fn from_value<T: DeserializeOwned>(v: &Value) -> Option<T> {
    serde_json::from_value(v.clone()).ok()
}

// ---------------------------------------------------------------------------
// State

pub struct AppState {
    pub settings: settings::Settings,
    pub screen: Screen,
    pub urls: TextEdit,
    pub playlist_mode: bool,
    pub analyzing: bool,
    pub tiles: Vec<Tile>,
    pub jobs: Vec<Job>,
    pub queue: Vec<QueueItem>,
    pub history: Vec<Value>,
    pub history_rows: Vec<Value>,
    pub cookies: Vec<CookieRow>,
    pub cookie_name: TextEdit,
    pub sites: Vec<SiteRow>,
    pub site_index: usize,
    pub translation: usize,
    pub query: TextEdit,
    pub results: Vec<SearchRow>,
    pub detail: Option<Detail>,
    pub season: String,
    pub range: TextEdit,
    pub saved: Vec<SavedRow>,
    pub saved_sites: Vec<String>,
    pub saved_site_index: usize,
    pub youtube_lists: Vec<(String, String)>,
    pub youtube_list_index: usize,
    pub settings_pane: usize,
    pub open_select: Option<String>,
    pub terms_open: bool,
    pub update: Option<updater::UpdateInfo>,
    pub toast: Option<String>,
    pub busy: String,
    pub rx: Option<compat::UiReceiver>,
    pub engine: String,
}

const TRANSLATIONS: [&str; 2] = ["sub", "dup"];

impl AppState {
    pub fn new(rx: compat::UiReceiver) -> Self {
        let settings = settings::load();
        let history = settings::load_records("plucks.json");
        let history_rows = crate::history::history_entries(compat::app_handle())
            .into_iter()
            .filter_map(|h| serde_json::to_value(h).ok())
            .collect();
        let queue = settings::load_records("queue.json")
            .iter()
            .filter_map(QueueItem::from_value)
            .collect();
        let cookies = commands::list_cookies(compat::app_handle())
            .into_iter()
            .map(|c| CookieRow {
                name: c.name,
                path: c.path,
            })
            .collect();
        let terms_open = !settings.terms_accepted;
        Self {
            settings,
            screen: Screen::Pluck,
            urls: TextEdit::new(""),
            playlist_mode: false,
            analyzing: false,
            tiles: Vec::new(),
            jobs: history.iter().filter_map(|v| from_value(v)).collect(),
            queue,
            history,
            history_rows,
            cookies,
            cookie_name: TextEdit::new(""),
            sites: crate::extractors::searchable_sites()
                .into_iter()
                .map(|x| SiteRow {
                    key: x.id,
                    name: x.label,
                })
                .collect(),
            site_index: 0,
            translation: 0,
            query: TextEdit::new(""),
            results: Vec::new(),
            detail: None,
            season: String::new(),
            range: TextEdit::new(""),
            saved: Vec::new(),
            saved_sites: Vec::new(),
            saved_site_index: 0,
            youtube_lists: Vec::new(),
            youtube_list_index: 0,
            settings_pane: 0,
            open_select: None,
            terms_open,
            update: None,
            toast: None,
            busy: String::new(),
            rx: Some(rx),
            engine: "Ready".into(),
        }
    }

    fn persist_settings(&self) {
        let _ = settings::save(&self.settings);
    }

    fn persist_records(&self) {
        let queue: Vec<Value> = self.queue.iter().map(QueueItem::to_value).collect();
        let _ = settings::save_records("queue.json", &queue);
        let _ = settings::save_records("plucks.json", &self.history);
    }

    fn next_job_id(&mut self) -> u64 {
        let id = self.settings.next_job_id;
        self.settings.next_job_id = id + 1;
        id
    }

    fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some(msg.into());
    }
}

// ---------------------------------------------------------------------------
// Actions

fn emit_ui(name: &str, value: Value) {
    let _ = compat::app_handle().emit(name, value);
}

pub fn analyze(s: &mut AppState) {
    let raw = s.urls.text.clone();
    let urls: Vec<String> = raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    if urls.is_empty() {
        s.toast("Paste a video or playlist link first");
        return;
    }
    s.tiles = urls
        .iter()
        .map(|u| Tile {
            url: u.clone(),
            title: u.clone(),
            status: "Analyzing…".into(),
            meta: None,
            selected: true,
            dup: None,
        })
        .collect();
    s.analyzing = true;
    let playlist = s.playlist_mode;
    let browser = s.settings.cookies_browser.clone();
    compat::async_runtime::spawn(async move {
        for (i, url) in urls.iter().enumerate() {
            let result = commands::fetch_metadata(
                compat::app_handle(),
                url.clone(),
                playlist,
                if browser == "none" { None } else { Some(browser.clone()) },
            )
            .await;
            match result {
                Ok(meta) => {
                    let dup = meta.id.as_ref().and_then(|id| {
                        ledger::find_duplicate(
                            compat::app_handle(),
                            id.clone(),
                            std::path::Path::new(&settings::load().dest_dir)
                                .to_string_lossy()
                                .into_owned(),
                        )
                    });
                    emit_ui(
                        "ui://metadata",
                        serde_json::json!({"index": i, "meta": serde_json::to_value(meta).unwrap_or(Value::Null), "dup": serde_json::to_value(dup).unwrap_or(Value::Null)}),
                    );
                }
                Err(e) => emit_ui("ui://meta-error", serde_json::json!({"index": i, "error": e})),
            }
        }
        emit_ui("ui://analyze-done", Value::Null);
    });
}

pub fn start_pluck(s: &mut AppState, allow_duplicate: bool) {
    let selected: Vec<Tile> = s.tiles.iter().filter(|t| t.selected).cloned().collect();
    if selected.is_empty() {
        s.toast("Select at least one analyzed link");
        return;
    }
    let quality = s.settings.quality.clone();
    let dest = s.settings.dest_dir.clone();
    let browser = s.settings.cookies_browser.clone();
    let playlist = s.playlist_mode;
    let parallel = s.settings.download_mode == "parallel";
    let max = s.settings.max_concurrent_downloads.max(1) as usize;

    for tile in selected {
        if !allow_duplicate && tile.dup.is_some() {
            s.toast("Duplicate found — use Download anyway to override");
            continue;
        }
        let id = s.next_job_id();
        let meta = tile.meta.clone();
        let (title, source) = match &meta {
            Some(m) => (m.title.clone(), m.source.clone()),
            None => (tile.title.clone(), String::new()),
        };
        let job = Job {
            id,
            title: title.clone(),
            status: "Queued".into(),
            progress: 0.0,
            speed: 0.0,
            eta: 0.0,
            items: Vec::new(),
            failure_kind: String::new(),
            friendly: String::new(),
            paused: false,
            done: false,
            cancelled: false,
        };
        s.jobs.push(job);
        let url = tile.url.clone();
        let q = quality.clone();
        let d = dest.clone();
        let b = browser.clone();
        compat::async_runtime::spawn(async move {
            if let Err(e) = commands::start_pluck(
                compat::app_handle(),
                compat::app_handle().state::<PluckState>(),
                id,
                url,
                q,
                d,
                playlist,
                if b == "none" { None } else { Some(b) },
                Some(title),
                Some(source),
            )
            .await
            {
                emit_ui("ui://start-error", serde_json::json!({"jobId": id, "error": e}));
            }
        });
    }
    s.persist_settings();
    s.persist_records();
    let _ = (parallel, max);
}

pub fn cancel_job(s: &mut AppState, id: u64) {
    let state: crate::compat::State<PluckState> = compat::app_handle().state();
    let _ = commands::cancel_pluck(state, id);
    if let Some(job) = s.jobs.iter_mut().find(|j| j.id == id) {
        job.status = "Cancelled".into();
        job.cancelled = true;
    }
}

pub fn pause_job(s: &mut AppState, id: u64) {
    let state: crate::compat::State<PluckState> = compat::app_handle().state();
    let _ = commands::pause_pluck(state, id);
}

pub fn retry_job(s: &mut AppState, id: u64) {
    if let Some(job) = s.jobs.iter().find(|j| j.id == id).cloned() {
        let tile = Tile {
            url: String::new(),
            title: job.title.clone(),
            status: String::new(),
            meta: None,
            selected: true,
            dup: None,
        };
        s.tiles = vec![tile];
        s.toast("Use the URL field to re-analyze, then Pluck again");
    }
}

pub fn park_job(s: &mut AppState, id: u64) {
    if let Some(job) = s.jobs.iter().find(|j| j.id == id) {
        let item = QueueItem {
            id: format!("q{}", job.id),
            url: String::new(),
            title: job.title.clone(),
            quality: s.settings.quality.clone(),
            thumbnail: String::new(),
            playlist_mode: s.playlist_mode,
            source: String::new(),
            added_at: now_millis(),
        };
        s.queue.push(item);
        s.persist_records();
        cancel_job(s, id);
    }
}

fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn start_queued(s: &mut AppState, index: usize) {
    if let Some(item) = s.queue.get(index).cloned() {
        s.tiles = vec![Tile {
            url: item.url.clone(),
            title: item.title.clone(),
            status: "Ready".into(),
            meta: None,
            selected: true,
            dup: None,
        }];
        s.screen = Screen::Pluck;
        s.toast("Queued item loaded — review and Pluck");
    }
}

pub fn remove_queued(s: &mut AppState, index: usize) {
    if index < s.queue.len() {
        s.queue.remove(index);
        s.persist_records();
    }
}

pub fn clear_finished(s: &mut AppState) {
    s.jobs.retain(|j| !j.done);
    s.persist_records();
}

pub fn refresh_history(s: &mut AppState) {
    s.history_rows = history::history_entries(compat::app_handle())
        .into_iter()
        .filter_map(|h| serde_json::to_value(h).ok())
        .collect();
}

pub fn run_search(s: &mut AppState) {
    let site = s.sites.get(s.site_index).map(|x| x.key.clone()).unwrap_or_default();
    if site.is_empty() {
        s.toast("No search sites available");
        return;
    }
    let q = s.query.text.clone();
    let tr = TRANSLATIONS[s.translation].to_string();
    s.busy = "Searching…".into();
    compat::async_runtime::spawn(async move {
        let r = search_commands::search_content(site, q, tr).await;
        match r {
            Ok(results) => emit_ui(
                "ui://search",
                serde_json::to_value(results).unwrap_or(Value::Null),
            ),
            Err(e) => emit_ui("ui://search-error", Value::String(e)),
        }
    });
}

pub fn open_detail(s: &mut AppState, id: String) {
    let site = s.sites.get(s.site_index).map(|x| x.key.clone()).unwrap_or_default();
    let tr = TRANSLATIONS[s.translation].to_string();
    s.busy = "Loading episodes…".into();
    compat::async_runtime::spawn(async move {
        match search_commands::get_series_detail(site, id, tr).await {
            Ok(detail) => emit_ui("ui://detail", serde_json::to_value(detail).unwrap_or(Value::Null)),
            Err(e) => emit_ui("ui://search-error", Value::String(e)),
        }
    });
}

pub fn download_selection(s: &mut AppState) {
    let Some(detail) = s.detail.clone() else { return };
    let selected: Vec<search_commands::EpisodeSel> = detail
        .seasons
        .iter()
        .flat_map(|s| s.episodes.iter())
        .filter(|e| e.selected)
        .map(|e| search_commands::EpisodeSel {
            episode: e.number.clone(),
            episode_id: Some(e.id.clone()),
            title: e.title.clone(),
        })
        .collect();
    if selected.is_empty() {
        s.toast("Select at least one episode");
        return;
    }
    let id = s.next_job_id();
    let site = s.sites.get(s.site_index).map(|x| x.key.clone()).unwrap_or_default();
    let show_id = detail.id.clone();
    let title = detail.title.clone();
    let tr = TRANSLATIONS[s.translation].to_string();
    let q = s.settings.quality.clone();
    let dest = s.settings.dest_dir.clone();
    s.jobs.push(Job {
        id,
        title: title.clone(),
        status: "Queued".into(),
        ..Job {
            id: 0,
            title: String::new(),
            status: String::new(),
            progress: 0.0,
            speed: 0.0,
            eta: 0.0,
            items: Vec::new(),
            failure_kind: String::new(),
            friendly: String::new(),
            paused: false,
            done: false,
            cancelled: false,
        }
    });
    compat::async_runtime::spawn(async move {
        let _ = search_commands::start_stream_pluck(
            compat::app_handle(),
            id,
            site,
            show_id,
            title,
            selected,
            tr,
            q,
            dest,
        )
        .await;
    });
}

pub fn load_saved(s: &mut AppState) {
    compat::async_runtime::spawn(async move {
        match crate::bookmarks::list_youtube_lists(compat::app_handle()).await {
            Ok(lists) => emit_ui(
                "ui://lists",
                serde_json::to_value(lists).unwrap_or(Value::Null),
            ),
            Err(_) => {}
        }
    });
    let sites: Option<Vec<String>> = if s.saved_sites.is_empty() {
        None
    } else {
        // The connected-site list can shrink between refreshes when a cookie expires.
        // An unchecked index here used to panic on the UI thread and exit the process.
        s.saved_sites
            .get(s.saved_site_index)
            .map(|site| vec![site.clone()])
    };
    let list = s.youtube_lists.get(s.youtube_list_index).map(|x| x.0.clone());
    compat::async_runtime::spawn(async move {
        match crate::bookmarks::fetch_saved(compat::app_handle(), sites, list).await {
            Ok(snapshot) => emit_ui("ui://saved", serde_json::to_value(snapshot).unwrap_or(Value::Null)),
            Err(e) => emit_ui("ui://saved-error", Value::String(e)),
        }
    });
}

// ---------------------------------------------------------------------------
// Event bridge

pub fn apply_event(s: &mut AppState, event: UiEvent) {
    let p = event.payload;
    match event.name.as_str() {
        "pluck://progress" => {
            if let Some(id) = p.get("jobId").and_then(Value::as_u64) {
                if let Some(j) = s.jobs.iter_mut().find(|j| j.id == id) {
                    j.progress = p.get("percent").and_then(Value::as_f64).unwrap_or(j.progress);
                    j.speed = p.get("speed").and_then(Value::as_f64).unwrap_or(0.0);
                    j.eta = p.get("eta").and_then(Value::as_f64).unwrap_or(0.0);
                    j.status = "Downloading".into();
                }
            }
        }
        "pluck://item-start" => {
            if let Some(id) = p.get("jobId").and_then(Value::as_u64) {
                if let Some(title) = p.get("title").and_then(Value::as_str) {
                    if let Some(j) = s.jobs.iter_mut().find(|j| j.id == id) {
                        j.items.push(title.to_string());
                        j.status = "Downloading".into();
                    }
                }
            }
        }
        "pluck://item-done" => {}
        "pluck://error" => {
            let friendly = p.get("friendly").and_then(Value::as_str).unwrap_or("Download failed").to_string();
            if let Some(id) = p.get("jobId").and_then(Value::as_u64) {
                if let Some(j) = s.jobs.iter_mut().find(|j| j.id == id) {
                    j.friendly = friendly.clone();
                    j.failure_kind = p.get("kind").and_then(Value::as_str).unwrap_or("other").to_string();
                }
            }
            s.toast(friendly);
        }
        "pluck://status" => {
            if let (Some(id), Some(msg)) = (p.get("jobId").and_then(Value::as_u64), p.get("message").and_then(Value::as_str)) {
                if let Some(j) = s.jobs.iter_mut().find(|j| j.id == id) {
                    j.status = msg.to_string();
                }
            }
        }
        "pluck://done" => {
            if let Some(id) = p.get("jobId").and_then(Value::as_u64) {
                if let Some(j) = s.jobs.iter_mut().find(|j| j.id == id) {
                    j.done = true;
                    j.progress = if p.get("ok").and_then(Value::as_bool).unwrap_or(false) { 100.0 } else { j.progress };
                    j.status = if p.get("ok").and_then(Value::as_bool).unwrap_or(false) { "Done" }
                        else if p.get("cancelled").and_then(Value::as_bool).unwrap_or(false) { "Cancelled" }
                        else { "Failed" }.into();
                    j.friendly = p.get("friendly").and_then(Value::as_str).unwrap_or("").to_string();
                }
            }
            refresh_history(s);
            s.persist_records();
        }
        "pluck://paused" => {
            if let Some(id) = p.get("jobId").and_then(Value::as_u64) {
                if let Some(j) = s.jobs.iter_mut().find(|j| j.id == id) {
                    j.paused = true;
                    j.status = "Paused".into();
                }
            }
        }
        "pluck://cookies" => {
            if let Some(file) = p.get("file").and_then(Value::as_str) {
                s.toast(format!("Using cookies: {file}"));
            }
        }
        "ui://metadata" => {
            let i = p.get("index").and_then(Value::as_u64).unwrap_or(0) as usize;
            if let Some(tile) = s.tiles.get_mut(i) {
                tile.meta = from_value(p.get("meta").unwrap_or(&Value::Null));
                tile.dup = from_value(p.get("dup").unwrap_or(&Value::Null));
                tile.status = "Ready".into();
                if let Some(m) = &tile.meta {
                    tile.title = m.title.clone();
                }
            }
        }
        "ui://meta-error" => {
            let i = p.get("index").and_then(Value::as_u64).unwrap_or(0) as usize;
            if let Some(tile) = s.tiles.get_mut(i) {
                tile.status = p.get("error").and_then(Value::as_str).unwrap_or("Failed").to_string();
            }
        }
        "ui://analyze-done" => s.analyzing = false,
        "ui://start-error" => {
            if let Some(msg) = p.get("error").and_then(Value::as_str) {
                s.toast(msg.to_string());
            }
        }
        "ui://search" => s.results = from_value(&p).unwrap_or_default(),
        "ui://search-error" | "ui://saved-error" => {
            s.busy.clear();
            if let Some(msg) = p.as_str() {
                s.toast(msg.to_string());
            }
        }
        "ui://detail" => {
            s.busy.clear();
            s.detail = from_value(&p);
        }
        "ui://saved" => {
            s.saved = p.get("items").and_then(from_value).unwrap_or_default();
            s.saved_sites = p.get("connectedSites").and_then(from_value).unwrap_or_default();
            // A smaller list must not leave a dangling picker selection behind.
            if s.saved_sites.is_empty() {
                s.saved_site_index = 0;
            } else if s.saved_site_index >= s.saved_sites.len() {
                s.saved_site_index = s.saved_sites.len() - 1;
            }
            // The old JS showed per-site fetch failures; dropping them here made an X
            // login expiry look like an empty Saved screen (or an unexplained crash).
            if let Some(failures) = p.get("failures").and_then(|v| v.as_object()) {
                if let Some((site, message)) = failures.iter().next() {
                    s.toast(format!("{site}: {}", message.as_str().unwrap_or("Could not load")));
                }
            }
        }
        "ui://lists" => {
            #[derive(Deserialize)]
            struct List {
                id: String,
                label: String,
            }
            s.youtube_lists = from_value::<Vec<List>>(&p)
                .unwrap_or_default()
                .into_iter()
                .map(|l| (l.id, l.label))
                .collect();
        }
        "ui://update" => s.update = from_value(&p),
        "ui://toast" => {
            if let Some(msg) = p.as_str() {
                s.toast(msg.to_string());
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// View

const QUALITIES: [&str; 8] = ["480", "720", "1080", "1440", "2160", "best", "mp3", "m4a"];
const BROWSERS: [&str; 7] = ["none", "chrome", "edge", "firefox", "brave", "opera", "vivaldi"];
const SETTINGS_PANES: [&str; 5] = ["Downloads", "Updates", "Cookies", "Backup & Restore", "About"];

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let dark = match s.settings.theme_mode.as_str() {
        "dark" => true,
        "light" => false,
        _ => cx.system_dark(),
    };
    let p = design::palette(dark);
    let mut root = col().key("window").w_full().h_full().fill(p.bg);

    // Custom title bar: the brand lockup and version chip.
    root = root.child(
        row()
            .key("titlebar")
            .h(design::space::TITLEBAR)
            .w_full()
            .px(design::space::MD)
            .center_y()
            .fill(p.surface_dim)
            .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
            .child(design::brand(&p, env!("CARGO_PKG_VERSION"))),
    );

    let mut body = row().key("body").grow(1.0).min_h(0.0);

    // Left navigation rail, with the session widget pinned to the bottom.
    let mut rail = col()
        .key("rail")
        .w(design::space::RAIL)
        .h_full()
        .py(design::space::MD)
        .px(design::space::SM)
        .gap(design::space::XS)
        .fill(p.surface_dim)
        .border_sides([0.0, 1.0, 0.0, 0.0], p.border);
    for screen in SCREENS {
        let badge = match screen {
            Screen::Queue => s.queue.len(),
            _ => 0,
        };
        rail = rail.child(nav_item(&p, screen, s.screen == screen, badge));
    }
    rail = rail.child(el().grow(1.0));
    rail = rail.child(rail_widget(s, &p));
    body = body.child(rail);

    // Main column: page header, screen content.
    let mut main = col().grow(1.0).min_w(0.0).fill(p.bg);
    main = main.child(page_header(s, &p));
    let content = match s.screen {
        Screen::Pluck => pluck_view(s, p),
        Screen::Queue => queue_view(s, p),
        Screen::History => history_view(s, p),
        Screen::Saved => saved_view(s, p),
        Screen::Search => search_view(s, p),
        Screen::Settings => settings_view(s, p),
    };
    main = main.child(
        col()
            .key("content")
            .grow(1.0)
            .min_h(0.0)
            .px(design::space::LG)
            .py(design::space::MD)
            .gap(design::space::MD)
            .scroll(rune::ScrollSpec { stick_bottom: false })
            .child(content),
    );
    body = body.child(main);
    root = root.child(body);

    // Status bar.
    let active = s.jobs.iter().filter(|j| !j.done).count();
    root = root.child(
        row()
            .key("statusbar")
            .h(design::space::STATUS)
            .w_full()
            .px(design::space::MD)
            .center_y()
            .justify_between()
            .fill(p.surface_dim)
            .border_sides([1.0, 0.0, 0.0, 0.0], p.border)
            .child(
                row()
                    .key("engine")
                    .gap(design::space::SM)
                    .center_y()
                    .child(design::dot(p.secondary, 7.0))
                    .child(text(if s.busy.is_empty() { s.engine.clone() } else { s.busy.clone() }).font(design::type_::META).color(p.text_secondary))
                    .child(text(format!("{active} active")).font(design::type_::META).color(p.text_secondary))
                    .child(text("·".to_string()).font(design::type_::META).color(p.text_muted))
                    .child(text(s.settings.dest_dir.clone()).font(design::type_::META).color(p.text_muted).shrink()),
            )
            .child(text("yt-dlp · ffmpeg".to_string()).font(design::type_::META).color(p.text_muted)),
    );

    if let Some(msg) = &s.toast {
        root = root.child(
            el()
                .key("toast")
                .absolute(design::space::MD, 48.0)
                .max_w(460.0)
                .px(design::space::MD)
                .py(design::space::SM)
                .radius(design::radius::XL)
                .fill(p.surface_high)
                .border(1.0, p.outline)
                .shadow(0.0, 12.0, p.shadow)
                .child(text(msg.clone()).font(design::type_::BODY).color(p.text)),
        );
    }
    if s.terms_open {
        root = root.child(terms_dialog(p));
    }
    if s.update.is_some() {
        root = root.child(update_banner(s, p));
    }
    root
}

fn page_header(s: &AppState, p: &design::Palette) -> El {
    let (title, pill) = match s.screen {
        Screen::Pluck => ("Pluck", Some(("Transfer hub".to_string(), design::Tone::Secondary))),
        Screen::Queue => ("Queue", Some((format!("{} waiting", s.queue.len()), design::Tone::Tertiary))),
        Screen::History => ("Files", Some((format!("{} downloads", s.history_rows.len()), design::Tone::Secondary))),
        Screen::Saved => ("Saved", Some((format!("{} bookmarks", s.saved.len()), design::Tone::Tertiary))),
        Screen::Search => ("Discover", Some(("Search & quick sites".to_string(), design::Tone::Primary))),
        Screen::Settings => ("Settings", None),
    };
    let mut header = row()
        .key("page-header")
        .h(design::space::HEADER)
        .w_full()
        .px(design::space::LG)
        .center_y()
        .gap(design::space::MD)
        .fill(p.surface_dim)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
        .child(text(title.to_string()).font(design::type_::PAGE).color(p.text));
    if let Some((label, tone)) = pill {
        header = header.child(design::pill(p, &label, tone));
    }
    header
}

fn nav_item(p: &design::Palette, screen: Screen, active: bool, badge: usize) -> El {
    let mut item = el()
        .key(format!("nav-{:?}", screen))
        .role("button")
        .label(screen.label())
        .focusable(true)
        .h(44.0)
        .px(design::space::SM)
        .center_y()
        .gap(design::space::SM)
        .radius(design::radius::XL)
        .fill(if active { p.primary_container } else { p.surface_dim })
        .border(1.0, if active { p.primary.alpha(0.4) } else { p.surface_dim })
        .hover(p.hover)
        .on_press(move |s: &mut AppState| {
            s.screen = screen;
            s.open_select = None;
        })
        .child(
            text(screen.label().to_string())
                .font(design::type_::LABEL)
                .color(if active { p.on_primary_container } else { p.text_secondary })
                .grow(1.0),
        );
    if badge > 0 {
        item = item.child(design::pill(p, &badge.to_string(), design::Tone::Tertiary));
    }
    item
}

/// Bottom of the rail: honest session data instead of Stitch's storage meter,
/// which has no cross-platform free-space source in std.
fn rail_widget(s: &AppState, p: &design::Palette) -> El {
    let active = s.jobs.iter().filter(|j| !j.done).count();
    design::card(p)
        .key("rail-session")
        .w_full()
        .padding(design::space::SM)
        .gap(design::space::SM)
        .child(design::section_label(p, "Session"))
        .child(
            row().justify_between().center_y()
                .child(text("Active".to_string()).font(design::type_::META).color(p.text_secondary))
                .child(text(active.to_string()).font(design::type_::NUMERIC).color(p.text)),
        )
        .child(
            row().justify_between().center_y()
                .child(text("Queue".to_string()).font(design::type_::META).color(p.text_secondary))
                .child(text(s.queue.len().to_string()).font(design::type_::NUMERIC).color(p.text)),
        )
        .child(design::progress(p, if active > 0 { 0.5 } else { 0.0 }, 6.0))
        .child(
            text(s.settings.dest_dir.clone())
                .font(design::type_::META)
                .color(p.text_muted)
                .max_w(200.0),
        )
}

fn section_title(title: &str, p: &design::Palette) -> El {
    text(title.to_string())
        .key("section-title")
        .font(design::type_::PAGE)
        .color(p.text)
}

#[derive(Clone, Copy, PartialEq)]
enum Btn {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

fn button(
    key: &'static str,
    label: &str,
    p: &design::Palette,
    kind: Btn,
    action: impl Fn(&mut AppState) + 'static,
) -> El {
    let (fill, ink, border) = match kind {
        Btn::Primary => (p.primary, p.on_primary, p.primary),
        Btn::Secondary => (p.surface_container, p.text, p.outline),
        Btn::Ghost => (rune::Color::TRANSPARENT, p.text_secondary, rune::Color::TRANSPARENT),
        Btn::Danger => (p.error_container, p.error, p.error.alpha(0.4)),
    };
    let hover = match kind {
        Btn::Primary => p.primary_hover,
        Btn::Danger => p.error.alpha(0.12),
        _ => p.hover,
    };
    el()
        .key(key)
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .h(44.0)
        .px(design::space::MD)
        .center()
        .radius(design::radius::LG)
        .fill(fill)
        .border(1.0, border)
        .hover(hover)
        .press(p.press)
        .on_press(action)
        .child(text(label.to_string()).font(design::type_::BUTTON).color(ink).a11y_hidden())
}

fn button_tx(
    key: &'static str,
    label: &str,
    p: &design::Palette,
    kind: Btn,
    action: impl Fn(&mut AppState, &mut Tx) + 'static,
) -> El {
    let (fill, ink, border) = match kind {
        Btn::Primary => (p.primary, p.on_primary, p.primary),
        Btn::Secondary => (p.surface_container, p.text, p.outline),
        Btn::Ghost => (rune::Color::TRANSPARENT, p.text_secondary, rune::Color::TRANSPARENT),
        Btn::Danger => (p.error_container, p.error, p.error.alpha(0.4)),
    };
    el()
        .key(key)
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .h(44.0)
        .px(design::space::MD)
        .center()
        .radius(design::radius::LG)
        .fill(fill)
        .border(1.0, border)
        .hover(p.hover)
        .press(p.press)
        .on_press_tx(action)
        .child(text(label.to_string()).font(design::type_::BUTTON).color(ink).a11y_hidden())
}

fn picker(
    key: &'static str,
    label: &str,
    options: &[&str],
    current: usize,
    is_open: bool,
    p: design::Palette,
    choose: impl Fn(&mut AppState, usize) + Clone + 'static,
) -> El {
    let shown = options.get(current).copied().unwrap_or("");
    let mut stack = col().key(key).gap(design::space::XS);
    stack = stack.child(
        el()
            .key(format!("{key}-trigger"))
            .role("button")
            .label(label.to_string())
            .h(44.0)
            .px(design::space::MD)
            .center_y()
            .justify_between()
            .gap(design::space::SM)
            .radius(design::radius::LG)
            .fill(p.surface_container)
            .border(1.0, p.outline)
            .hover(p.hover)
            .on_press(move |s: &mut AppState| {
                s.open_select = if s.open_select.as_deref() == Some(key) {
                    None
                } else {
                    Some(key.to_string())
                };
            })
            .child(text(shown.to_string()).font(design::type_::LABEL).color(p.text))
            .child(text("▾".to_string()).font(design::type_::META).color(p.text_muted)),
    );
    if is_open {
        let mut list = col()
            .key(format!("{key}-options"))
            .gap(1.0)
            .padding(design::space::XS)
            .radius(design::radius::XL)
            .fill(p.surface_high)
            .border(1.0, p.outline)
            .shadow(4.0, 16.0, p.shadow);
        for (i, opt) in options.iter().enumerate() {
            let o = (*opt).to_string();
            let choose = choose.clone();
            list = list.child(
                el()
                    .key(format!("{key}-opt-{i}"))
                    .role("option")
                    .label(o.clone())
                    .h(32.0)
                    .px(design::space::SM)
                    .center_y()
                    .radius(design::radius::MD)
                    .fill(if i == current { p.primary_container } else { p.surface_high })
                    .hover(p.hover)
                    .on_press(move |s: &mut AppState| {
                        choose(s, i);
                        s.open_select = None;
                    })
                    .child(text(o).font(design::type_::LABEL).color(p.text)),
            );
        }
        stack = stack.child(list);
    }
    stack
}

fn pluck_view(s: &AppState, p: design::Palette) -> El {
    let mut root = col()
        .key("view-pluck")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(design::space::MD);

    // URL card.
    let mut input_card = design::card(&p)
        .key("input-card")
        .w_full()
        .padding(design::space::MD)
        .gap(design::space::SM);
    input_card = input_card
        .child(
            row().justify_between().items_center()
                .child(text("Video or playlist URLs".to_string()).font(design::type_::TITLE).color(p.text))
                .child(text("YouTube · X · TikTok · Instagram · 1,000+ sites".to_string()).font(design::type_::META).color(p.text_secondary)),
        )
        .child(
            text_input(&s.urls, design::type_::BODY)
                .key("urls")
                .placeholder("Paste one or more video or playlist links…", p.text_muted)
                .w_full()
                .h(96.0)
                .padding(design::space::SM)
                .radius(design::radius::XL)
                .fill(p.surface_container)
                .border(1.0, p.outline)
                .color(p.text)
                .on_edit(|s: &mut AppState| &mut s.urls),
        )
        .child(
            row()
                .key("input-actions")
                .gap(design::space::SM)
                .items_center()
                .child(
                    el()
                        .key("playlist")
                        .role("switch")
                        .label("Playlist")
                        .checked(s.playlist_mode)
                        .focusable(true)
                        .h(44.0)
                        .px(design::space::MD)
                        .center_y()
                        .radius(design::radius::LG)
                        .fill(if s.playlist_mode { p.primary_container } else { p.surface_container })
                        .border(1.0, if s.playlist_mode { p.primary.alpha(0.4) } else { p.outline })
                        .on_press(|s: &mut AppState| s.playlist_mode = !s.playlist_mode)
                        .child(
                            text("Playlist".to_string())
                                .font(design::type_::LABEL)
                                .color(if s.playlist_mode { p.on_primary_container } else { p.text }),
                        ),
                )
                .child(el().grow(1.0))
                .child(button("clear-input", "Clear", &p, Btn::Ghost, |s: &mut AppState| s.urls.clear()))
                .child(button("analyze", "Analyze", &p, Btn::Secondary, analyze)),
        );
    root = root.child(input_card);

    // Analysis results.
    if !s.tiles.is_empty() {
        let mut grid = col().key("tiles").gap(design::space::SM);
        for (i, tile) in s.tiles.iter().enumerate() {
            let selected = tile.selected;
            let status = tile.status.clone();
            let title = tile.title.clone();
            let kind = tile.meta.as_ref().map(|m| m.kind.clone()).unwrap_or_default();
            grid = grid.child(
                row()
                    .key(format!("tile-{i}"))
                    .h(56.0)
                    .px(design::space::SM)
                    .gap(design::space::SM)
                    .items_center()
                    .radius(design::radius::XL)
                    .fill(if selected { p.primary_container } else { p.surface })
                    .border(1.0, if selected { p.primary.alpha(0.4) } else { p.border })
                    .hover(p.hover)
                    .on_press(move |s: &mut AppState| s.tiles[i].selected = !s.tiles[i].selected)
                    .child(design::tile(&p, if kind.contains("playlist") { "≡" } else { "▶" }, design::Tone::Primary, 36.0))
                    .child(
                        col().grow(1.0).shrink().gap(2.0)
                            .child(text(title).font(design::type_::TITLE).color(p.text))
                            .child(text(status).font(design::type_::META).color(p.text_secondary)),
                    )
                    .child(
                        el()
                            .key(format!("tile-check-{i}"))
                            .size(18.0, 18.0)
                            .radius(design::radius::SM)
                            .border(1.0, if selected { p.primary } else { p.outline })
                            .fill(if selected { p.primary } else { rune::Color::TRANSPARENT })
                            .center()
                            .child(text((if selected { "✓" } else { "" }).to_string()).font(design::type_::META).color(p.on_primary)),
                    ),
            );
        }
        root = root.child(grid);
        let has_dup = s.tiles.iter().any(|x| x.dup.is_some());
        if has_dup {
            root = root.child(
                row()
                    .key("dup-banner")
                    .gap(design::space::SM)
                    .items_center()
                    .padding(design::space::SM)
                    .radius(design::radius::XL)
                    .fill(p.tertiary_container)
                    .border(1.0, p.tertiary.alpha(0.4))
                    .child(text("A duplicate was found in your library.".to_string()).font(design::type_::LABEL).color(p.on_tertiary_container).grow(1.0))
                    .child(button("download-anyway", "Download anyway", &p, Btn::Secondary, |s: &mut AppState| start_pluck(s, true))),
            );
        }
        root = root.child(
            row()
                .key("quality-row")
                .gap(design::space::SM)
                .items_center()
                .child(picker("quality", "Quality", &QUALITIES, quality_index(&s.settings.quality), s.open_select.as_deref() == Some("quality"), p, |s, i| {
                    s.settings.quality = QUALITIES[i].to_string();
                    s.persist_settings();
                }))
                .child(picker("browser", "Browser cookies", &BROWSERS, browser_index(&s.settings.cookies_browser), s.open_select.as_deref() == Some("browser"), p, |s, i| {
                    s.settings.cookies_browser = BROWSERS[i].to_string();
                    s.persist_settings();
                }))
                .child(button_tx("browse", "Destination…", &p, Btn::Secondary, browse_destination))
                .child(el().grow(1.0))
                .child(button("pluck", "Pluck", &p, Btn::Primary, |s: &mut AppState| start_pluck(s, false))),
        );
        root = root.child(
            text(format!("Destination: {}", s.settings.dest_dir))
                .font(design::type_::META)
                .color(p.text_secondary),
        );
    }

    // Transfers.
    let mut transfers = col().key("downloads").gap(design::space::SM);
    transfers = transfers.child(
        row().justify_between().items_center()
            .child(design::section_label(&p, "Active transfers"))
            .child(
                row().gap(design::space::SM).items_center()
                    .child(design::pill(&p, &format!("{} active", s.jobs.iter().filter(|j| !j.done).count()), design::Tone::Secondary))
                    .child(button("clear-finished", "Clear finished", &p, Btn::Ghost, clear_finished)),
            ),
    );
    if s.jobs.is_empty() {
        transfers = transfers.child(
            design::card(&p)
                .key("downloads-empty")
                .w_full()
                .padding(design::space::LG)
                .items_center()
                .gap(design::space::SM)
                .child(design::tile(&p, "↓", design::Tone::Primary, 44.0))
                .child(text("No transfers yet".to_string()).font(design::type_::TITLE).color(p.text))
                .child(text("Analyze a link above to start a download.".to_string()).font(design::type_::META).color(p.text_secondary)),
        );
    }
    for j in s.jobs.iter().rev() {
        let (id, title, status, progress, friendly, paused, done) =
            (j.id, j.title.clone(), j.status.clone(), j.progress, j.friendly.clone(), j.paused, j.done);
        let tone = if done {
            if status == "Failed" { design::Tone::Danger } else { design::Tone::Success }
        } else if paused {
            design::Tone::Tertiary
        } else if status == "Queued" {
            design::Tone::Tertiary
        } else {
            design::Tone::Secondary
        };
        let mut row_card = design::card(&p)
            .key(format!("job-{id}"))
            .w_full()
            .padding(design::space::SM)
            .gap(design::space::SM)
            .child(
                row().gap(design::space::SM).items_center()
                    .child(design::tile(&p, if done { "✓" } else if paused { "❚❚" } else { "↓" }, tone, 36.0))
                    .child(
                        col().grow(1.0).shrink().gap(2.0)
                            .child(text(title).font(design::type_::TITLE).color(p.text))
                            .child(text(format!("{progress:.0}% · {status}")).font(design::type_::META).color(p.text_secondary)),
                    )
                    .child(design::pill(&p, &status, tone)),
            )
            .child(design::progress(&p, (progress / 100.0) as f32, 6.0));
        if !friendly.is_empty() {
            row_card = row_card.child(text(friendly).font(design::type_::META).color(p.error));
        }
        let mut actions = row().gap(design::space::SM).items_center();
        if done {
            actions = actions.child(button("job-retry", "Retry", &p, Btn::Secondary, move |s: &mut AppState| retry_job(s, id)));
        } else {
            let label = if paused { "Resume" } else { "Pause" };
            actions = actions
                .child(button("job-pause", label, &p, Btn::Secondary, move |s: &mut AppState| pause_job(s, id)))
                .child(button("job-cancel", "Cancel", &p, Btn::Danger, move |s: &mut AppState| cancel_job(s, id)))
                .child(button("job-park", "Park", &p, Btn::Ghost, move |s: &mut AppState| park_job(s, id)));
        }
        row_card = row_card.child(actions);
        transfers = transfers.child(row_card);
    }
    root = root.child(transfers);
    root
}

fn quality_index(q: &str) -> usize {
    QUALITIES.iter().position(|x| *x == q).unwrap_or(0)
}

fn browser_index(b: &str) -> usize {
    BROWSERS.iter().position(|x| *x == b).unwrap_or(0)
}

fn browse_destination(s: &mut AppState, tx: &mut Tx) {
    let opts = FileDialogOptions {
        title: "Choose download folder".into(),
        ..Default::default()
    };
    tx.open_folder(opts, |s: &mut AppState, result, _tx| {
        if let Ok(Some(path)) = result {
            s.settings.dest_dir = path.to_string_lossy().into_owned();
            s.persist_settings();
        }
    });
}

fn queue_view(s: &AppState, p: design::Palette) -> El {
    let mut root = col()
        .key("view-queue")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(design::space::MD);
    root = root.child(
        row()
            .items_center()
            .justify_between()
            .child(
                row().items_center().gap(design::space::SM)
                    .child(design::section_label(&p, "Queued transfers"))
                    .child(design::pill(&p, &format!("{} waiting", s.queue.len()), design::Tone::Tertiary)),
            )
            .child(button("q-all", "Download all", &p, Btn::Primary, |s: &mut AppState| {
                if !s.queue.is_empty() {
                    start_queued(s, 0);
                }
            })),
    );
    if s.queue.is_empty() {
        root = root.child(
            design::card(&p)
                .key("queue-empty")
                .w_full()
                .padding(design::space::LG)
                .items_center()
                .gap(design::space::SM)
                .child(design::tile(&p, "≡", design::Tone::Tertiary, 44.0))
                .child(text("Nothing queued".to_string()).font(design::type_::TITLE).color(p.text))
                .child(text("Parked transfers wait here.".to_string()).font(design::type_::META).color(p.text_secondary)),
        );
        return root;
    }
    let mut list = col().key("queue-list").gap(design::space::SM);
    for (i, item) in s.queue.iter().enumerate() {
        list = list.child(
            design::card(&p)
                .key(format!("q-{i}"))
                .w_full()
                .padding(design::space::SM)
                .gap(design::space::SM)
                .child(
                    row().items_center().gap(design::space::SM)
                        .child(design::tile(&p, "≡", design::Tone::Tertiary, 36.0))
                        .child(
                            col().grow(1.0).shrink().gap(2.0)
                                .child(text(item.title.clone()).font(design::type_::TITLE).color(p.text))
                                .child(text("Waiting in queue".to_string()).font(design::type_::META).color(p.text_secondary)),
                        )
                        .child(design::pill(&p, &item.quality, design::Tone::Primary)),
                )
                .child(
                    row().gap(design::space::SM).items_center().justify_end()
                        .child(button("q-start", "Start", &p, Btn::Primary, move |s: &mut AppState| start_queued(s, i)))
                        .child(button("q-remove", "Remove", &p, Btn::Danger, move |s: &mut AppState| remove_queued(s, i))),
                ),
        );
    }
    root = root.child(list);
    root
}

fn history_view(s: &AppState, p: design::Palette) -> El {
    let mut root = col()
        .key("view-history")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(design::space::MD);
    root = root.child(
        row()
            .items_center()
            .justify_between()
            .child(
                row().items_center().gap(design::space::SM)
                    .child(design::section_label(&p, "Downloaded files"))
                    .child(design::pill(&p, &format!("{} downloads", s.history_rows.len()), design::Tone::Secondary)),
            )
            .child(button("h-clear", "Clear history", &p, Btn::Ghost, |s: &mut AppState| {
                let _ = history::history_clear(compat::app_handle());
                refresh_history(s);
            })),
    );
    if s.history_rows.is_empty() {
        root = root.child(
            design::card(&p)
                .key("history-empty")
                .w_full()
                .padding(design::space::LG)
                .items_center()
                .gap(design::space::SM)
                .child(design::tile(&p, "▤", design::Tone::Secondary, 44.0))
                .child(text("No downloads yet".to_string()).font(design::type_::TITLE).color(p.text))
                .child(text("Finished transfers land here.".to_string()).font(design::type_::META).color(p.text_secondary)),
        );
        return root;
    }
    let mut list = col().key("history-list").gap(design::space::SM);
    for (i, h) in s.history_rows.iter().enumerate() {
        let title = h.get("title").and_then(Value::as_str).unwrap_or("Untitled").to_string();
        let platform = h.get("platform").and_then(Value::as_str).unwrap_or("").to_string();
        let status = h.get("status").and_then(Value::as_str).unwrap_or("").to_string();
        let id = h.get("id").and_then(Value::as_str).unwrap_or("").to_string();
        let url = h.get("url").and_then(Value::as_str).unwrap_or("").to_string();
        let ok = status.to_lowercase().contains("complete") || status.to_lowercase() == "done";
        list = list.child(
            design::card(&p)
                .key(format!("h-{i}"))
                .w_full()
                .padding(design::space::SM)
                .gap(design::space::SM)
                .child(
                    row().items_center().gap(design::space::SM)
                        .child(design::tile(&p, "▤", if ok { design::Tone::Success } else { design::Tone::Danger }, 36.0))
                        .child(
                            col().grow(1.0).shrink().gap(2.0)
                                .child(text(title).font(design::type_::TITLE).color(p.text))
                                .child(
                                    row().gap(design::space::SM).items_center()
                                        .child(text(platform).font(design::type_::META).color(p.text_secondary))
                                        .child(design::pill(&p, &status, if ok { design::Tone::Success } else { design::Tone::Danger })),
                                ),
                        ),
                )
                .child(
                    row().gap(design::space::SM).items_center().justify_end()
                        .child(button("h-again", "Download again", &p, Btn::Secondary, move |s: &mut AppState| {
                            if !url.is_empty() {
                                s.urls = TextEdit::new(url.clone());
                                s.screen = Screen::Pluck;
                                analyze(s);
                            }
                        }))
                        .child(button("h-remove", "Remove", &p, Btn::Danger, move |s: &mut AppState| {
                            let _ = history::history_remove(compat::app_handle(), id.clone());
                            refresh_history(s);
                        })),
                ),
        );
    }
    root = root.child(list);
    root
}

fn saved_view(s: &AppState, p: design::Palette) -> El {
    let mut root = col()
        .key("view-saved")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(design::space::MD);
    let sites: Vec<String> = if s.saved_sites.is_empty() {
        vec!["All connected".into()]
    } else {
        s.saved_sites.clone()
    };
    root = root.child(
        design::card(&p)
            .key("saved-controls-card")
            .w_full()
            .padding(design::space::SM)
            .child(
                row().key("saved-controls").gap(design::space::SM).items_center()
                    .child(picker("saved-site", "Site", &sites.iter().map(|x| x.as_str()).collect::<Vec<_>>(), s.saved_site_index, s.open_select.as_deref() == Some("saved-site"), p, |s, i| {
                        s.saved_site_index = i;
                        load_saved(s);
                    }))
                    .child(button("saved-refresh", "Refresh", &p, Btn::Secondary, |s: &mut AppState| load_saved(s)))
                    .child(el().grow(1.0))
                    .child(button("saved-all", "Pluck all", &p, Btn::Primary, |s: &mut AppState| {
                        let links: Vec<String> = s.saved.iter().map(|x| x.url.clone()).collect();
                        s.urls = TextEdit::new(links.join("\n"));
                        s.screen = Screen::Pluck;
                        analyze(s);
                    })),
            ),
    );
    let mut grid = col()
        .key("saved-grid")
        .gap(design::space::SM)
        .grow(1.0)
        .min_h(0.0)
        .scroll(rune::ScrollSpec { stick_bottom: false });
    if s.saved.is_empty() {
        grid = grid.child(
            design::card(&p)
                .key("saved-empty")
                .w_full()
                .padding(design::space::LG)
                .items_center()
                .gap(design::space::SM)
                .child(design::tile(&p, "★", design::Tone::Tertiary, 44.0))
                .child(text("Nothing saved".to_string()).font(design::type_::TITLE).color(p.text))
                .child(text("Connect a site in Settings → Cookies, then refresh.".to_string()).font(design::type_::META).color(p.text_secondary)),
        );
    }
    for item in &s.saved {
        grid = grid.child(
            design::card(&p)
                .key(format!("saved-{}", item.id))
                .w_full()
                .padding(design::space::SM)
                .child(
                    row().items_center().gap(design::space::SM)
                        .child(design::tile(&p, "★", design::Tone::Tertiary, 36.0))
                        .child(
                            col().grow(1.0).shrink().gap(2.0)
                                .child(text(item.title.clone()).font(design::type_::TITLE).color(p.text))
                                .child(text(item.site.clone()).font(design::type_::META).color(p.text_secondary)),
                        ),
                ),
        );
    }
    root = root.child(grid);
    root
}

fn search_view(s: &AppState, p: design::Palette) -> El {
    let mut root = col()
        .key("view-search")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(design::space::MD);
    let site_names: Vec<String> = s.sites.iter().map(|x| x.name.clone()).collect();
    root = root.child(
        design::card(&p)
            .key("search-controls-card")
            .w_full()
            .padding(design::space::SM)
            .child(
                row().key("search-controls").gap(design::space::SM).items_center()
                    .child(picker("site", "Site", &site_names.iter().map(|x| x.as_str()).collect::<Vec<_>>(), s.site_index, s.open_select.as_deref() == Some("site"), p, |s, i| {
                        s.site_index = i;
                    }))
                    .child(
                        text_input(&s.query, design::type_::BODY)
                            .key("query")
                            .placeholder("Search anime…", p.text_muted)
                            .w_fit()
                            .min_w(220.0)
                            .h(44.0)
                            .px(design::space::MD)
                            .radius(design::radius::LG)
                            .fill(p.surface_container)
                            .border(1.0, p.outline)
                            .color(p.text)
                            .on_edit(|s: &mut AppState| &mut s.query)
                            .on_submit(|s: &mut AppState, _| run_search(s)),
                    )
                    .child(picker("translation", "Track", &TRANSLATIONS, s.translation, s.open_select.as_deref() == Some("translation"), p, |s, i| s.translation = i))
                    .child(el().grow(1.0))
                    .child(button("search-go", "Search", &p, Btn::Primary, run_search)),
            ),
    );
    let mut results = row()
        .key("results")
        .flex_wrap()
        .gap(design::space::SM)
        .w_full();
    for r in &s.results {
        let id = r.id.clone();
        let title = r.title.clone();
        results = results.child(
            design::card(&p)
                .key(format!("result-{id}"))
                .w(240.0)
                .padding(design::space::SM)
                .gap(design::space::SM)
                .hover(p.hover)
                .on_press(move |s: &mut AppState| open_detail(s, id.clone()))
                .child(
                    row().items_center().gap(design::space::SM)
                        .child(design::tile(&p, "▶", design::Tone::Primary, 36.0))
                        .child(text(title).font(design::type_::TITLE).color(p.text).max_lines(2)),
                ),
        );
    }
    root = root.child(results);
    if let Some(detail) = &s.detail {
        let mut eps = col()
            .key("episodes")
            .gap(2.0)
            .h(200.0)
            .scroll(rune::ScrollSpec { stick_bottom: false });
        let mut idx = 0usize;
        for season in &detail.seasons {
            for ep in &season.episodes {
                let i = idx;
                idx += 1;
                let label = ep.title.clone().unwrap_or_else(|| format!("Episode {}", ep.number));
                let selected = ep.selected;
                eps = eps.child(
                    el()
                        .key(format!("ep-{i}"))
                        .h(40.0)
                        .px(design::space::SM)
                        .gap(design::space::SM)
                        .items_center()
                        .radius(design::radius::MD)
                        .fill(if selected { p.primary_container } else { p.surface })
                        .border(1.0, if selected { p.primary.alpha(0.4) } else { p.border })
                        .hover(p.hover)
                        .on_press(move |s: &mut AppState| {
                            if let Some(d) = s.detail.as_mut() {
                                let mut n = 0;
                                'outer: for season in d.seasons.iter_mut() {
                                    for e in season.episodes.iter_mut() {
                                        if n == i {
                                            e.selected = !e.selected;
                                            break 'outer;
                                        }
                                        n += 1;
                                    }
                                }
                            }
                        })
                        .child(
                            el().size(16.0, 16.0).radius(design::radius::SM)
                                .fill(if selected { p.primary } else { rune::Color::TRANSPARENT })
                                .border(1.0, if selected { p.primary } else { p.outline }),
                        )
                        .child(text(label).font(design::type_::LABEL).color(p.text)),
                );
            }
        }
        root = root.child(
            col()
                .key("detail")
                .gap(design::space::SM)
                .padding(design::space::SM)
                .radius(design::radius::CARD)
                .fill(p.surface)
                .border(1.0, p.border)
                .child(text(detail.title.clone()).font(design::type_::PAGE).color(p.text))
                .child(eps)
                .child(button("download-selection", "Download selected", &p, Btn::Primary, download_selection)),
        );
    }
    root
}

fn settings_view(s: &AppState, p: design::Palette) -> El {
    let mut root = col()
        .key("view-settings")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(design::space::MD);
    let mut panes = row().key("settings-panes").gap(design::space::SM).flex_wrap();
    for (i, name) in SETTINGS_PANES.iter().enumerate() {
        let active = s.settings_pane == i;
        panes = panes.child(
            el()
                .key(format!("pane-{i}"))
                .h(40.0)
                .px(design::space::MD)
                .center_y()
                .radius(design::radius::FULL)
                .fill(if active { p.primary_container } else { p.surface })
                .border(1.0, if active { p.primary.alpha(0.4) } else { p.border })
                .hover(p.hover)
                .on_press(move |s: &mut AppState| s.settings_pane = i)
                .child(text((*name).to_string()).font(design::type_::LABEL).color(if active { p.on_primary_container } else { p.text_secondary })),
        );
    }
    root = root.child(panes);

    let mut pane = design::card(&p)
        .key("settings-pane")
        .w_full()
        .padding(design::space::MD)
        .gap(design::space::SM);

    match s.settings_pane {
        0 => {
            pane = pane.child(
                setting_row(&p, "Default quality", "Used unless overridden on Pluck.",
                    picker("quality", "Default quality", &QUALITIES, quality_index(&s.settings.quality), s.open_select.as_deref() == Some("quality"), p, |s, i| {
                        s.settings.quality = QUALITIES[i].to_string();
                        s.persist_settings();
                    })),
            );
            let modes = ["queue", "parallel"];
            pane = pane.child(
                setting_row(&p, "Download mode", "Queue downloads one at a time or run parallel transfers.",
                    picker("mode", "Download mode", &modes, if s.settings.download_mode == "parallel" { 1 } else { 0 }, s.open_select.as_deref() == Some("mode"), p, move |s, i| {
                        s.settings.download_mode = modes[i].to_string();
                        s.persist_settings();
                    })),
            );
            let mut conc = row().key("concurrency").gap(design::space::SM).items_center();
            for n in 1..=8u32 {
                let active = s.settings.max_concurrent_downloads == n;
                conc = conc.child(
                    el()
                        .key(format!("conc-{n}"))
                        .size(36.0, 36.0)
                        .center()
                        .radius(design::radius::MD)
                        .fill(if active { p.primary_container } else { p.surface_container })
                        .border(1.0, if active { p.primary.alpha(0.4) } else { p.border })
                        .on_press(move |s: &mut AppState| {
                            s.settings.max_concurrent_downloads = n;
                            s.persist_settings();
                        })
                        .child(text(n.to_string()).font(design::type_::NUMERIC).color(if active { p.on_primary_container } else { p.text })),
                );
            }
            pane = pane.child(setting_row(&p, "Max concurrent downloads", "Active simultaneous transfers in parallel mode.", conc));
            let themes = ["system", "light", "dark"];
            pane = pane.child(
                setting_row(&p, "Theme", "System follows the desktop appearance.",
                    picker("theme", "Theme", &themes, theme_index(&s.settings.theme_mode), s.open_select.as_deref() == Some("theme"), p, move |s, i| {
                        s.settings.theme_mode = themes[i].to_string();
                        s.persist_settings();
                    })),
            );
            pane = pane.child(
                setting_row(&p, "Download folder", s.settings.dest_dir.as_str(),
                    button_tx("browse", "Choose…", &p, Btn::Secondary, browse_destination)),
            );
            pane = pane.child(
                setting_row(&p, "Temporary files", "Partial segments are cleaned safely.",
                    button("clear-temp", "Clear temp files", &p, Btn::Secondary, |s: &mut AppState| {
                        let state: crate::compat::State<PluckState> = compat::app_handle().state();
                        match commands::clear_temp(state, s.settings.dest_dir.clone()) {
                            Ok(n) => s.toast(format!("Removed {n} temporary items")),
                            Err(e) => s.toast(e),
                        }
                    })),
            );
        }
        1 => {
            pane = pane.child(
                setting_row(&p, "Auto-update", "Check for updates when the app starts.",
                    el()
                        .key("auto-update")
                        .role("switch")
                        .label("Auto-update")
                        .checked(s.settings.auto_update)
                        .focusable(true)
                        .h(40.0)
                        .px(design::space::MD)
                        .center_y()
                        .radius(design::radius::FULL)
                        .fill(if s.settings.auto_update { p.primary } else { p.surface_container })
                        .border(1.0, if s.settings.auto_update { p.primary } else { p.outline })
                        .on_press(|s: &mut AppState| {
                            s.settings.auto_update = !s.settings.auto_update;
                            s.persist_settings();
                        })
                        .child(
                            text(if s.settings.auto_update { "On" } else { "Off" }.to_string())
                                .font(design::type_::LABEL)
                                .color(if s.settings.auto_update { p.on_primary } else { p.text_secondary }),
                        )),
            );
            pane = pane.child(button_tx("check-update", "Check for updates", &p, Btn::Primary, check_update));
        }
        2 => {
            pane = pane.child(
                row().key("cookie-input").gap(design::space::SM).items_center()
                    .child(
                        text_input(&s.cookie_name, design::type_::BODY)
                            .key("cookie-name")
                            .placeholder("Profile name", p.text_muted)
                            .w(200.0)
                            .h(44.0)
                            .px(design::space::MD)
                            .radius(design::radius::LG)
                            .fill(p.surface_container)
                            .border(1.0, p.outline)
                            .color(p.text)
                            .on_edit(|s: &mut AppState| &mut s.cookie_name),
                    )
                    .child(button_tx("import-cookie", "Import cookies.txt…", &p, Btn::Secondary, import_cookie)),
            );
            let mut list = col().key("cookies").gap(design::space::SM);
            for (i, c) in s.cookies.iter().enumerate() {
                let name = c.name.clone();
                list = list.child(
                    row()
                        .key(format!("cookie-{i}"))
                        .h(44.0)
                        .px(design::space::SM)
                        .gap(design::space::SM)
                        .items_center()
                        .radius(design::radius::MD)
                        .fill(p.surface_container)
                        .child(design::tile(&p, "◎", design::Tone::Secondary, 28.0))
                        .child(text(name.clone()).font(design::type_::LABEL).color(p.text).grow(1.0))
                        .child(button("cookie-del", "Remove", &p, Btn::Danger, move |s: &mut AppState| {
                            let _ = commands::delete_cookie(compat::app_handle(), name.clone());
                            s.cookies = commands::list_cookies(compat::app_handle())
                                .into_iter()
                                .map(|c| CookieRow { name: c.name, path: c.path })
                                .collect();
                        })),
                );
            }
            pane = pane.child(list);
        }
        3 => {
            pane = pane.child(
                row().gap(design::space::SM)
                    .child(button_tx("export-dump", "Export backup…", &p, Btn::Secondary, export_dump))
                    .child(button_tx("import-dump", "Import backup…", &p, Btn::Primary, import_dump)),
            );
            pane = pane.child(text("Backups carry settings, cookies, the queue and the download ledger.".to_string()).font(design::type_::META).color(p.text_secondary));
        }
        _ => {
            pane = pane.child(
                row().items_center().gap(design::space::SM)
                    .child(design::brand(&p, env!("CARGO_PKG_VERSION")))
                    .child(design::pill(&p, "Unstable", design::Tone::Tertiary)),
            );
            pane = pane.child(text("A native desktop app for turning video links into files.".to_string()).font(design::type_::BODY).color(p.text_secondary));
            pane = pane.child(button("terms", "Terms of Use", &p, Btn::Secondary, |s: &mut AppState| s.terms_open = true));
        }
    }
    root = root.child(pane);
    root
}

fn setting_row(p: &design::Palette, title: &str, subtitle: &str, control: El) -> El {
    row()
        .w_full()
        .min_h(56.0)
        .padding(design::space::SM)
        .gap(design::space::MD)
        .items_center()
        .child(
            col().grow(1.0).shrink().gap(2.0)
                .child(text(title.to_string()).font(design::type_::TITLE).color(p.text))
                .child(text(subtitle.to_string()).font(design::type_::META).color(p.text_secondary)),
        )
        .child(control)
}

fn theme_index(m: &str) -> usize {
    match m { "light" => 1, "dark" => 2, _ => 0 }
}

fn check_update(_s: &mut AppState, tx: &mut Tx) {
    let _ = tx;
    compat::async_runtime::spawn(async move {
        match updater::check(true).await {
            Ok(Some(info)) => {
                emit_ui("ui://update", serde_json::to_value(info).unwrap_or(Value::Null));
            }
            Ok(None) => emit_ui("ui://toast", Value::String("You're up to date".into())),
            Err(e) => emit_ui("ui://toast", Value::String(e)),
        }
    });
}

fn import_cookie(s: &mut AppState, tx: &mut Tx) {
    let name = s.cookie_name.text.trim().to_string();
    if name.is_empty() {
        s.toast("Enter a profile name first");
        return;
    }
    let opts = FileDialogOptions {
        title: "Choose cookies.txt".into(),
        ..Default::default()
    };
    tx.open_file(opts, move |s: &mut AppState, result, _tx| {
        if let Ok(Some(path)) = result {
            match commands::import_cookie(compat::app_handle(), name.clone(), path.to_string_lossy().into_owned()) {
                Ok(saved) => {
                    s.cookie_name.clear();
                    s.toast(format!("Imported {saved}"));
                    s.cookies = commands::list_cookies(compat::app_handle()).into_iter()
                        .map(|c| CookieRow { name: c.name, path: c.path }).collect();
                }
                Err(e) => s.toast(e),
            }
        }
    });
}

fn export_dump(s: &mut AppState, tx: &mut Tx) {
    let settings_value = serde_json::to_value(&s.settings).unwrap_or(Value::Null);
    let parked: Vec<(String, Value)> = s.queue.iter().map(|q| (q.id.clone(), q.to_value())).collect();
    let opts = FileDialogOptions {
        title: "Export backup".into(),
        ..Default::default()
    };
    tx.save_file(opts, move |s: &mut AppState, result, _tx| {
        if let Ok(Some(path)) = result {
            let handle = compat::app_handle();
            let prefs = settings_value.clone();
            let items = parked.clone();
            match dump::export_dump(handle, path.to_string_lossy().into_owned(), prefs, items) {
                Ok(counts) => s.toast(format!("Exported {} ledger entries", counts.ledger_entries)),
                Err(e) => s.toast(e),
            }
        }
    });
}

fn import_dump(s: &mut AppState, tx: &mut Tx) {
    let opts = FileDialogOptions {
        title: "Import backup".into(),
        ..Default::default()
    };
    tx.open_file(opts, |s: &mut AppState, result, _tx| {
        if let Ok(Some(path)) = result {
            match dump::import_dump(compat::app_handle(), path.to_string_lossy().into_owned()) {
                Ok(result) => {
                    if let Some(loaded) = settings::from_dump_prefs(&result.prefs) {
                        s.settings = loaded;
                        let _ = settings::save(&s.settings);
                    }
                    if let Some(items) = result.queue.as_array() {
                        for item in items {
                            if let Some(q) = QueueItem::from_value(item) {
                                if !s.queue.iter().any(|x| x.id == q.id) {
                                    s.queue.push(q);
                                }
                            }
                        }
                        s.persist_records();
                    }
                    s.cookies = commands::list_cookies(compat::app_handle()).into_iter()
                        .map(|c| CookieRow { name: c.name, path: c.path }).collect();
                    refresh_history(s);
                    s.toast("Backup imported");
                }
                Err(e) => s.toast(e),
            }
        }
    });
}

fn terms_dialog(p: design::Palette) -> El {
    el()
        .key("terms-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(p.scrim)
        .child(
            col()
                .key("terms-dialog")
                .role("dialog")
                .label("Terms of Use")
                .modal(true, |s: &mut AppState| {
                    s.settings.terms_accepted = true;
                    s.terms_open = false;
                    s.persist_settings();
                })
                .w(460.0)
                .padding(design::space::LG)
                .gap(design::space::MD)
                .fill(p.surface)
                .radius(design::radius::CARD)
                .border(1.0, p.outline)
                .shadow(8.0, 28.0, p.shadow)
                .child(
                    row().items_center().gap(design::space::SM)
                        .child(design::brand(&p, env!("CARGO_PKG_VERSION"))),
                )
                .child(text("Terms of Use".to_string()).font(design::type_::PAGE).color(p.text))
                .child(
                    text("Video Plucker downloads videos you choose, to your own device. You are responsible for the content you download and for complying with the terms of the sites you use. Your cookies stay on this device.".to_string())
                        .font(design::type_::BODY)
                        .color(p.text_secondary)
                        .wrap()
                        .w_full(),
                )
                .child(
                    row().justify_end()
                        .child(button("terms-accept", "Accept", &p, Btn::Primary, |s: &mut AppState| {
                            s.settings.terms_accepted = true;
                            s.terms_open = false;
                            s.persist_settings();
                        })),
                ),
        )
}

fn update_banner(s: &AppState, p: design::Palette) -> El {
    let version = s.update.as_ref().map(|u| u.version.clone()).unwrap_or_default();
    el()
        .key("update-banner")
        .absolute(0.0, 44.0)
        .w_full()
        .px(design::space::MD)
        .py(design::space::SM)
        .fill(p.primary_container)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.primary.alpha(0.4))
        .child(
            row()
                .key("update-row")
                .w_full()
                .gap(design::space::SM)
                .items_center()
                .child(text(format!("Version {version} is available")).font(design::type_::LABEL).color(p.on_primary_container).grow(1.0))
                .child(button_tx("update-install", "Install", &p, Btn::Primary, install_update))
                .child(button("update-later", "Later", &p, Btn::Secondary, |s: &mut AppState| s.update = None)),
        )
}

fn install_update(s: &mut AppState, tx: &mut Tx) {
    let Some(info) = s.update.clone() else { return };
    let _ = tx;
    compat::async_runtime::spawn(async move {
        match updater::download(&info).await {
            Ok(path) => {
                if let Err(e) = updater::install(&path) {
                    emit_ui("ui://toast", Value::String(e));
                }
            }
            Err(e) => emit_ui("ui://toast", Value::String(e)),
        }
    });
}

pub fn on_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if ev.key == Key::Escape && s.open_select.is_some() {
        s.open_select = None;
        return true;
    }
    if ev.key == Key::Command('f') {
        s.screen = Screen::Search;
        return true;
    }
    let _ = tx;
    false
}

pub fn tray_icon() -> TrayIcon {
    const SIZE: u32 = 44;
    let center = (SIZE as f32 - 1.0) * 0.5;
    let mut pixels = vec![0u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let ring = (1.5 - (dist - 12.5).abs()).clamp(0.0, 1.0);
            let dot = (4.5 - dist).clamp(0.0, 1.0);
            let alpha = (ring.max(dot) * 255.0).round() as u8;
            let idx = ((y * SIZE + x) * 4) as usize;
            pixels[idx..idx + 4].copy_from_slice(&[240, 240, 240, alpha]);
        }
    }
    TrayIcon::rgba(SIZE, SIZE, pixels).template(true)
}

pub fn tray_menu() -> Vec<TrayItem> {
    vec![
        TrayItem::action("show", "Show"),
        TrayItem::action("quit", "Quit"),
    ]
}

/// Wire the tray to window and process lifecycle.
pub fn attach_tray(app: &App<AppState>) {
    let handle = app.handle();
    let _ = Tray::new(
        TraySpec::new("tech.xyruscode.ytplucker.rune", "Video Plucker Rune (Unstable)", tray_icon())
            .tooltip("Video Plucker")
            .menu(tray_menu()),
        move |event| match event {
            TrayEvent::Activate { .. } => {
                compat::set_window_visible(true);
                handle.open();
            }
            TrayEvent::Menu(id) => match id.as_str() {
                "show" => {
                    compat::set_window_visible(true);
                    handle.open();
                }
                "quit" => {
                    shutdown();
                    handle.quit();
                }
                _ => {}
            },
            _ => {}
        },
    );
}

pub fn shutdown() {
    let jobs = compat::app_handle().state::<PluckState>();
    for job in jobs.0.lock().unwrap().values() {
        job.cancelled.store(true, std::sync::atomic::Ordering::SeqCst);
        crate::pluck::kill_tree(job.pid);
    }
}

fn seen_terms(s: &mut AppState) {
    s.settings.terms_accepted = true;
    s.terms_open = false;
}

pub fn spec() -> AppSpec<AppState> {
    let mut spec = AppSpec::<AppState> {
        scenes: &[
            ("pluck", |s| seen_terms(s)),
            ("queue", |s| { seen_terms(s); s.screen = Screen::Queue; }),
            ("history", |s| { seen_terms(s); s.screen = Screen::History; refresh_history(s); }),
            ("saved", |s| { seen_terms(s); s.screen = Screen::Saved; }),
            // Regression guard for the saved-site failure message: it used to be dropped
            // and a failed X refresh looked like an empty screen.
            ("saved-failure", |s| {
                seen_terms(s);
                s.screen = Screen::Saved;
                s.toast("Twitter: Could not load saved videos".to_string());
            }),
            ("search", |s| { seen_terms(s); s.screen = Screen::Search; }),
            ("settings", |s| { seen_terms(s); s.screen = Screen::Settings; }),
            ("terms", |s| s.terms_open = true),
            ("night-owl", |s| { seen_terms(s); s.settings.theme_mode = "dark".into(); }),
        ],
        fonts: &[include_bytes!("../assets/fonts/HankenGrotesk.ttf") as &[u8]],
        families: ("Hanken Grotesk", "ui-monospace"),
        ..AppSpec::new("Video Plucker", (920.0, 680.0), || unreachable!(), view)
    };
    spec.on_key = Some(on_key);
    spec.setup = Some(|_, waker| compat::set_waker(waker));
    spec.poll = Some(|s: &mut AppState, _, _tx: &mut Tx| {
        let mut changed = false;
        let mut rx = s.rx.take();
        if let Some(rx) = rx.as_mut() {
            while let Ok(event) = rx.try_recv() {
                apply_event(s, event);
                changed = true;
            }
        }
        s.rx = rx;
        changed
    });
    spec
}
