use chrono::{DateTime, Utc};
use rusqlite::Connection;
use std::{
    collections::{HashMap, VecDeque},
    path::PathBuf,
    sync::{Arc, Mutex},
};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const GIT_COMMIT: &str = env!("HOMEOS_GIT_COMMIT");
pub const BUILD_TIME: &str = env!("HOMEOS_BUILD_TIME");
pub const ANDROID_VERSION_CODE: i64 = 1026012;

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Mutex<Connection>>,
    pub data_dir: PathBuf,
    pub static_dir: PathBuf,
    pub updates_dir: PathBuf,
    pub icon_path: PathBuf,
    pub cookie_secure: bool,
    pub started_at: DateTime<Utc>,
    pub logs: Arc<Mutex<VecDeque<String>>>,
    pub rate_limiter: Arc<Mutex<HashMap<String, Vec<DateTime<Utc>>>>>,
}

impl AppState {
    pub fn push_log(&self, line: impl Into<String>) {
        let entry = format!("{} | {}", Utc::now().format("%Y-%m-%d %H:%M:%S UTC"), line.into());
        if let Ok(mut guard) = self.logs.lock() {
            if guard.len() >= 250 {
                guard.pop_front();
            }
            guard.push_back(entry);
        }
    }

    pub fn recent_logs(&self) -> Vec<String> {
        self.logs
            .lock()
            .map(|guard| guard.iter().cloned().collect())
            .unwrap_or_default()
    }
}
