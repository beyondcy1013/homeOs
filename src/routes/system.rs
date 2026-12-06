use axum::{
    body::Body,
    extract::{Query, State},
    http::{header, StatusCode},
    response::Response,
    Json,
};
use chrono::Utc;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, time::Duration as StdDuration};

use crate::{
    auth::AuthSession,
    error::AppError,
    routes::{
        decisions_resources::days_until_date,
        fx_multiplier,
        get_setting,
        invest::{compute_rebalance_internal, load_holdings_internal},
        load_fx_rates,
        projects_history::{record_history, ImmutableHistoryDto},
    },
    state::{AppState, ANDROID_VERSION_CODE, APP_VERSION, BUILD_TIME, GIT_COMMIT},
};

#[derive(Deserialize)]
pub struct ApkQuery {
    pub version: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct AndroidUpdateManifest {
    pub version: String,
    pub version_code: i64,
    pub download_url: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupBundle {
    pub schema_version: u32,
    pub exported_at: String,
    pub app_version: String,
    pub settings: BTreeMap<String, String>,
    pub accounts: Vec<BackupAccount>,
    pub transactions: Vec<BackupTransaction>,
    pub budgets: Vec<BackupBudget>,
    pub holdings: Vec<BackupHolding>,
    pub investment_trades: Vec<BackupTrade>,
    pub allocation_targets: Vec<BackupTarget>,
    pub decisions: Vec<BackupDecision>,
    pub resources: Vec<BackupResource>,
    #[serde(default)]
    pub disputes: Vec<BackupDispute>,
    #[serde(default)]
    pub dispute_arguments: Vec<BackupDisputeArgument>,
    #[serde(default)]
    pub dispute_rulings: Vec<BackupDisputeRuling>,
    #[serde(default)]
    pub dispute_reflections: Vec<BackupDisputeReflection>,
    #[serde(default)]
    pub projects: Vec<BackupProject>,
    #[serde(default)]
    pub project_updates: Vec<BackupProjectUpdate>,
    #[serde(default)]
    pub project_reviews: Vec<BackupProjectReview>,
    #[serde(default)]
    pub llm_profiles: Vec<BackupLlmProfile>,
    #[serde(default)]
    pub immutable_history: Vec<BackupHistoryItem>,
}

#[derive(Serialize, Deserialize)]
pub struct BackupAccount {
    pub id: i64,
    pub name: String,
    pub account_type: String,
    pub currency: String,
    pub balance_cents: i64,
    pub initial_balance_cents: i64,
    pub institution: String,
    pub is_liability: bool,
    pub archived: bool,
    pub note: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupTransaction {
    pub id: i64,
    pub account_id: i64,
    pub transfer_to_account_id: Option<i64>,
    pub tx_type: String,
    pub category: String,
    pub amount_cents: i64,
    pub occurred_on: String,
    pub merchant: String,
    pub note: String,
    pub tags: String,
    pub created_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupBudget {
    pub id: i64,
    pub month: String,
    pub category: String,
    pub limit_cents: i64,
    pub note: String,
    pub created_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupHolding {
    pub id: i64,
    pub symbol: String,
    pub name: String,
    pub asset_class: String,
    pub market: String,
    pub currency: String,
    pub quantity: f64,
    pub avg_cost: f64,
    pub current_price: f64,
    pub account_id: Option<i64>,
    pub note: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupTrade {
    pub id: i64,
    pub holding_id: i64,
    pub side: String,
    pub quantity: f64,
    pub price: f64,
    pub fee: f64,
    pub total_amount: f64,
    pub traded_on: String,
    pub note: String,
    pub created_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupTarget {
    pub asset_class: String,
    pub target_pct: f64,
    pub tolerance_pct: f64,
    pub note: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupDecision {
    pub id: i64,
    pub title: String,
    pub category: String,
    pub status: String,
    pub estimated_cost_cents: i64,
    pub pros: String,
    pub cons: String,
    pub score_impact: i64,
    pub score_risk: i64,
    pub score_urgency: i64,
    pub weighted_score: f64,
    pub conclusion: String,
    pub review_date: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupResource {
    pub id: i64,
    pub name: String,
    pub resource_type: String,
    pub owner_label: String,
    pub valuation_cents: i64,
    pub renewal_cost_cents: i64,
    pub expires_on: String,
    pub location_hint: String,
    pub note: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupDispute {
    pub id: i64,
    pub title: String,
    pub category: String,
    pub status: String,
    pub summary: String,
    pub boundary_rules: String,
    pub side_a_label: String,
    pub side_b_label: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupDisputeArgument {
    pub id: i64,
    pub dispute_id: i64,
    pub author_name: String,
    pub party_side: String,
    pub arg_type: String,
    pub title: String,
    pub content: String,
    pub weight_claim: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupDisputeRuling {
    pub id: i64,
    pub dispute_id: i64,
    pub round_no: i64,
    pub engine: String,
    pub model_name: String,
    pub step1_facts_emotions_json: String,
    pub step2_boundary_checks_json: String,
    pub step3_point_rulings_json: String,
    pub primary_supported_side: String,
    pub ratio_side_a: i64,
    pub ratio_side_b: i64,
    pub decisive_verdict: String,
    pub anti_fence_sitting_note: String,
    pub action_items_json: String,
    pub review_date: String,
    pub created_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupDisputeReflection {
    pub id: i64,
    pub dispute_id: i64,
    pub author_name: String,
    pub party_side: String,
    pub entry_type: String,
    pub content: String,
    pub outcome_rating: i64,
    pub happened_on: String,
    pub created_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupProject {
    pub id: i64,
    pub title: String,
    pub category: String,
    pub status: String,
    pub progress_pct: i64,
    pub owner_name: String,
    #[serde(default)]
    pub reviewer_name: String,
    pub target_date: String,
    pub description: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupProjectUpdate {
    pub id: i64,
    pub project_id: i64,
    pub author_name: String,
    pub party_side: String,
    pub update_type: String,
    pub progress_pct_snapshot: i64,
    pub title: String,
    pub content: String,
    pub revision_no: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupProjectReview {
    pub id: i64,
    pub project_id: i64,
    pub reviewer_name: String,
    pub reviewer_side: String,
    pub progress_pct_at_review: i64,
    pub satisfaction: String,
    pub stance: String,
    pub reservation_target: String,
    pub evidence_basis: String,
    pub comment: String,
    pub revision_no: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupLlmProfile {
    pub id: i64,
    pub name: String,
    pub provider: String,
    pub base_url: String,
    pub model_name: String,
    pub temperature: f64,
    pub is_default: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct BackupHistoryItem {
    pub id: i64,
    pub entity_type: String,
    pub entity_id: i64,
    pub action: String,
    pub actor_name: String,
    pub actor_side: String,
    pub summary: String,
    pub before_json: String,
    pub after_json: String,
    pub prev_hash: String,
    pub entry_hash: String,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct SettingsUpdatePayload {
    pub family_name: Option<String>,
    pub base_currency: Option<String>,
    pub fx_usd_cny: Option<f64>,
    pub fx_hkd_cny: Option<f64>,
    pub ai_base_url: Option<String>,
    pub ai_api_key: Option<String>,
    pub ai_model: Option<String>,
}

pub async fn healthz() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "ok": true,
        "service": "homeOs",
        "version": APP_VERSION
    }))
}

pub async fn api_version() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "ok": true,
        "service": "homeOs",
        "version": APP_VERSION,
        "commit": GIT_COMMIT,
        "build_time": BUILD_TIME
    }))
}

pub async fn android_update_manifest(
    State(state): State<AppState>,
) -> Result<Json<AndroidUpdateManifest>, AppError> {
    let manifest_path = state.updates_dir.join("android-manifest.json");
    if manifest_path.is_file() {
        let text = std::fs::read_to_string(&manifest_path)
            .map_err(|e| AppError::Internal(format!("read manifest failed: {e}")))?;
        let parsed: AndroidUpdateManifest = serde_json::from_str(&text)
            .map_err(|e| AppError::Internal(format!("parse manifest failed: {e}")))?;
        return Ok(Json(parsed));
    }

    let candidate_name = format!("homeOs-{APP_VERSION}.apk");
    let apk_path = state.updates_dir.join(&candidate_name);
    if !apk_path.is_file() {
        return Err(AppError::NotFound("Android APK 安装包尚未发布".to_string()));
    }
    let bytes = std::fs::read(&apk_path)
        .map_err(|e| AppError::Internal(format!("read apk failed: {e}")))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let sha256 = hex::encode(hasher.finalize());
    Ok(Json(AndroidUpdateManifest {
        version: APP_VERSION.to_string(),
        version_code: ANDROID_VERSION_CODE,
        download_url: format!("/api/update/apk?version={APP_VERSION}"),
        size: bytes.len() as u64,
        sha256,
    }))
}

fn is_safe_version(ver: &str) -> bool {
    !ver.is_empty()
        && ver.len() <= 32
        && ver
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'_')
}

pub async fn android_update_apk(
    State(state): State<AppState>,
    Query(query): Query<ApkQuery>,
) -> Result<Response, AppError> {
    let ver = query
        .version
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(APP_VERSION);
    if !is_safe_version(ver) {
        return Err(AppError::BadRequest("版本号格式非法".to_string()));
    }
    let file_name = format!("homeOs-{ver}.apk");
    let apk_path = state.updates_dir.join(&file_name);
    if !apk_path.is_file() {
        return Err(AppError::NotFound("指定版本的 APK 不存在".to_string()));
    }
    let bytes = std::fs::read(&apk_path)
        .map_err(|e| AppError::Internal(format!("read apk failed: {e}")))?;

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/vnd.android.package-archive")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{file_name}\""),
        )
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from(bytes))
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn get_overview(
    State(state): State<AppState>,
    auth: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let (usd_cny, hkd_cny) = load_fx_rates(&db)?;

    let mut acc_stmt = db.prepare(
        "SELECT currency, balance_cents, is_liability FROM accounts WHERE archived = 0",
    )?;
    let acc_rows = acc_stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, i64>(1)?,
            r.get::<_, i64>(2)? != 0,
        ))
    })?;
    let mut cash_assets_cents: i64 = 0;
    let mut liabilities_cents: i64 = 0;
    for row in acc_rows {
        let (cur, bal, is_liab) = row?;
        let fx = fx_multiplier(&cur, usd_cny, hkd_cny);
        let cny_cents = (bal as f64 * fx).round() as i64;
        if is_liab {
            liabilities_cents += cny_cents;
        } else {
            cash_assets_cents += cny_cents;
        }
    }

    let holdings = load_holdings_internal(&db)?;
    let (invest_mv_cny, rebalance) = compute_rebalance_internal(&db, &holdings)?;
    let invest_cost_cny: f64 = holdings.iter().map(|h| h.cost_basis_cny).sum();
    let invest_pnl_cny = ((invest_mv_cny - invest_cost_cny) * 100.0).round() / 100.0;
    let invest_cents = (invest_mv_cny * 100.0).round() as i64;

    let res_valuation_cents: i64 = db.query_row(
        "SELECT COALESCE(SUM(valuation_cents), 0) FROM resources",
        [],
        |r| r.get(0),
    )?;

    let liquid_net_worth_cents = cash_assets_cents + invest_cents - liabilities_cents;
    let total_wealth_cents = liquid_net_worth_cents + res_valuation_cents;

    let current_month = Utc::now().format("%Y-%m").to_string();
    let month_income_cents: i64 = db.query_row(
        "SELECT COALESCE(SUM(amount_cents), 0) FROM transactions WHERE tx_type = 'income' AND substr(occurred_on, 1, 7) = ?1",
        params![current_month],
        |r| r.get(0),
    )?;
    let month_expense_cents: i64 = db.query_row(
        "SELECT COALESCE(SUM(amount_cents), 0) FROM transactions WHERE tx_type = 'expense' AND substr(occurred_on, 1, 7) = ?1",
        params![current_month],
        |r| r.get(0),
    )?;

    let mut d_stmt = db.prepare(
        "SELECT id, title, category, status, estimated_cost_cents, weighted_score
         FROM decisions WHERE status = 'pending' ORDER BY weighted_score DESC LIMIT 5",
    )?;
    let pending_decisions: Vec<serde_json::Value> = d_stmt
        .query_map([], |r| {
            Ok(serde_json::json!({
                "id": r.get::<_, i64>(0)?,
                "title": r.get::<_, String>(1)?,
                "category": r.get::<_, String>(2)?,
                "status": r.get::<_, String>(3)?,
                "estimated_cost_cents": r.get::<_, i64>(4)?,
                "weighted_score": r.get::<_, f64>(5)?,
            }))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut r_stmt = db.prepare(
        "SELECT id, name, resource_type, expires_on, renewal_cost_cents
         FROM resources WHERE expires_on != '' ORDER BY expires_on ASC",
    )?;
    let mut expiring_resources = Vec::new();
    let r_rows = r_stmt.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, i64>(4)?,
        ))
    })?;
    for row in r_rows {
        let (id, name, rtype, expires_on, cost) = row?;
        if let Some(days) = days_until_date(&expires_on) {
            if days <= 60 {
                expiring_resources.push(serde_json::json!({
                    "id": id,
                    "name": name,
                    "resource_type": rtype,
                    "expires_on": expires_on,
                    "days_until_expiry": days,
                    "renewal_cost_cents": cost
                }));
            }
        }
    }

    let open_disputes_count: i64 = db.query_row(
        "SELECT COUNT(*) FROM disputes WHERE family_id = ?1 AND status IN ('open', 'ruled')",
        params![auth.family_id],
        |r| r.get(0),
    )?;
    let active_projects_count: i64 = db.query_row(
        "SELECT COUNT(*) FROM family_projects WHERE family_id = ?1 AND status IN ('planning', 'in_progress', 'paused')",
        params![auth.family_id],
        |r| r.get(0),
    )?;
    let history_count: i64 = db.query_row(
        "SELECT COUNT(*) FROM immutable_history WHERE family_id = ?1",
        params![auth.family_id],
        |r| r.get(0),
    )?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "month": current_month,
        "kpis": {
            "cash_assets_cents": cash_assets_cents,
            "invest_assets_cents": invest_cents,
            "resource_valuation_cents": res_valuation_cents,
            "liabilities_cents": liabilities_cents,
            "liquid_net_worth_cents": liquid_net_worth_cents,
            "total_wealth_cents": total_wealth_cents,
            "month_income_cents": month_income_cents,
            "month_expense_cents": month_expense_cents,
            "month_net_cents": month_income_cents - month_expense_cents,
            "invest_pnl_cny": invest_pnl_cny,
            "open_disputes_count": open_disputes_count,
            "active_projects_count": active_projects_count,
            "history_count": history_count
        },
        "rebalance": rebalance,
        "pending_decisions": pending_decisions,
        "expiring_resources": expiring_resources
    })))
}

pub async fn get_settings(
    State(state): State<AppState>,
    _auth: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let mut stmt = db.prepare("SELECT key, value FROM app_settings ORDER BY key ASC")?;
    let mut map = BTreeMap::new();
    let mut ai_key_configured = false;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    for row in rows {
        let (k, v) = row?;
        if k == "ai_api_key" {
            ai_key_configured = !v.trim().is_empty();
            map.insert(k, String::new());
        } else {
            map.insert(k, v);
        }
    }
    Ok(Json(serde_json::json!({
        "ok": true,
        "settings": map,
        "ai_api_key_configured": ai_key_configured
    })))
}

pub async fn update_settings(
    State(state): State<AppState>,
    auth: AuthSession,
    Json(payload): Json<SettingsUpdatePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let now = Utc::now().to_rfc3339();
    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;
    if let Some(name) = payload.family_name {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(AppError::BadRequest("家庭名称不能为空".to_string()));
        }
        tx.execute(
            "INSERT INTO app_settings (key, value, updated_at) VALUES ('family_name', ?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![trimmed, now],
        )?;
        tx.execute(
            "UPDATE families SET name = ?1 WHERE id = ?2",
            params![trimmed, auth.family_id],
        )?;
    }
    if let Some(curr) = payload.base_currency {
        let c = curr.trim().to_uppercase();
        if !c.is_empty() {
            tx.execute(
                "INSERT INTO app_settings (key, value, updated_at) VALUES ('base_currency', ?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
                params![c, now],
            )?;
        }
    }
    if let Some(usd) = payload.fx_usd_cny {
        if usd <= 0.0 {
            return Err(AppError::BadRequest("USD/CNY 汇率必须大于 0".to_string()));
        }
        tx.execute(
            "INSERT INTO app_settings (key, value, updated_at) VALUES ('fx_usd_cny', ?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![format!("{usd:.4}"), now],
        )?;
    }
    if let Some(hkd) = payload.fx_hkd_cny {
        if hkd <= 0.0 {
            return Err(AppError::BadRequest("HKD/CNY 汇率必须大于 0".to_string()));
        }
        tx.execute(
            "INSERT INTO app_settings (key, value, updated_at) VALUES ('fx_hkd_cny', ?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![format!("{hkd:.4}"), now],
        )?;
    }
    if let Some(base) = payload.ai_base_url {
        tx.execute(
            "INSERT INTO app_settings (key, value, updated_at) VALUES ('ai_base_url', ?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![base.trim(), now],
        )?;
    }
    if let Some(api_key) = payload.ai_api_key {
        let trimmed = api_key.trim();
        if !trimmed.is_empty() {
            tx.execute(
                "INSERT INTO app_settings (key, value, updated_at) VALUES ('ai_api_key', ?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
                params![trimmed, now],
            )?;
        }
    }
    if let Some(model) = payload.ai_model {
        let trimmed = model.trim();
        if !trimmed.is_empty() {
            tx.execute(
                "INSERT INTO app_settings (key, value, updated_at) VALUES ('ai_model', ?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
                params![trimmed, now],
            )?;
        }
    }
    tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn test_ai_connection(
    State(state): State<AppState>,
    _auth: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    let (base, key, model) = {
        let db = state
            .db
            .lock()
            .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
        (
            get_setting(&db, "ai_base_url", ""),
            get_setting(&db, "ai_api_key", ""),
            get_setting(&db, "ai_model", "gpt-4o-mini"),
        )
    };
    if base.trim().is_empty() || key.trim().is_empty() {
        return Err(AppError::BadRequest("请先填写并保存 AI Base URL 和 API Key".to_string()));
    }
    let trimmed = base.trim().trim_end_matches('/');
    let endpoint = if trimmed.ends_with("/chat/completions") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/chat/completions")
    };
    let client = reqwest::Client::builder()
        .timeout(StdDuration::from_secs(15))
        .build()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let resp = client
        .post(&endpoint)
        .bearer_auth(key.trim())
        .json(&serde_json::json!({
            "model": model,
            "max_tokens": 16,
            "messages": [{"role": "user", "content": "ping"}]
        }))
        .send()
        .await
        .map_err(|e| AppError::BadRequest(format!("连接 AI 服务失败: {e}")))?;
    let status = resp.status();
    if !status.is_success() {
        let txt = resp.text().await.unwrap_or_default();
        return Err(AppError::BadRequest(format!("AI 接口返回 {status}: {txt}")));
    }
    Ok(Json(serde_json::json!({ "ok": true, "model": model, "status": status.as_u16() })))
}

pub async fn get_status(
    State(state): State<AppState>,
    auth: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let accounts_count: i64 = db.query_row("SELECT COUNT(*) FROM accounts", [], |r| r.get(0))?;
    let transactions_count: i64 =
        db.query_row("SELECT COUNT(*) FROM transactions", [], |r| r.get(0))?;
    let holdings_count: i64 = db.query_row("SELECT COUNT(*) FROM holdings", [], |r| r.get(0))?;
    let decisions_count: i64 = db.query_row("SELECT COUNT(*) FROM decisions", [], |r| r.get(0))?;
    let resources_count: i64 = db.query_row("SELECT COUNT(*) FROM resources", [], |r| r.get(0))?;
    let disputes_count: i64 = db.query_row(
        "SELECT COUNT(*) FROM disputes WHERE family_id = ?1",
        params![auth.family_id],
        |r| r.get(0),
    )?;
    let projects_count: i64 = db.query_row(
        "SELECT COUNT(*) FROM family_projects WHERE family_id = ?1",
        params![auth.family_id],
        |r| r.get(0),
    )?;
    let history_count: i64 = db.query_row(
        "SELECT COUNT(*) FROM immutable_history WHERE family_id = ?1",
        params![auth.family_id],
        |r| r.get(0),
    )?;
    let uptime_secs = (Utc::now() - state.started_at).num_seconds().max(0);
    let db_size_bytes = std::fs::metadata(state.data_dir.join("homeos.db"))
        .map(|m| m.len())
        .unwrap_or(0);

    Ok(Json(serde_json::json!({
        "ok": true,
        "service": "homeOs",
        "version": APP_VERSION,
        "commit": GIT_COMMIT,
        "build_time": BUILD_TIME,
        "started_at": state.started_at.to_rfc3339(),
        "uptime_secs": uptime_secs,
        "current_user": auth.username,
        "party_side": auth.party_side,
        "family_id": auth.family_id,
        "db_size_bytes": db_size_bytes,
        "counts": {
            "accounts": accounts_count,
            "transactions": transactions_count,
            "holdings": holdings_count,
            "decisions": decisions_count,
            "resources": resources_count,
            "disputes": disputes_count,
            "projects": projects_count,
            "immutable_history": history_count
        }
    })))
}

pub async fn get_logs(
    State(state): State<AppState>,
    _auth: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    Ok(Json(serde_json::json!({
        "ok": true,
        "logs": state.recent_logs()
    })))
}

pub async fn export_bundle(
    State(state): State<AppState>,
    auth: AuthSession,
) -> Result<Json<BackupBundle>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;

    let mut settings = BTreeMap::new();
    {
        let mut s = db.prepare("SELECT key, value FROM app_settings")?;
        for r in s.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))? {
            let (k, v) = r?;
            if k != "ai_api_key" {
                settings.insert(k, v);
            }
        }
    }

    let accounts = {
        let mut s = db.prepare(
            "SELECT id, name, account_type, currency, balance_cents, initial_balance_cents, institution, is_liability, archived, note, created_at, updated_at FROM accounts ORDER BY id",
        )?;
        let rows = s.query_map([], |r| {
            Ok(BackupAccount {
                id: r.get(0)?,
                name: r.get(1)?,
                account_type: r.get(2)?,
                currency: r.get(3)?,
                balance_cents: r.get(4)?,
                initial_balance_cents: r.get(5)?,
                institution: r.get(6)?,
                is_liability: r.get::<_, i64>(7)? != 0,
                archived: r.get::<_, i64>(8)? != 0,
                note: r.get(9)?,
                created_at: r.get(10)?,
                updated_at: r.get(11)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let transactions = {
        let mut s = db.prepare(
            "SELECT id, account_id, transfer_to_account_id, tx_type, category, amount_cents, occurred_on, merchant, note, tags, created_at FROM transactions ORDER BY id",
        )?;
        let rows = s.query_map([], |r| {
            Ok(BackupTransaction {
                id: r.get(0)?,
                account_id: r.get(1)?,
                transfer_to_account_id: r.get(2)?,
                tx_type: r.get(3)?,
                category: r.get(4)?,
                amount_cents: r.get(5)?,
                occurred_on: r.get(6)?,
                merchant: r.get(7)?,
                note: r.get(8)?,
                tags: r.get(9)?,
                created_at: r.get(10)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let budgets = {
        let mut s = db.prepare("SELECT id, month, category, limit_cents, note, created_at FROM budgets ORDER BY id")?;
        let rows = s.query_map([], |r| {
            Ok(BackupBudget {
                id: r.get(0)?,
                month: r.get(1)?,
                category: r.get(2)?,
                limit_cents: r.get(3)?,
                note: r.get(4)?,
                created_at: r.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let holdings = {
        let mut s = db.prepare(
            "SELECT id, symbol, name, asset_class, market, currency, quantity, avg_cost, current_price, account_id, note, updated_at FROM holdings ORDER BY id",
        )?;
        let rows = s.query_map([], |r| {
            Ok(BackupHolding {
                id: r.get(0)?,
                symbol: r.get(1)?,
                name: r.get(2)?,
                asset_class: r.get(3)?,
                market: r.get(4)?,
                currency: r.get(5)?,
                quantity: r.get(6)?,
                avg_cost: r.get(7)?,
                current_price: r.get(8)?,
                account_id: r.get(9)?,
                note: r.get(10)?,
                updated_at: r.get(11)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let investment_trades = {
        let mut s = db.prepare(
            "SELECT id, holding_id, side, quantity, price, fee, total_amount, traded_on, note, created_at FROM investment_trades ORDER BY id",
        )?;
        let rows = s.query_map([], |r| {
            Ok(BackupTrade {
                id: r.get(0)?,
                holding_id: r.get(1)?,
                side: r.get(2)?,
                quantity: r.get(3)?,
                price: r.get(4)?,
                fee: r.get(5)?,
                total_amount: r.get(6)?,
                traded_on: r.get(7)?,
                note: r.get(8)?,
                created_at: r.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let allocation_targets = {
        let mut s = db.prepare(
            "SELECT asset_class, target_pct, tolerance_pct, note, updated_at FROM allocation_targets",
        )?;
        let rows = s.query_map([], |r| {
            Ok(BackupTarget {
                asset_class: r.get(0)?,
                target_pct: r.get(1)?,
                tolerance_pct: r.get(2)?,
                note: r.get(3)?,
                updated_at: r.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let decisions = {
        let mut s = db.prepare(
            "SELECT id, title, category, status, estimated_cost_cents, pros, cons, score_impact, score_risk, score_urgency, weighted_score, conclusion, review_date, created_at, updated_at FROM decisions ORDER BY id",
        )?;
        let rows = s.query_map([], |r| {
            Ok(BackupDecision {
                id: r.get(0)?,
                title: r.get(1)?,
                category: r.get(2)?,
                status: r.get(3)?,
                estimated_cost_cents: r.get(4)?,
                pros: r.get(5)?,
                cons: r.get(6)?,
                score_impact: r.get(7)?,
                score_risk: r.get(8)?,
                score_urgency: r.get(9)?,
                weighted_score: r.get(10)?,
                conclusion: r.get(11)?,
                review_date: r.get(12)?,
                created_at: r.get(13)?,
                updated_at: r.get(14)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let resources = {
        let mut s = db.prepare(
            "SELECT id, name, resource_type, owner_label, valuation_cents, renewal_cost_cents, expires_on, location_hint, note, created_at, updated_at FROM resources ORDER BY id",
        )?;
        let rows = s.query_map([], |r| {
            Ok(BackupResource {
                id: r.get(0)?,
                name: r.get(1)?,
                resource_type: r.get(2)?,
                owner_label: r.get(3)?,
                valuation_cents: r.get(4)?,
                renewal_cost_cents: r.get(5)?,
                expires_on: r.get(6)?,
                location_hint: r.get(7)?,
                note: r.get(8)?,
                created_at: r.get(9)?,
                updated_at: r.get(10)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let disputes = {
        let mut s = db.prepare(
            "SELECT id, title, category, status, summary, boundary_rules, side_a_label, side_b_label, created_at, updated_at
             FROM disputes WHERE family_id = ?1 ORDER BY id",
        )?;
        let rows = s.query_map(params![auth.family_id], |r| {
            Ok(BackupDispute {
                id: r.get(0)?,
                title: r.get(1)?,
                category: r.get(2)?,
                status: r.get(3)?,
                summary: r.get(4)?,
                boundary_rules: r.get(5)?,
                side_a_label: r.get(6)?,
                side_b_label: r.get(7)?,
                created_at: r.get(8)?,
                updated_at: r.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let dispute_arguments = {
        let mut s = db.prepare(
            "SELECT a.id, a.dispute_id, a.author_name, a.party_side, a.arg_type, a.title, a.content, a.weight_claim, a.created_at, a.updated_at
             FROM dispute_arguments a JOIN disputes d ON d.id = a.dispute_id WHERE d.family_id = ?1 ORDER BY a.id",
        )?;
        let rows = s.query_map(params![auth.family_id], |r| {
            Ok(BackupDisputeArgument {
                id: r.get(0)?,
                dispute_id: r.get(1)?,
                author_name: r.get(2)?,
                party_side: r.get(3)?,
                arg_type: r.get(4)?,
                title: r.get(5)?,
                content: r.get(6)?,
                weight_claim: r.get(7)?,
                created_at: r.get(8)?,
                updated_at: r.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let dispute_rulings = {
        let mut s = db.prepare(
            "SELECT r.id, r.dispute_id, r.round_no, r.engine, r.model_name, r.step1_facts_emotions_json, r.step2_boundary_checks_json,
                    r.step3_point_rulings_json, r.primary_supported_side, r.ratio_side_a, r.ratio_side_b, r.decisive_verdict,
                    r.anti_fence_sitting_note, r.action_items_json, r.review_date, r.created_at
             FROM dispute_rulings r JOIN disputes d ON d.id = r.dispute_id WHERE d.family_id = ?1 ORDER BY r.id",
        )?;
        let rows = s.query_map(params![auth.family_id], |r| {
            Ok(BackupDisputeRuling {
                id: r.get(0)?,
                dispute_id: r.get(1)?,
                round_no: r.get(2)?,
                engine: r.get(3)?,
                model_name: r.get(4)?,
                step1_facts_emotions_json: r.get(5)?,
                step2_boundary_checks_json: r.get(6)?,
                step3_point_rulings_json: r.get(7)?,
                primary_supported_side: r.get(8)?,
                ratio_side_a: r.get(9)?,
                ratio_side_b: r.get(10)?,
                decisive_verdict: r.get(11)?,
                anti_fence_sitting_note: r.get(12)?,
                action_items_json: r.get(13)?,
                review_date: r.get(14)?,
                created_at: r.get(15)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let dispute_reflections = {
        let mut s = db.prepare(
            "SELECT f.id, f.dispute_id, f.author_name, f.party_side, f.entry_type, f.content, f.outcome_rating, f.happened_on, f.created_at
             FROM dispute_reflections f JOIN disputes d ON d.id = f.dispute_id WHERE d.family_id = ?1 ORDER BY f.id",
        )?;
        let rows = s.query_map(params![auth.family_id], |r| {
            Ok(BackupDisputeReflection {
                id: r.get(0)?,
                dispute_id: r.get(1)?,
                author_name: r.get(2)?,
                party_side: r.get(3)?,
                entry_type: r.get(4)?,
                content: r.get(5)?,
                outcome_rating: r.get(6)?,
                happened_on: r.get(7)?,
                created_at: r.get(8)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let projects = {
        let mut s = db.prepare(
            "SELECT id, title, category, status, progress_pct, owner_name, reviewer_name, target_date, description, created_at, updated_at
             FROM family_projects WHERE family_id = ?1 ORDER BY id",
        )?;
        let rows = s.query_map(params![auth.family_id], |r| {
            Ok(BackupProject {
                id: r.get(0)?,
                title: r.get(1)?,
                category: r.get(2)?,
                status: r.get(3)?,
                progress_pct: r.get(4)?,
                owner_name: r.get(5)?,
                reviewer_name: r.get(6)?,
                target_date: r.get(7)?,
                description: r.get(8)?,
                created_at: r.get(9)?,
                updated_at: r.get(10)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let project_updates = {
        let mut s = db.prepare(
            "SELECT u.id, u.project_id, u.author_name, u.party_side, u.update_type, u.progress_pct_snapshot, u.title, u.content, u.revision_no, u.created_at, u.updated_at
             FROM project_updates u JOIN family_projects p ON p.id = u.project_id WHERE p.family_id = ?1 ORDER BY u.id",
        )?;
        let rows = s.query_map(params![auth.family_id], |r| {
            Ok(BackupProjectUpdate {
                id: r.get(0)?,
                project_id: r.get(1)?,
                author_name: r.get(2)?,
                party_side: r.get(3)?,
                update_type: r.get(4)?,
                progress_pct_snapshot: r.get(5)?,
                title: r.get(6)?,
                content: r.get(7)?,
                revision_no: r.get(8)?,
                created_at: r.get(9)?,
                updated_at: r.get(10)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let project_reviews = {
        let mut s = db.prepare(
            "SELECT r.id, r.project_id, r.reviewer_name, r.reviewer_side, r.progress_pct_at_review,
                    r.satisfaction, r.stance, r.reservation_target, r.evidence_basis, r.comment, r.revision_no, r.created_at, r.updated_at
             FROM project_reviews r JOIN family_projects p ON p.id = r.project_id WHERE p.family_id = ?1 ORDER BY r.id",
        )?;
        let rows = s.query_map(params![auth.family_id], |r| {
            Ok(BackupProjectReview {
                id: r.get(0)?,
                project_id: r.get(1)?,
                reviewer_name: r.get(2)?,
                reviewer_side: r.get(3)?,
                progress_pct_at_review: r.get(4)?,
                satisfaction: r.get(5)?,
                stance: r.get(6)?,
                reservation_target: r.get(7)?,
                evidence_basis: r.get(8)?,
                comment: r.get(9)?,
                revision_no: r.get(10)?,
                created_at: r.get(11)?,
                updated_at: r.get(12)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let llm_profiles = {
        let mut s = db.prepare(
            "SELECT id, name, provider, base_url, model_name, temperature, is_default, created_at, updated_at
             FROM llm_profiles WHERE family_id = ?1 ORDER BY id",
        )?;
        let rows = s.query_map(params![auth.family_id], |r| {
            let def_i: i64 = r.get(6)?;
            Ok(BackupLlmProfile {
                id: r.get(0)?,
                name: r.get(1)?,
                provider: r.get(2)?,
                base_url: r.get(3)?,
                model_name: r.get(4)?,
                temperature: r.get(5)?,
                is_default: def_i != 0,
                created_at: r.get(7)?,
                updated_at: r.get(8)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };

    let immutable_history = {
        let mut s = db.prepare(
            "SELECT id, entity_type, entity_id, action, actor_name, actor_side, summary, before_json, after_json, prev_hash, entry_hash, created_at
             FROM immutable_history WHERE family_id = ?1 ORDER BY id",
        )?;
        let rows = s.query_map(params![auth.family_id], |r| {
            Ok(BackupHistoryItem {
                id: r.get(0)?,
                entity_type: r.get(1)?,
                entity_id: r.get(2)?,
                action: r.get(3)?,
                actor_name: r.get(4)?,
                actor_side: r.get(5)?,
                summary: r.get(6)?,
                before_json: r.get(7)?,
                after_json: r.get(8)?,
                prev_hash: r.get(9)?,
                entry_hash: r.get(10)?,
                created_at: r.get(11)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        rows
    };
    let _ignore_unused: Option<ImmutableHistoryDto> = None;

    Ok(Json(BackupBundle {
        schema_version: 2,
        exported_at: Utc::now().to_rfc3339(),
        app_version: APP_VERSION.to_string(),
        settings,
        accounts,
        transactions,
        budgets,
        holdings,
        investment_trades,
        allocation_targets,
        decisions,
        resources,
        disputes,
        dispute_arguments,
        dispute_rulings,
        dispute_reflections,
        projects,
        project_updates,
        project_reviews,
        llm_profiles,
        immutable_history,
    }))
}

pub async fn import_bundle(
    State(state): State<AppState>,
    auth: AuthSession,
    Json(bundle): Json<BackupBundle>,
) -> Result<Json<serde_json::Value>, AppError> {
    if bundle.schema_version != 1 && bundle.schema_version != 2 {
        return Err(AppError::BadRequest("不支持的备份文件版本".to_string()));
    }
    let now = Utc::now().to_rfc3339();
    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;

    tx.execute("DELETE FROM project_reviews WHERE project_id IN (SELECT id FROM family_projects WHERE family_id = ?1)", params![auth.family_id])?;
    tx.execute("DELETE FROM project_updates WHERE project_id IN (SELECT id FROM family_projects WHERE family_id = ?1)", params![auth.family_id])?;
    tx.execute("DELETE FROM family_projects WHERE family_id = ?1", params![auth.family_id])?;
    tx.execute("DELETE FROM dispute_reflections WHERE dispute_id IN (SELECT id FROM disputes WHERE family_id = ?1)", params![auth.family_id])?;
    tx.execute("DELETE FROM dispute_rulings WHERE dispute_id IN (SELECT id FROM disputes WHERE family_id = ?1)", params![auth.family_id])?;
    tx.execute("DELETE FROM dispute_arguments WHERE dispute_id IN (SELECT id FROM disputes WHERE family_id = ?1)", params![auth.family_id])?;
    tx.execute("DELETE FROM disputes WHERE family_id = ?1", params![auth.family_id])?;

    tx.execute("DELETE FROM investment_trades", [])?;
    tx.execute("DELETE FROM holdings", [])?;
    tx.execute("DELETE FROM transactions", [])?;
    tx.execute("DELETE FROM budgets", [])?;
    tx.execute("DELETE FROM accounts", [])?;
    tx.execute("DELETE FROM decisions", [])?;
    tx.execute("DELETE FROM resources", [])?;

    if !bundle.allocation_targets.is_empty() {
        tx.execute("DELETE FROM allocation_targets", [])?;
        for t in &bundle.allocation_targets {
            tx.execute(
                "INSERT INTO allocation_targets (asset_class, target_pct, tolerance_pct, note, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![t.asset_class, t.target_pct, t.tolerance_pct, t.note, t.updated_at],
            )?;
        }
    }

    for (k, v) in &bundle.settings {
        if k == "ai_api_key" && v.is_empty() {
            continue;
        }
        tx.execute(
            "INSERT INTO app_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![k, v, now],
        )?;
    }

    for a in &bundle.accounts {
        tx.execute(
            "INSERT INTO accounts (id, name, account_type, currency, balance_cents, initial_balance_cents, institution, is_liability, archived, note, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                a.id,
                a.name,
                a.account_type,
                a.currency,
                a.balance_cents,
                a.initial_balance_cents,
                a.institution,
                if a.is_liability { 1 } else { 0 },
                if a.archived { 1 } else { 0 },
                a.note,
                a.created_at,
                a.updated_at
            ],
        )?;
    }

    for t in &bundle.transactions {
        tx.execute(
            "INSERT INTO transactions (id, account_id, transfer_to_account_id, tx_type, category, amount_cents, occurred_on, merchant, note, tags, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                t.id,
                t.account_id,
                t.transfer_to_account_id,
                t.tx_type,
                t.category,
                t.amount_cents,
                t.occurred_on,
                t.merchant,
                t.note,
                t.tags,
                t.created_at
            ],
        )?;
    }

    for b in &bundle.budgets {
        tx.execute(
            "INSERT INTO budgets (id, month, category, limit_cents, note, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![b.id, b.month, b.category, b.limit_cents, b.note, b.created_at],
        )?;
    }

    for h in &bundle.holdings {
        tx.execute(
            "INSERT INTO holdings (id, symbol, name, asset_class, market, currency, quantity, avg_cost, current_price, account_id, note, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                h.id,
                h.symbol,
                h.name,
                h.asset_class,
                h.market,
                h.currency,
                h.quantity,
                h.avg_cost,
                h.current_price,
                h.account_id,
                h.note,
                h.updated_at
            ],
        )?;
    }

    for tr in &bundle.investment_trades {
        tx.execute(
            "INSERT INTO investment_trades (id, holding_id, side, quantity, price, fee, total_amount, traded_on, note, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                tr.id,
                tr.holding_id,
                tr.side,
                tr.quantity,
                tr.price,
                tr.fee,
                tr.total_amount,
                tr.traded_on,
                tr.note,
                tr.created_at
            ],
        )?;
    }

    for d in &bundle.decisions {
        tx.execute(
            "INSERT INTO decisions (id, title, category, status, estimated_cost_cents, pros, cons, score_impact, score_risk, score_urgency, weighted_score, conclusion, review_date, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            params![
                d.id,
                d.title,
                d.category,
                d.status,
                d.estimated_cost_cents,
                d.pros,
                d.cons,
                d.score_impact,
                d.score_risk,
                d.score_urgency,
                d.weighted_score,
                d.conclusion,
                d.review_date,
                d.created_at,
                d.updated_at
            ],
        )?;
    }

    for r in &bundle.resources {
        tx.execute(
            "INSERT INTO resources (id, name, resource_type, owner_label, valuation_cents, renewal_cost_cents, expires_on, location_hint, note, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                r.id,
                r.name,
                r.resource_type,
                r.owner_label,
                r.valuation_cents,
                r.renewal_cost_cents,
                r.expires_on,
                r.location_hint,
                r.note,
                r.created_at,
                r.updated_at
            ],
        )?;
    }

    for d in &bundle.disputes {
        tx.execute(
            "INSERT INTO disputes (id, family_id, title, category, status, summary, boundary_rules, side_a_label, side_b_label, created_by_user_id, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                d.id,
                auth.family_id,
                d.title,
                d.category,
                d.status,
                d.summary,
                d.boundary_rules,
                d.side_a_label,
                d.side_b_label,
                auth.user_id,
                d.created_at,
                d.updated_at
            ],
        )?;
    }

    for a in &bundle.dispute_arguments {
        tx.execute(
            "INSERT INTO dispute_arguments (id, dispute_id, author_user_id, author_name, party_side, arg_type, title, content, weight_claim, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                a.id,
                a.dispute_id,
                auth.user_id,
                a.author_name,
                a.party_side,
                a.arg_type,
                a.title,
                a.content,
                a.weight_claim,
                a.created_at,
                a.updated_at
            ],
        )?;
    }

    for r in &bundle.dispute_rulings {
        tx.execute(
            "INSERT INTO dispute_rulings (id, dispute_id, round_no, engine, model_name, step1_facts_emotions_json, step2_boundary_checks_json, step3_point_rulings_json, primary_supported_side, ratio_side_a, ratio_side_b, decisive_verdict, anti_fence_sitting_note, action_items_json, review_date, created_by_user_id, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            params![
                r.id,
                r.dispute_id,
                r.round_no,
                r.engine,
                r.model_name,
                r.step1_facts_emotions_json,
                r.step2_boundary_checks_json,
                r.step3_point_rulings_json,
                r.primary_supported_side,
                r.ratio_side_a,
                r.ratio_side_b,
                r.decisive_verdict,
                r.anti_fence_sitting_note,
                r.action_items_json,
                r.review_date,
                auth.user_id,
                r.created_at
            ],
        )?;
    }

    for f in &bundle.dispute_reflections {
        tx.execute(
            "INSERT INTO dispute_reflections (id, dispute_id, author_user_id, author_name, party_side, entry_type, content, outcome_rating, happened_on, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                f.id,
                f.dispute_id,
                auth.user_id,
                f.author_name,
                f.party_side,
                f.entry_type,
                f.content,
                f.outcome_rating,
                f.happened_on,
                f.created_at
            ],
        )?;
    }

    for p in &bundle.projects {
        tx.execute(
            "INSERT INTO family_projects (id, family_id, title, category, status, progress_pct, owner_name, reviewer_name, target_date, description, created_by_user_id, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                p.id,
                auth.family_id,
                p.title,
                p.category,
                p.status,
                p.progress_pct,
                p.owner_name,
                p.reviewer_name,
                p.target_date,
                p.description,
                auth.user_id,
                p.created_at,
                p.updated_at
            ],
        )?;
    }

    for u in &bundle.project_updates {
        tx.execute(
            "INSERT INTO project_updates (id, project_id, author_user_id, author_name, party_side, update_type, progress_pct_snapshot, title, content, revision_no, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                u.id,
                u.project_id,
                auth.user_id,
                u.author_name,
                u.party_side,
                u.update_type,
                u.progress_pct_snapshot,
                u.title,
                u.content,
                u.revision_no,
                u.created_at,
                u.updated_at
            ],
        )?;
    }

    for r in &bundle.project_reviews {
        tx.execute(
            "INSERT INTO project_reviews (id, project_id, reviewer_user_id, reviewer_name, reviewer_side, progress_pct_at_review, satisfaction, stance, reservation_target, evidence_basis, comment, revision_no, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                r.id,
                r.project_id,
                auth.user_id,
                r.reviewer_name,
                r.reviewer_side,
                r.progress_pct_at_review,
                r.satisfaction,
                r.stance,
                r.reservation_target,
                r.evidence_basis,
                r.comment,
                r.revision_no,
                r.created_at,
                r.updated_at
            ],
        )?;
    }

    let import_meta = serde_json::json!({
        "accounts": bundle.accounts.len(),
        "projects": bundle.projects.len(),
        "disputes": bundle.disputes.len()
    });
    record_history(&tx, &auth, "backup", 0, "backup", 0, "import_backup", "执行全量备份导入（不可篡改历史链保持只追加）", None, Some(&import_meta))?;

    tx.commit()?;
    state.push_log(format!("backup imported by '{}'", auth.username));
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn load_demo_data(
    State(state): State<AppState>,
    auth: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    let now = Utc::now().to_rfc3339();
    let today = Utc::now().format("%Y-%m-%d").to_string();
    let ym = Utc::now().format("%Y-%m").to_string();
    let prev_ym = (Utc::now() - chrono::Duration::days(32))
        .format("%Y-%m")
        .to_string();

    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;

    let existing: i64 = tx.query_row("SELECT COUNT(*) FROM accounts", [], |r| r.get(0))?;
    if existing > 0 {
        return Err(AppError::Conflict(
            "当前已有账户数据，为防止覆盖，仅允许在空账本时加载演示数据".to_string(),
        ));
    }

    // Accounts (synthetic demo data only)
    tx.execute(
        "INSERT INTO accounts (name, account_type, currency, balance_cents, initial_balance_cents, institution, is_liability, archived, note, created_at, updated_at)
         VALUES ('招商日常储蓄', 'bank', 'CNY', 18500000, 18500000, '示例银行', 0, 0, '家庭日常收支主力卡', ?1, ?1)",
        params![now],
    )?;
    let acc_bank = tx.last_insert_rowid();

    tx.execute(
        "INSERT INTO accounts (name, account_type, currency, balance_cents, initial_balance_cents, institution, is_liability, archived, note, created_at, updated_at)
         VALUES ('货币备用金', 'cash', 'CNY', 9200000, 9200000, '示例基金', 0, 0, '6个月应急备用金', ?1, ?1)",
        params![now],
    )?;
    let acc_cash = tx.last_insert_rowid();

    tx.execute(
        "INSERT INTO accounts (name, account_type, currency, balance_cents, initial_balance_cents, institution, is_liability, archived, note, created_at, updated_at)
         VALUES ('证券投资账户', 'brokerage', 'CNY', 4500000, 4500000, '示例券商', 0, 0, '证券可用保证金', ?1, ?1)",
        params![now],
    )?;
    let acc_broker = tx.last_insert_rowid();

    tx.execute(
        "INSERT INTO accounts (name, account_type, currency, balance_cents, initial_balance_cents, institution, is_liability, archived, note, created_at, updated_at)
         VALUES ('家庭日常信用卡', 'credit', 'CNY', 420000, 420000, '示例银行', 1, 0, '每月10日自动还款', ?1, ?1)",
        params![now],
    )?;
    let acc_credit = tx.last_insert_rowid();

    let txs = [
        (acc_bank, None, "income", "家庭薪资", 3200000i64, format!("{prev_ym}-10"), "示例单位", "上月工资入账"),
        (acc_bank, None, "expense", "住房按揭", 860000, format!("{prev_ym}-15"), "示例银行", "每月固定房贷"),
        (acc_credit, None, "expense", "餐饮买菜", 385000, format!("{prev_ym}-18"), "生鲜超市", "月度采购"),
        (acc_bank, None, "income", "家庭薪资", 3250000, format!("{ym}-05"), "示例单位", "本月工资入账"),
        (acc_bank, None, "expense", "住房按揭", 860000, format!("{ym}-06"), "示例银行", "每月固定房贷"),
        (acc_credit, None, "expense", "餐饮买菜", 240000, format!("{ym}-08"), "菜市场", "日常买菜"),
        (acc_credit, None, "expense", "子女教育", 320000, format!("{ym}-09"), "示例学校", "兴趣与辅导"),
        (acc_bank, Some(acc_cash), "transfer", "储蓄划转", 500000, format!("{ym}-10"), "内部调拨", "补充备用金"),
    ];
    for (aid, to_id, ttype, cat, amt, dt, merch, note) in txs {
        tx.execute(
            "INSERT INTO transactions (account_id, transfer_to_account_id, tx_type, category, amount_cents, occurred_on, merchant, note, tags, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'demo', ?9)",
            params![aid, to_id, ttype, cat, amt, dt, merch, note, now],
        )?;
    }

    for (cat, lim) in [("餐饮买菜", 500000i64), ("住房按揭", 900000), ("子女教育", 400000), ("交通出行", 200000)] {
        tx.execute(
            "INSERT OR IGNORE INTO budgets (month, category, limit_cents, note, created_at) VALUES (?1, ?2, ?3, '示例预算', ?4)",
            params![ym, cat, lim, now],
        )?;
    }

    let holdings = [
        ("510300", "沪深300ETF", "equity", "A-SHARE", "CNY", 35000.0, 3.85, 4.12, Some(acc_broker)),
        ("513100", "纳指100ETF", "fund", "QDII", "CNY", 42000.0, 1.32, 1.56, Some(acc_broker)),
        ("019733", "国债十年ETF", "bond", "A-SHARE", "CNY", 600.0, 102.0, 106.5, Some(acc_broker)),
        ("MMF001", "货币增强基金", "cash", "CASH", "CNY", 58000.0, 1.00, 1.00, Some(acc_cash)),
        ("518880", "黄金ETF", "other", "COMMODITY", "CNY", 4500.0, 4.85, 5.92, Some(acc_broker)),
    ];
    for (sym, name, cls, mkt, cur, qty, cost, price, aid) in holdings {
        tx.execute(
            "INSERT INTO holdings (symbol, name, asset_class, market, currency, quantity, avg_cost, current_price, account_id, note, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, '示例持仓', ?10)",
            params![sym, name, cls, mkt, cur, qty, cost, price, aid, now],
        )?;
    }

    tx.execute(
        "INSERT INTO decisions (title, category, status, estimated_cost_cents, pros, cons, score_impact, score_risk, score_urgency, weighted_score, conclusion, review_date, created_at, updated_at)
         VALUES ('提前偿还部分商业房贷 vs 留存指数定投', '大额财务', 'pending', 20000000, '减少长期利息支出，降低家庭月供压力', '降低流动性，机会成本需对比长期投资回报', 9, 3, 6, 7.8, '建议先保持6个月备用金后再评估利率差', '2027-03-01', ?1, ?1)",
        params![now],
    )?;

    let soon_date = (Utc::now() + chrono::Duration::days(24))
        .format("%Y-%m-%d")
        .to_string();
    tx.execute(
        "INSERT INTO resources (name, resource_type, owner_label, valuation_cents, renewal_cost_cents, expires_on, location_hint, note, created_at, updated_at)
         VALUES ('家用车辆商业保险', '保单', '家庭共有', 12000000, 420000, ?1, '电子保单邮箱归档', '记得提前比价续保', ?2, ?2)",
        params![soon_date, now],
    )?;

    // Sample Dispute + Arguments + Reflection
    tx.execute(
        "INSERT INTO disputes (family_id, title, category, status, summary, boundary_rules, side_a_label, side_b_label, created_by_user_id, created_at, updated_at)
         VALUES (?1, '大额非计划消费是否必须提前双方确认', '财务规则', 'open',
                 '一方未经事前沟通购买了超过家庭月度自由额度的大额数码设备，另一方认为破坏了共同储蓄计划。',
                 '事前约定：单笔超过 3000 元的非紧急消费需提前至少 24 小时协商确认；应急备用金禁止挪用。',
                 '甲方', '乙方', ?2, ?3, ?3)",
        params![auth.family_id, auth.user_id, now],
    )?;
    let dispute_id = tx.last_insert_rowid();

    tx.execute(
        "INSERT INTO dispute_arguments (dispute_id, author_user_id, author_name, party_side, arg_type, title, content, weight_claim, created_at, updated_at)
         VALUES (?1, ?2, '甲方示例', 'side_a', 'bottom_line', '事前已约定 3000 元大额门槛', '今年年初双方共同写明超过 3000 元非刚需支出需提前沟通，本次实际消费 6800 元未告知。', 5, ?3, ?3)",
        params![dispute_id, auth.user_id, now],
    )?;
    tx.execute(
        "INSERT INTO dispute_arguments (dispute_id, author_user_id, author_name, party_side, arg_type, title, content, weight_claim, created_at, updated_at)
         VALUES (?1, ?2, '甲方示例', 'side_a', 'cost_impact', '挤压本月预算结余目标', '该笔支出使本月非必要消费超出预算 180%，直接减少了定投补仓资金。', 4, ?3, ?3)",
        params![dispute_id, auth.user_id, now],
    )?;
    tx.execute(
        "INSERT INTO dispute_arguments (dispute_id, author_user_id, author_name, party_side, arg_type, title, content, weight_claim, created_at, updated_at)
         VALUES (?1, ?2, '乙方示例', 'side_b', 'fact', '活动限时折扣且原设备确实损坏', '旧设备无法正常开机影响办公，当天平台满减节省了 900 元。', 4, ?3, ?3)",
        params![dispute_id, auth.user_id, now],
    )?;
    tx.execute(
        "INSERT INTO dispute_arguments (dispute_id, author_user_id, author_name, party_side, arg_type, title, content, weight_claim, created_at, updated_at)
         VALUES (?1, ?2, '乙方示例', 'side_b', 'emotion_need', '觉得被严格审计很不自在', '自己也有工资收入，每次花钱都要提前报备感觉像被管束。', 3, ?3, ?3)",
        params![dispute_id, auth.user_id, now],
    )?;
    tx.execute(
        "INSERT INTO dispute_reflections (dispute_id, author_user_id, author_name, party_side, entry_type, content, outcome_rating, happened_on, created_at)
         VALUES (?1, ?2, '双方复盘', 'side_a', 'progress', '已初步沟通：后续每人保留每月固定零花钱账户，各自账户内自由支配无需报备，公共账户严格守 3000 元红线。', 4, ?3, ?4)",
        params![dispute_id, auth.user_id, today, now],
    )?;

    // Sample Family Projects + Progress Updates + Reviewer Stance + Immutable History
    tx.execute(
        "INSERT INTO family_projects (family_id, title, category, status, progress_pct, owner_user_id, owner_name, reviewer_name, target_date, description, created_by_user_id, created_at, updated_at)
         VALUES (?1, '家庭应急储备与保险体检升级', '财务与保障', 'in_progress', 65, ?2, ?3, '家庭财务复核人', '2027-02-15',
                 '补齐6个月家庭刚性支出备用金，并重新核查医疗险与定期寿险保额。', ?2, ?4, ?4)",
        params![auth.family_id, auth.user_id, auth.display_name, now],
    )?;
    let proj1_id = tx.last_insert_rowid();
    tx.execute(
        "INSERT INTO project_updates (project_id, author_user_id, author_name, party_side, update_type, progress_pct_snapshot, title, content, revision_no, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, 'milestone', 40, '完成现有保单盘点与缺口测算', '已梳理双方重疾与百万医疗保单，确认需补齐意外险与定期寿险。', 1, ?5, ?5)",
        params![proj1_id, auth.user_id, auth.display_name, auth.party_side, now],
    )?;
    tx.execute(
        "INSERT INTO project_updates (project_id, author_user_id, author_name, party_side, update_type, progress_pct_snapshot, title, content, revision_no, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, 'progress', 65, '货币备用金已划转到位 9.2 万元', '距离 12 万元目标还差 2.8 万元，计划下月奖金发放到位后补齐。', 1, ?5, ?5)",
        params![proj1_id, auth.user_id, auth.display_name, auth.party_side, now],
    )?;
    tx.execute(
        "INSERT INTO project_reviews (project_id, reviewer_user_id, reviewer_name, reviewer_side, progress_pct_at_review, satisfaction, stance, reservation_target, evidence_basis, comment, revision_no, created_at, updated_at)
         VALUES (?1, ?2, '家庭财务复核人', ?3, 65, 'partially_satisfied', 'reserve', 'plan_approach',
                 '货币基金余额截图显示已完成 9.2/12 万元(76.7%)，但备用金全部放在单一T+0货基且未拆分寿险保单方案',
                 '进度执行扎实认可，但对后续3万元配置全部放货基的计划/思路持保留意见，建议对比国债逆回购与纯债组合。', 1, ?4, ?4)",
        params![proj1_id, auth.user_id, auth.party_side, now],
    )?;
    let rev1_id = tx.last_insert_rowid();

    tx.execute(
        "INSERT INTO family_projects (family_id, title, category, status, progress_pct, owner_user_id, owner_name, reviewer_name, target_date, description, created_by_user_id, created_at, updated_at)
         VALUES (?1, '书房与儿童房收纳改造', '居家建设', 'planning', 20, ?2, ?3, '居家验收复核人', '2027-01-20',
                 '整理旧书籍与换季衣物，增加垂直书架和儿童学习区照明。', ?2, ?4, ?4)",
        params![auth.family_id, auth.user_id, auth.display_name, now],
    )?;
    let proj2_id = tx.last_insert_rowid();

    record_history(&tx, &auth, "project", proj1_id, "project", proj1_id, "create", "加载示例项目「家庭应急储备与保险体检升级」(进度 65%)", None, Some(&serde_json::json!({ "id": proj1_id, "progress_pct": 65 })))?;
    record_history(&tx, &auth, "project_review", rev1_id, "project", proj1_id, "review", "加载示例复核：对「家庭应急储备与保险体检升级」的计划/思路持保留意见", None, Some(&serde_json::json!({ "stance": "reserve", "reservation_target": "plan_approach" })))?;
    record_history(&tx, &auth, "project", proj2_id, "project", proj2_id, "create", "加载示例项目「书房与儿童房收纳改造」(进度 20%)", None, Some(&serde_json::json!({ "id": proj2_id, "progress_pct": 20 })))?;
    record_history(&tx, &auth, "dispute", dispute_id, "dispute", dispute_id, "create", "加载示例争议「大额非计划消费是否必须提前双方确认」", None, Some(&serde_json::json!({ "id": dispute_id })))?;

    tx.commit()?;
    state.push_log(format!("demo dataset loaded by '{}'", auth.username));
    Ok(Json(serde_json::json!({ "ok": true })))
}
