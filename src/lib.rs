pub mod auth;
pub mod db;
pub mod error;
pub mod routes;
pub mod state;

use axum::{
    body::Body,
    extract::State,
    http::{header, HeaderName, HeaderValue, Method, Request, StatusCode},
    middleware::{self, Next},
    response::Response,
    routing::{delete, get, post, put},
    Router,
};
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    services::ServeDir,
};

use crate::state::AppState;

pub fn build_app(state: AppState) -> Router {
    let api_router = Router::new()
        .route("/healthz", get(routes::system::healthz))
        .route("/api/version", get(routes::system::api_version))
        .route(
            "/api/update/manifest/android",
            get(routes::system::android_update_manifest),
        )
        .route("/api/update/apk", get(routes::system::android_update_apk))
        // Auth & Same-Family Multi-Account routes
        .route("/api/auth/status", get(auth::auth_status))
        .route("/api/auth/setup", post(auth::auth_setup))
        .route("/api/auth/join", post(auth::auth_join))
        .route("/api/auth/login", post(auth::auth_login))
        .route("/api/auth/logout", post(auth::auth_logout))
        .route("/api/auth/change-password", post(auth::auth_change_password))
        .route("/api/auth/profile", put(auth::update_my_profile))
        .route(
            "/api/family/members",
            get(auth::list_family_members).post(auth::create_family_member),
        )
        .route(
            "/api/family/members/:id",
            put(auth::update_family_member),
        )
        .route(
            "/api/family/invite-code/rotate",
            post(auth::rotate_invite_code),
        )
        // System & overview
        .route("/api/overview", get(routes::system::get_overview))
        .route(
            "/api/settings",
            get(routes::system::get_settings).put(routes::system::update_settings),
        )
        .route("/api/ai/test", post(routes::system::test_ai_connection))
        .route("/api/status", get(routes::system::get_status))
        .route("/api/logs", get(routes::system::get_logs))
        .route("/api/export", get(routes::system::export_bundle))
        .route("/api/import", post(routes::system::import_bundle))
        .route("/api/demo/load", post(routes::system::load_demo_data))
        // Finance
        .route(
            "/api/finance/accounts",
            get(routes::finance::list_accounts).post(routes::finance::create_account),
        )
        .route(
            "/api/finance/accounts/:id",
            put(routes::finance::update_account).delete(routes::finance::delete_account),
        )
        .route(
            "/api/finance/transactions",
            get(routes::finance::list_transactions).post(routes::finance::create_transaction),
        )
        .route(
            "/api/finance/transactions/:id",
            put(routes::finance::update_transaction).delete(routes::finance::delete_transaction),
        )
        .route(
            "/api/finance/budgets",
            get(routes::finance::list_budgets).post(routes::finance::upsert_budget),
        )
        .route(
            "/api/finance/budgets/:id",
            delete(routes::finance::delete_budget),
        )
        .route("/api/finance/cashflow", get(routes::finance::cashflow_report))
        // Investments
        .route(
            "/api/invest/holdings",
            get(routes::invest::list_holdings).post(routes::invest::create_holding),
        )
        .route(
            "/api/invest/holdings/:id",
            put(routes::invest::update_holding).delete(routes::invest::delete_holding),
        )
        .route(
            "/api/invest/trades",
            get(routes::invest::list_trades).post(routes::invest::create_trade),
        )
        .route(
            "/api/invest/trades/:id",
            delete(routes::invest::delete_trade),
        )
        .route(
            "/api/invest/targets",
            get(routes::invest::get_targets).put(routes::invest::update_targets),
        )
        .route("/api/invest/rebalance", get(routes::invest::rebalance_plan))
        .route("/api/invest/summary", get(routes::invest::invest_summary))
        // Decisions & Resources
        .route(
            "/api/decisions",
            get(routes::decisions_resources::list_decisions)
                .post(routes::decisions_resources::create_decision),
        )
        .route(
            "/api/decisions/:id",
            put(routes::decisions_resources::update_decision)
                .delete(routes::decisions_resources::delete_decision),
        )
        .route(
            "/api/resources",
            get(routes::decisions_resources::list_resources)
                .post(routes::decisions_resources::create_resource),
        )
        .route(
            "/api/resources/:id",
            put(routes::decisions_resources::update_resource)
                .delete(routes::decisions_resources::delete_resource),
        )
        // Disputes, AI 5-Step Boundary Ruling, Blind Mode, Fact Ack, Contracts & Reflections
        .route(
            "/api/disputes",
            get(routes::disputes::list_disputes).post(routes::disputes::create_dispute),
        )
        .route(
            "/api/disputes/ref-candidates",
            get(routes::disputes::list_ref_candidates),
        )
        .route(
            "/api/disputes/:id",
            get(routes::disputes::get_dispute_detail)
                .put(routes::disputes::update_dispute)
                .delete(routes::disputes::delete_dispute),
        )
        .route(
            "/api/disputes/:id/ready",
            post(routes::disputes::mark_side_ready),
        )
        .route(
            "/api/disputes/:id/close",
            post(routes::disputes::sign_closure_and_contract),
        )
        .route(
            "/api/disputes/:id/arguments",
            post(routes::disputes::add_argument),
        )
        .route(
            "/api/disputes/:id/arguments/:arg_id",
            put(routes::disputes::update_argument).delete(routes::disputes::delete_argument),
        )
        .route(
            "/api/disputes/:id/arguments/:arg_id/ack",
            post(routes::disputes::ack_argument_fact),
        )
        .route(
            "/api/disputes/:id/adjudicate",
            post(routes::disputes::adjudicate_dispute),
        )
        .route(
            "/api/disputes/:id/reflections",
            post(routes::disputes::add_reflection),
        )
        .route(
            "/api/disputes/:id/reflections/:ref_id",
            delete(routes::disputes::delete_reflection),
        )
        .route("/api/contracts", get(routes::disputes::list_contracts))
        .route(
            "/api/contracts/:id/archive",
            put(routes::disputes::archive_contract),
        )
        // Family Projects & Immutable History Ledger (Read-only history, no PUT/DELETE)
        .route(
            "/api/projects",
            get(routes::projects_history::list_projects)
                .post(routes::projects_history::create_project),
        )
        .route(
            "/api/projects/:id",
            get(routes::projects_history::get_project_detail)
                .put(routes::projects_history::update_project),
        )
        .route(
            "/api/projects/:id/updates",
            post(routes::projects_history::append_project_update),
        )
        .route(
            "/api/projects/:id/updates/:upd_id",
            put(routes::projects_history::edit_project_update),
        )
        .route(
            "/api/projects/:id/reviews",
            post(routes::projects_history::submit_project_review),
        )
        .route(
            "/api/projects/:id/reviews/:review_id",
            put(routes::projects_history::edit_project_review),
        )
        .route(
            "/api/llm/profiles",
            get(routes::llm::list_profiles).post(routes::llm::create_profile),
        )
        .route(
            "/api/llm/profiles/:id",
            put(routes::llm::update_profile).delete(routes::llm::delete_profile),
        )
        .route(
            "/api/llm/profiles/:id/activate",
            post(routes::llm::activate_profile),
        )
        .route(
            "/api/llm/profiles/:id/test",
            post(routes::llm::test_profile),
        )
        .route("/api/history", get(routes::projects_history::list_history))
        .route(
            "/api/history/verify",
            get(routes::projects_history::verify_history_chain),
        )
        .route("/icon.ico", get(serve_icon));

    let static_service = ServeDir::new(&state.static_dir).append_index_html_on_directories(true);

    let cors = build_cors_layer();

    api_router
        .fallback_service(static_service)
        .layer(middleware::from_fn(no_store_cache_control))
        .layer(cors)
        .with_state(state)
}

async fn serve_icon(State(state): State<AppState>) -> Response {
    let candidates = [&state.icon_path, &state.static_dir.join("icon.ico")];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(resp) = Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "image/x-icon")
                .header(header::CACHE_CONTROL, "public, max-age=86400")
                .body(Body::from(bytes))
            {
                return resp;
            }
        }
    }
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .body(Body::empty())
        .unwrap_or_else(|_| Response::new(Body::empty()))
}

async fn no_store_cache_control(req: Request<Body>, next: Next) -> Response {
    let path = req.uri().path().to_string();
    let mut res = next.run(req).await;
    if path == "/" || path.starts_with("/api/") || path.ends_with(".html") {
        res.headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    res
}

fn build_cors_layer() -> CorsLayer {
    let mut origins: Vec<HeaderValue> = vec![
        "https://beyondcy1013.github.io",
        "http://127.0.0.1:18610",
        "http://localhost:18610",
        "http://192.168.3.2:18610",
        "http://fpsq.xyz:18610",
    ]
    .into_iter()
    .filter_map(|s| HeaderValue::from_str(s).ok())
    .collect();

    if let Ok(extra) = std::env::var("HOMEOS_CORS_ORIGINS") {
        for item in extra.split(',') {
            let trimmed = item.trim();
            if !trimmed.is_empty() {
                if let Ok(val) = HeaderValue::from_str(trimmed) {
                    origins.push(val);
                }
            }
        }
    }

    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static("x-requested-with"),
        ])
        .allow_credentials(true)
}
