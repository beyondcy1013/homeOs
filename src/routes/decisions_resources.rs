use axum::{
    extract::{Path, State},
    Json,
};
use chrono::{NaiveDate, Utc};
use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthSession,
    error::AppError,
    routes::projects_history::record_history,
    state::AppState,
};

#[derive(Debug, Serialize)]
pub struct DecisionDto {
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

#[derive(Debug, Deserialize)]
pub struct DecisionPayload {
    pub title: String,
    pub category: String,
    #[serde(default = "default_pending")]
    pub status: String,
    #[serde(default)]
    pub estimated_cost_cents: i64,
    #[serde(default)]
    pub pros: String,
    #[serde(default)]
    pub cons: String,
    #[serde(default = "default_five")]
    pub score_impact: i64,
    #[serde(default = "default_five")]
    pub score_risk: i64,
    #[serde(default = "default_five")]
    pub score_urgency: i64,
    #[serde(default)]
    pub conclusion: String,
    #[serde(default)]
    pub review_date: String,
}

#[derive(Debug, Serialize)]
pub struct ResourceDto {
    pub id: i64,
    pub name: String,
    pub resource_type: String,
    pub owner_label: String,
    pub valuation_cents: i64,
    pub renewal_cost_cents: i64,
    pub expires_on: String,
    pub days_until_expiry: Option<i64>,
    pub expiring_soon: bool,
    pub location_hint: String,
    pub note: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct ResourcePayload {
    pub name: String,
    pub resource_type: String,
    #[serde(default = "default_owner")]
    pub owner_label: String,
    #[serde(default)]
    pub valuation_cents: i64,
    #[serde(default)]
    pub renewal_cost_cents: i64,
    #[serde(default)]
    pub expires_on: String,
    #[serde(default)]
    pub location_hint: String,
    #[serde(default)]
    pub note: String,
}

fn default_pending() -> String {
    "pending".to_string()
}

fn default_five() -> i64 {
    5
}

fn default_owner() -> String {
    "家庭共有".to_string()
}

fn calc_weighted_score(impact: i64, risk: i64, urgency: i64) -> f64 {
    let i = impact.clamp(1, 10) as f64;
    let r = risk.clamp(1, 10) as f64;
    let u = urgency.clamp(1, 10) as f64;
    let score = i * 0.5 + (11.0 - r) * 0.3 + u * 0.2;
    (score * 100.0).round() / 100.0
}

pub fn days_until_date(date_str: &str) -> Option<i64> {
    let trimmed = date_str.trim();
    if trimmed.is_empty() {
        return None;
    }
    let target = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").ok()?;
    let today = Utc::now().date_naive();
    Some((target - today).num_days())
}

pub async fn list_decisions(
    State(state): State<AppState>,
    _auth: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let mut stmt = db.prepare(
        "SELECT id, title, category, status, estimated_cost_cents, pros, cons,
                score_impact, score_risk, score_urgency, weighted_score,
                conclusion, review_date, created_at, updated_at
         FROM decisions
         ORDER BY CASE status WHEN 'pending' THEN 0 WHEN 'approved' THEN 1 ELSE 2 END,
                  weighted_score DESC, id DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(DecisionDto {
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
    })?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(Json(serde_json::json!({ "ok": true, "items": items })))
}

pub async fn create_decision(
    State(state): State<AppState>,
    auth: AuthSession,
    Json(payload): Json<DecisionPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let title = payload.title.trim();
    if title.is_empty() {
        return Err(AppError::BadRequest("决策事项标题不能为空".to_string()));
    }
    let status = match payload.status.trim() {
        "pending" | "approved" | "rejected" | "archived" => payload.status.trim(),
        _ => return Err(AppError::BadRequest("无效的决策状态".to_string())),
    };
    let impact = payload.score_impact.clamp(1, 10);
    let risk = payload.score_risk.clamp(1, 10);
    let urgency = payload.score_urgency.clamp(1, 10);
    let weighted = calc_weighted_score(impact, risk, urgency);
    let now = Utc::now().to_rfc3339();

    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    db.execute(
        "INSERT INTO decisions
         (title, category, status, estimated_cost_cents, pros, cons, score_impact, score_risk, score_urgency, weighted_score, conclusion, review_date, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13)",
        params![
            title,
            payload.category.trim(),
            status,
            payload.estimated_cost_cents,
            payload.pros.trim(),
            payload.cons.trim(),
            impact,
            risk,
            urgency,
            weighted,
            payload.conclusion.trim(),
            payload.review_date.trim(),
            now
        ],
    )?;
    let id = db.last_insert_rowid();
    let after = serde_json::json!({ "id": id, "title": title, "status": status, "weighted_score": weighted });
    record_history(&db, &auth, "decision", id, "decision", id, "create", &format!("创建决策提案「{title}」"), None, Some(&after))?;
    Ok(Json(serde_json::json!({ "ok": true, "id": id, "weighted_score": weighted })))
}

pub async fn update_decision(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
    Json(payload): Json<DecisionPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let title = payload.title.trim();
    if title.is_empty() {
        return Err(AppError::BadRequest("决策事项标题不能为空".to_string()));
    }
    let status = match payload.status.trim() {
        "pending" | "approved" | "rejected" | "archived" => payload.status.trim(),
        _ => return Err(AppError::BadRequest("无效的决策状态".to_string())),
    };
    let impact = payload.score_impact.clamp(1, 10);
    let risk = payload.score_risk.clamp(1, 10);
    let urgency = payload.score_urgency.clamp(1, 10);
    let weighted = calc_weighted_score(impact, risk, urgency);
    let now = Utc::now().to_rfc3339();

    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let changed = db.execute(
        "UPDATE decisions
         SET title = ?1, category = ?2, status = ?3, estimated_cost_cents = ?4,
             pros = ?5, cons = ?6, score_impact = ?7, score_risk = ?8, score_urgency = ?9,
             weighted_score = ?10, conclusion = ?11, review_date = ?12, updated_at = ?13
         WHERE id = ?14",
        params![
            title,
            payload.category.trim(),
            status,
            payload.estimated_cost_cents,
            payload.pros.trim(),
            payload.cons.trim(),
            impact,
            risk,
            urgency,
            weighted,
            payload.conclusion.trim(),
            payload.review_date.trim(),
            now,
            id
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound("决策记录不存在".to_string()));
    }
    let after = serde_json::json!({ "id": id, "title": title, "status": status, "weighted_score": weighted, "conclusion": payload.conclusion.trim() });
    record_history(&db, &auth, "decision", id, "decision", id, "update", &format!("修改决策「{title}」(状态 {status})"), None, Some(&after))?;
    Ok(Json(serde_json::json!({ "ok": true, "weighted_score": weighted })))
}

pub async fn delete_decision(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let changed = db.execute("DELETE FROM decisions WHERE id = ?1", params![id])?;
    if changed == 0 {
        return Err(AppError::NotFound("决策记录不存在".to_string()));
    }
    record_history(&db, &auth, "decision", id, "decision", id, "delete", &format!("删除决策记录 #{id}"), None, None)?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn list_resources(
    State(state): State<AppState>,
    _auth: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let mut stmt = db.prepare(
        "SELECT id, name, resource_type, owner_label, valuation_cents, renewal_cost_cents,
                expires_on, location_hint, note, created_at, updated_at
         FROM resources
         ORDER BY CASE WHEN expires_on = '' THEN 1 ELSE 0 END, expires_on ASC, id DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        let expires_on: String = r.get(6)?;
        let days = days_until_date(&expires_on);
        let soon = days.map(|d| d <= 60).unwrap_or(false);
        Ok(ResourceDto {
            id: r.get(0)?,
            name: r.get(1)?,
            resource_type: r.get(2)?,
            owner_label: r.get(3)?,
            valuation_cents: r.get(4)?,
            renewal_cost_cents: r.get(5)?,
            expires_on,
            days_until_expiry: days,
            expiring_soon: soon,
            location_hint: r.get(7)?,
            note: r.get(8)?,
            created_at: r.get(9)?,
            updated_at: r.get(10)?,
        })
    })?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(Json(serde_json::json!({ "ok": true, "items": items })))
}

pub async fn create_resource(
    State(state): State<AppState>,
    auth: AuthSession,
    Json(payload): Json<ResourcePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let name = payload.name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("资源名称不能为空".to_string()));
    }
    let expires_on = payload.expires_on.trim();
    if !expires_on.is_empty() && days_until_date(expires_on).is_none() {
        return Err(AppError::BadRequest("到期日期格式应为 YYYY-MM-DD".to_string()));
    }
    let now = Utc::now().to_rfc3339();
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    db.execute(
        "INSERT INTO resources
         (name, resource_type, owner_label, valuation_cents, renewal_cost_cents, expires_on, location_hint, note, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
        params![
            name,
            payload.resource_type.trim(),
            payload.owner_label.trim(),
            payload.valuation_cents,
            payload.renewal_cost_cents,
            expires_on,
            payload.location_hint.trim(),
            payload.note.trim(),
            now
        ],
    )?;
    let id = db.last_insert_rowid();
    let after = serde_json::json!({ "id": id, "name": name, "resource_type": payload.resource_type.trim(), "expires_on": expires_on });
    record_history(&db, &auth, "resource", id, "resource", id, "create", &format!("登记家庭资源「{name}」"), None, Some(&after))?;
    Ok(Json(serde_json::json!({ "ok": true, "id": id })))
}

pub async fn update_resource(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
    Json(payload): Json<ResourcePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let name = payload.name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("资源名称不能为空".to_string()));
    }
    let expires_on = payload.expires_on.trim();
    if !expires_on.is_empty() && days_until_date(expires_on).is_none() {
        return Err(AppError::BadRequest("到期日期格式应为 YYYY-MM-DD".to_string()));
    }
    let now = Utc::now().to_rfc3339();
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let changed = db.execute(
        "UPDATE resources
         SET name = ?1, resource_type = ?2, owner_label = ?3, valuation_cents = ?4,
             renewal_cost_cents = ?5, expires_on = ?6, location_hint = ?7, note = ?8, updated_at = ?9
         WHERE id = ?10",
        params![
            name,
            payload.resource_type.trim(),
            payload.owner_label.trim(),
            payload.valuation_cents,
            payload.renewal_cost_cents,
            expires_on,
            payload.location_hint.trim(),
            payload.note.trim(),
            now,
            id
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound("资源记录不存在".to_string()));
    }
    let after = serde_json::json!({ "id": id, "name": name, "expires_on": expires_on });
    record_history(&db, &auth, "resource", id, "resource", id, "update", &format!("更新家庭资源「{name}」"), None, Some(&after))?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn delete_resource(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let changed = db.execute("DELETE FROM resources WHERE id = ?1", params![id])?;
    if changed == 0 {
        return Err(AppError::NotFound("资源记录不存在".to_string()));
    }
    record_history(&db, &auth, "resource", id, "resource", id, "delete", &format!("删除家庭资源 #{id}"), None, None)?;
    Ok(Json(serde_json::json!({ "ok": true })))
}
