use anyhow::{Context, Result};
use chrono::Utc;
use homeos::{
    auth::seed_admin_from_env,
    build_app,
    db::open_and_init_db,
    state::{AppState, APP_VERSION, BUILD_TIME, GIT_COMMIT},
};
use std::{
    collections::{HashMap, VecDeque},
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

fn resolve_static_dir(exe_dir: Option<&Path>) -> PathBuf {
    if let Ok(env_dir) = std::env::var("HOMEOS_STATIC_DIR") {
        let p = PathBuf::from(env_dir);
        if p.join("index.html").is_file() {
            return p;
        }
    }
    if let Some(dir) = exe_dir {
        let candidate = dir.join("static");
        if candidate.join("index.html").is_file() {
            return candidate;
        }
    }
    PathBuf::from("static")
}

fn resolve_icon_path(exe_dir: Option<&Path>, static_dir: &Path) -> PathBuf {
    if let Some(dir) = exe_dir {
        let candidate = dir.join("icon.ico");
        if candidate.is_file() {
            return candidate;
        }
    }
    let root_ico = PathBuf::from("icon.ico");
    if root_ico.is_file() {
        return root_ico;
    }
    static_dir.join("icon.ico")
}

#[tokio::main]
async fn main() -> Result<()> {
    if std::env::args().any(|a| a == "--version" || a == "-V") {
        println!("homeOs {APP_VERSION} ({GIT_COMMIT}, built {BUILD_TIME})");
        return Ok(());
    }

    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("homeos=info,tower_http=warn")),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let exe_path = std::env::current_exe().ok();
    let exe_dir = exe_path.as_deref().and_then(|p| p.parent());

    let data_dir = std::env::var("HOMEOS_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("data"));
    std::fs::create_dir_all(&data_dir)
        .with_context(|| format!("failed to create data dir {}", data_dir.display()))?;

    let updates_dir = std::env::var("HOMEOS_UPDATES_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            exe_dir
                .map(|d| d.join("updates"))
                .unwrap_or_else(|| PathBuf::from("updates"))
        });
    std::fs::create_dir_all(&updates_dir).ok();

    let static_dir = resolve_static_dir(exe_dir);
    let icon_path = resolve_icon_path(exe_dir, &static_dir);
    let cookie_secure = std::env::var("HOMEOS_COOKIE_SECURE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let db_path = data_dir.join("homeos.db");
    let conn = open_and_init_db(&db_path)?;

    let state = AppState {
        db: Arc::new(Mutex::new(conn)),
        data_dir,
        static_dir: static_dir.clone(),
        updates_dir,
        icon_path,
        cookie_secure,
        started_at: Utc::now(),
        logs: Arc::new(Mutex::new(VecDeque::with_capacity(250))),
        rate_limiter: Arc::new(Mutex::new(HashMap::new())),
    };

    seed_admin_from_env(&state)?;
    state.push_log(format!(
        "HomeOS v{APP_VERSION} started (static={})",
        static_dir.display()
    ));

    let bind_str = std::env::var("HOMEOS_BIND").unwrap_or_else(|_| "0.0.0.0:18610".to_string());
    let addr: SocketAddr = bind_str
        .parse()
        .with_context(|| format!("invalid HOMEOS_BIND address: {bind_str}"))?;

    let app = build_app(state);
    let listener = TcpListener::bind(addr)
        .await
        .with_context(|| format!("failed to bind {addr}"))?;
    tracing::info!("HomeOS v{APP_VERSION} listening on http://{addr}");
    axum::serve(listener, app).await.context("server error")?;
    Ok(())
}
