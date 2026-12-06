use axum::{
    extract::{Path, State},
    Json,
};
use chrono::{Duration, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::time::Duration as StdDuration;

use crate::{
    auth::AuthSession,
    error::AppError,
    routes::{get_setting, projects_history::record_history},
    state::AppState,
};

#[derive(Debug, Serialize)]
pub struct DisputeSummaryDto {
    pub id: i64,
    pub title: String,
    pub category: String,
    pub status: String,
    pub summary: String,
    pub boundary_rules: String,
    pub side_a_label: String,
    pub side_b_label: String,
    pub side_a_count: i64,
    pub side_b_count: i64,
    pub rulings_count: i64,
    pub reflections_count: i64,
    pub latest_ruling: Option<DisputeRulingDto>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct DisputeArgumentDto {
    pub id: i64,
    pub dispute_id: i64,
    pub author_user_id: i64,
    pub author_name: String,
    pub party_side: String,
    pub arg_type: String,
    pub title: String,
    pub content: String,
    pub weight_claim: i64,
    pub can_edit: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BoundaryCheckItem {
    pub dimension: String,
    pub status: String,
    pub side_affected: String,
    pub detail: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PointRulingItem {
    pub argument_id: i64,
    pub party_side: String,
    pub title: String,
    pub verdict: String,
    pub reason: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FactsEmotionsAnalysis {
    pub side_a_facts: Vec<String>,
    pub side_b_facts: Vec<String>,
    pub emotional_or_unverified: Vec<String>,
    pub core_conflict: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ActionItemsPlan {
    pub side_a_actions: Vec<String>,
    pub side_b_actions: Vec<String>,
    pub shared_rule_update: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct DisputeRulingDto {
    pub id: i64,
    pub dispute_id: i64,
    pub round_no: i64,
    pub engine: String,
    pub model_name: String,
    pub step1_facts_emotions: FactsEmotionsAnalysis,
    pub step2_boundary_checks: Vec<BoundaryCheckItem>,
    pub step3_point_rulings: Vec<PointRulingItem>,
    pub primary_supported_side: String,
    pub ratio_side_a: i64,
    pub ratio_side_b: i64,
    pub decisive_verdict: String,
    pub anti_fence_sitting_note: String,
    pub action_items: ActionItemsPlan,
    pub review_date: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct DisputeReflectionDto {
    pub id: i64,
    pub dispute_id: i64,
    pub author_user_id: i64,
    pub author_name: String,
    pub party_side: String,
    pub entry_type: String,
    pub content: String,
    pub outcome_rating: i64,
    pub happened_on: String,
    pub can_delete: bool,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct DisputePayload {
    pub title: String,
    #[serde(default = "default_dispute_cat")]
    pub category: String,
    #[serde(default = "default_open")]
    pub status: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub boundary_rules: String,
    #[serde(default = "default_side_a_label")]
    pub side_a_label: String,
    #[serde(default = "default_side_b_label")]
    pub side_b_label: String,
}

#[derive(Debug, Deserialize)]
pub struct ArgumentPayload {
    pub party_side: Option<String>,
    #[serde(default = "default_fact")]
    pub arg_type: String,
    pub title: String,
    pub content: String,
    #[serde(default = "default_weight")]
    pub weight_claim: i64,
}

#[derive(Debug, Deserialize)]
pub struct AdjudicatePayload {
    #[serde(default = "default_auto")]
    pub engine: String,
}

#[derive(Debug, Deserialize)]
pub struct ReflectionPayload {
    #[serde(default = "default_progress")]
    pub entry_type: String,
    pub content: String,
    #[serde(default = "default_weight")]
    pub outcome_rating: i64,
    pub happened_on: Option<String>,
}

fn default_dispute_cat() -> String {
    "家庭分工".to_string()
}
fn default_open() -> String {
    "open".to_string()
}
fn default_side_a_label() -> String {
    "甲方".to_string()
}
fn default_side_b_label() -> String {
    "乙方".to_string()
}
fn default_fact() -> String {
    "fact".to_string()
}
fn default_weight() -> i64 {
    3
}
fn default_auto() -> String {
    "auto".to_string()
}
fn default_progress() -> String {
    "progress".to_string()
}

fn ensure_dispute_in_family(
    conn: &Connection,
    dispute_id: i64,
    family_id: i64,
) -> Result<(String, String, String, String, String, String, String), AppError> {
    let row: Option<(i64, String, String, String, String, String, String, String)> = conn
        .query_row(
            "SELECT family_id, title, category, status, summary, boundary_rules, side_a_label, side_b_label
             FROM disputes WHERE id = ?1",
            params![dispute_id],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                ))
            },
        )
        .optional()?;
    let Some((fid, title, category, status, summary, boundary_rules, side_a, side_b)) = row else {
        return Err(AppError::NotFound("争议事项不存在".to_string()));
    };
    if fid != family_id {
        return Err(AppError::Forbidden("无权访问其他家庭的争议数据".to_string()));
    }
    Ok((title, category, status, summary, boundary_rules, side_a, side_b))
}

fn parse_ruling_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<DisputeRulingDto> {
    let s1_str: String = r.get(5)?;
    let s2_str: String = r.get(6)?;
    let s3_str: String = r.get(7)?;
    let act_str: String = r.get(13)?;

    let step1_facts_emotions: FactsEmotionsAnalysis = serde_json::from_str(&s1_str).unwrap_or(
        FactsEmotionsAnalysis {
            side_a_facts: vec![],
            side_b_facts: vec![],
            emotional_or_unverified: vec![],
            core_conflict: String::new(),
        },
    );
    let step2_boundary_checks: Vec<BoundaryCheckItem> =
        serde_json::from_str(&s2_str).unwrap_or_default();
    let step3_point_rulings: Vec<PointRulingItem> =
        serde_json::from_str(&s3_str).unwrap_or_default();
    let action_items: ActionItemsPlan = serde_json::from_str(&act_str).unwrap_or(ActionItemsPlan {
        side_a_actions: vec![],
        side_b_actions: vec![],
        shared_rule_update: String::new(),
    });

    Ok(DisputeRulingDto {
        id: r.get(0)?,
        dispute_id: r.get(1)?,
        round_no: r.get(2)?,
        engine: r.get(3)?,
        model_name: r.get(4)?,
        step1_facts_emotions,
        step2_boundary_checks,
        step3_point_rulings,
        primary_supported_side: r.get(8)?,
        ratio_side_a: r.get(9)?,
        ratio_side_b: r.get(10)?,
        decisive_verdict: r.get(11)?,
        anti_fence_sitting_note: r.get(12)?,
        action_items,
        review_date: r.get(14)?,
        created_at: r.get(15)?,
    })
}

pub async fn list_disputes(
    State(state): State<AppState>,
    auth: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let mut stmt = db.prepare(
        "SELECT d.id, d.title, d.category, d.status, d.summary, d.boundary_rules,
                d.side_a_label, d.side_b_label, d.created_at, d.updated_at,
                (SELECT COUNT(*) FROM dispute_arguments a WHERE a.dispute_id = d.id AND a.party_side = 'side_a'),
                (SELECT COUNT(*) FROM dispute_arguments a WHERE a.dispute_id = d.id AND a.party_side = 'side_b'),
                (SELECT COUNT(*) FROM dispute_rulings r WHERE r.dispute_id = d.id),
                (SELECT COUNT(*) FROM dispute_reflections f WHERE f.dispute_id = d.id)
         FROM disputes d
         WHERE d.family_id = ?1
         ORDER BY CASE d.status WHEN 'open' THEN 0 WHEN 'ruled' THEN 1 ELSE 2 END, d.id DESC",
    )?;
    let rows = stmt.query_map(params![auth.family_id], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
            r.get::<_, String>(5)?,
            r.get::<_, String>(6)?,
            r.get::<_, String>(7)?,
            r.get::<_, String>(8)?,
            r.get::<_, String>(9)?,
            r.get::<_, i64>(10)?,
            r.get::<_, i64>(11)?,
            r.get::<_, i64>(12)?,
            r.get::<_, i64>(13)?,
        ))
    })?;
    let mut items = Vec::new();
    for row in rows {
        let (
            id,
            title,
            category,
            status,
            summary,
            boundary_rules,
            side_a_label,
            side_b_label,
            created_at,
            updated_at,
            side_a_count,
            side_b_count,
            rulings_count,
            reflections_count,
        ) = row?;

        let latest_ruling = db
            .query_row(
                "SELECT id, dispute_id, round_no, engine, model_name,
                        step1_facts_emotions_json, step2_boundary_checks_json, step3_point_rulings_json,
                        primary_supported_side, ratio_side_a, ratio_side_b,
                        decisive_verdict, anti_fence_sitting_note, action_items_json, review_date, created_at
                 FROM dispute_rulings WHERE dispute_id = ?1 ORDER BY round_no DESC LIMIT 1",
                params![id],
                parse_ruling_row,
            )
            .optional()?;

        items.push(DisputeSummaryDto {
            id,
            title,
            category,
            status,
            summary,
            boundary_rules,
            side_a_label,
            side_b_label,
            side_a_count,
            side_b_count,
            rulings_count,
            reflections_count,
            latest_ruling,
            created_at,
            updated_at,
        });
    }
    Ok(Json(serde_json::json!({ "ok": true, "items": items })))
}

pub async fn create_dispute(
    State(state): State<AppState>,
    auth: AuthSession,
    Json(payload): Json<DisputePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let title = payload.title.trim();
    if title.is_empty() {
        return Err(AppError::BadRequest("争议标题不能为空".to_string()));
    }
    let status = match payload.status.trim() {
        "open" | "ruled" | "resolved" | "archived" => payload.status.trim(),
        _ => "open",
    };
    let now = Utc::now().to_rfc3339();
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    db.execute(
        "INSERT INTO disputes
         (family_id, title, category, status, summary, boundary_rules, side_a_label, side_b_label, created_by_user_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)",
        params![
            auth.family_id,
            title,
            payload.category.trim(),
            status,
            payload.summary.trim(),
            payload.boundary_rules.trim(),
            payload.side_a_label.trim(),
            payload.side_b_label.trim(),
            auth.user_id,
            now
        ],
    )?;
    let id = db.last_insert_rowid();
    let after = serde_json::json!({
        "id": id,
        "title": title,
        "category": payload.category.trim(),
        "status": status,
        "summary": payload.summary.trim(),
        "boundary_rules": payload.boundary_rules.trim()
    });
    record_history(
        &db,
        &auth,
        "dispute",
        id,
        "dispute",
        id,
        "create",
        &format!("发起家庭争议「{title}」"),
        None,
        Some(&after),
    )?;
    state.push_log(format!("dispute created id={id} by '{}'", auth.username));
    Ok(Json(serde_json::json!({ "ok": true, "id": id })))
}

pub async fn get_dispute_detail(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let (title, category, status, summary, boundary_rules, side_a_label, side_b_label) =
        ensure_dispute_in_family(&db, id, auth.family_id)?;

    let (created_at, updated_at): (String, String) = db.query_row(
        "SELECT created_at, updated_at FROM disputes WHERE id = ?1",
        params![id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;

    let mut arg_stmt = db.prepare(
        "SELECT id, dispute_id, author_user_id, author_name, party_side, arg_type, title, content, weight_claim, created_at, updated_at
         FROM dispute_arguments WHERE dispute_id = ?1 ORDER BY id ASC",
    )?;
    let arguments = arg_stmt
        .query_map(params![id], |r| {
            let author_id: i64 = r.get(2)?;
            Ok(DisputeArgumentDto {
                id: r.get(0)?,
                dispute_id: r.get(1)?,
                author_user_id: author_id,
                author_name: r.get(3)?,
                party_side: r.get(4)?,
                arg_type: r.get(5)?,
                title: r.get(6)?,
                content: r.get(7)?,
                weight_claim: r.get(8)?,
                can_edit: author_id == auth.user_id,
                created_at: r.get(9)?,
                updated_at: r.get(10)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut rul_stmt = db.prepare(
        "SELECT id, dispute_id, round_no, engine, model_name,
                step1_facts_emotions_json, step2_boundary_checks_json, step3_point_rulings_json,
                primary_supported_side, ratio_side_a, ratio_side_b,
                decisive_verdict, anti_fence_sitting_note, action_items_json, review_date, created_at
         FROM dispute_rulings WHERE dispute_id = ?1 ORDER BY round_no DESC",
    )?;
    let rulings = rul_stmt
        .query_map(params![id], parse_ruling_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let mut ref_stmt = db.prepare(
        "SELECT id, dispute_id, author_user_id, author_name, party_side, entry_type, content, outcome_rating, happened_on, created_at
         FROM dispute_reflections WHERE dispute_id = ?1 ORDER BY happened_on DESC, id DESC",
    )?;
    let reflections = ref_stmt
        .query_map(params![id], |r| {
            let author_id: i64 = r.get(2)?;
            Ok(DisputeReflectionDto {
                id: r.get(0)?,
                dispute_id: r.get(1)?,
                author_user_id: author_id,
                author_name: r.get(3)?,
                party_side: r.get(4)?,
                entry_type: r.get(5)?,
                content: r.get(6)?,
                outcome_rating: r.get(7)?,
                happened_on: r.get(8)?,
                can_delete: author_id == auth.user_id,
                created_at: r.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "dispute": {
            "id": id,
            "title": title,
            "category": category,
            "status": status,
            "summary": summary,
            "boundary_rules": boundary_rules,
            "side_a_label": side_a_label,
            "side_b_label": side_b_label,
            "created_at": created_at,
            "updated_at": updated_at
        },
        "arguments": arguments,
        "rulings": rulings,
        "reflections": reflections
    })))
}

pub async fn update_dispute(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
    Json(payload): Json<DisputePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let title = payload.title.trim();
    if title.is_empty() {
        return Err(AppError::BadRequest("争议标题不能为空".to_string()));
    }
    let status = match payload.status.trim() {
        "open" | "ruled" | "resolved" | "archived" => payload.status.trim(),
        _ => return Err(AppError::BadRequest("无效的争议状态".to_string())),
    };
    let now = Utc::now().to_rfc3339();
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let (old_title, old_cat, old_status, old_sum, old_rules, _, _) =
        ensure_dispute_in_family(&db, id, auth.family_id)?;
    let before = serde_json::json!({
        "id": id,
        "title": old_title,
        "category": old_cat,
        "status": old_status,
        "summary": old_sum,
        "boundary_rules": old_rules
    });
    db.execute(
        "UPDATE disputes
         SET title = ?1, category = ?2, status = ?3, summary = ?4, boundary_rules = ?5,
             side_a_label = ?6, side_b_label = ?7, updated_at = ?8
         WHERE id = ?9",
        params![
            title,
            payload.category.trim(),
            status,
            payload.summary.trim(),
            payload.boundary_rules.trim(),
            payload.side_a_label.trim(),
            payload.side_b_label.trim(),
            now,
            id
        ],
    )?;
    let after = serde_json::json!({
        "id": id,
        "title": title,
        "category": payload.category.trim(),
        "status": status,
        "summary": payload.summary.trim(),
        "boundary_rules": payload.boundary_rules.trim()
    });
    record_history(
        &db,
        &auth,
        "dispute",
        id,
        "dispute",
        id,
        "update",
        &format!("修改争议「{title}」(状态 {status})"),
        Some(&before),
        Some(&after),
    )?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn delete_dispute(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let (old_title, old_cat, old_status, old_sum, old_rules, _, _) =
        ensure_dispute_in_family(&db, id, auth.family_id)?;
    let before = serde_json::json!({
        "id": id,
        "title": old_title,
        "category": old_cat,
        "status": old_status,
        "summary": old_sum,
        "boundary_rules": old_rules
    });
    db.execute("DELETE FROM disputes WHERE id = ?1", params![id])?;
    record_history(
        &db,
        &auth,
        "dispute",
        id,
        "dispute",
        id,
        "delete",
        &format!("删除争议「{old_title}」"),
        Some(&before),
        None,
    )?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

fn validate_arg_type(arg_type: &str) -> Result<&str, AppError> {
    match arg_type.trim() {
        "fact" | "principle" | "bottom_line" | "cost_impact" | "emotion_need" | "evidence" => {
            Ok(arg_type.trim())
        }
        _ => Err(AppError::BadRequest("无效的道理类型".to_string())),
    }
}

pub async fn add_argument(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(dispute_id): Path<i64>,
    Json(payload): Json<ArgumentPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let title = payload.title.trim();
    let content = payload.content.trim();
    if title.is_empty() || content.is_empty() {
        return Err(AppError::BadRequest("论点标题与具体道理均不能为空".to_string()));
    }
    let arg_type = validate_arg_type(&payload.arg_type)?;
    let weight_claim = payload.weight_claim.clamp(1, 5);

    // Enforce authentic side attribution per account:
    // side_a / side_b accounts can only post for their own side; generic 'member' may choose side_a or side_b.
    let party_side = if auth.party_side == "side_a" || auth.party_side == "side_b" {
        auth.party_side.clone()
    } else {
        match payload.party_side.as_deref().map(str::trim) {
            Some("side_a") => "side_a".to_string(),
            Some("side_b") => "side_b".to_string(),
            _ => "side_a".to_string(),
        }
    };

    let now = Utc::now().to_rfc3339();
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    ensure_dispute_in_family(&db, dispute_id, auth.family_id)?;
    db.execute(
        "INSERT INTO dispute_arguments
         (dispute_id, author_user_id, author_name, party_side, arg_type, title, content, weight_claim, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
        params![
            dispute_id,
            auth.user_id,
            auth.display_name,
            party_side,
            arg_type,
            title,
            content,
            weight_claim,
            now
        ],
    )?;
    let id = db.last_insert_rowid();
    db.execute(
        "UPDATE disputes SET updated_at = ?1 WHERE id = ?2",
        params![now, dispute_id],
    )?;
    let after = serde_json::json!({
        "id": id,
        "dispute_id": dispute_id,
        "party_side": party_side,
        "arg_type": arg_type,
        "title": title,
        "content": content,
        "weight_claim": weight_claim
    });
    record_history(
        &db,
        &auth,
        "dispute_argument",
        id,
        "dispute",
        dispute_id,
        "create",
        &format!("提交争议道理「{title}」({party_side})"),
        None,
        Some(&after),
    )?;
    Ok(Json(serde_json::json!({ "ok": true, "id": id, "party_side": party_side })))
}

pub async fn update_argument(
    State(state): State<AppState>,
    auth: AuthSession,
    Path((dispute_id, arg_id)): Path<(i64, i64)>,
    Json(payload): Json<ArgumentPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let title = payload.title.trim();
    let content = payload.content.trim();
    if title.is_empty() || content.is_empty() {
        return Err(AppError::BadRequest("论点标题与具体道理均不能为空".to_string()));
    }
    let arg_type = validate_arg_type(&payload.arg_type)?;
    let weight_claim = payload.weight_claim.clamp(1, 5);
    let now = Utc::now().to_rfc3339();

    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    ensure_dispute_in_family(&db, dispute_id, auth.family_id)?;
    let old_row: Option<(i64, String, String, String, i64)> = db
        .query_row(
            "SELECT author_user_id, arg_type, title, content, weight_claim FROM dispute_arguments WHERE id = ?1 AND dispute_id = ?2",
            params![arg_id, dispute_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .optional()?;
    let Some((aid, old_type, old_title, old_content, old_w)) = old_row else {
        return Err(AppError::NotFound("论点记录不存在".to_string()));
    };
    if aid != auth.user_id {
        return Err(AppError::Forbidden(
            "仅允许修改本人账号提交的道理，禁止篡改对方陈述".to_string(),
        ));
    }
    let before = serde_json::json!({
        "id": arg_id,
        "arg_type": old_type,
        "title": old_title,
        "content": old_content,
        "weight_claim": old_w
    });
    db.execute(
        "UPDATE dispute_arguments
         SET arg_type = ?1, title = ?2, content = ?3, weight_claim = ?4, updated_at = ?5
         WHERE id = ?6",
        params![arg_type, title, content, weight_claim, now, arg_id],
    )?;
    let after = serde_json::json!({
        "id": arg_id,
        "arg_type": arg_type,
        "title": title,
        "content": content,
        "weight_claim": weight_claim
    });
    record_history(
        &db,
        &auth,
        "dispute_argument",
        arg_id,
        "dispute",
        dispute_id,
        "update",
        &format!("修改争议道理「{title}」"),
        Some(&before),
        Some(&after),
    )?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn delete_argument(
    State(state): State<AppState>,
    auth: AuthSession,
    Path((dispute_id, arg_id)): Path<(i64, i64)>,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    ensure_dispute_in_family(&db, dispute_id, auth.family_id)?;
    let old_row: Option<(i64, String, String, String)> = db
        .query_row(
            "SELECT author_user_id, arg_type, title, content FROM dispute_arguments WHERE id = ?1 AND dispute_id = ?2",
            params![arg_id, dispute_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((aid, old_type, old_title, old_content)) = old_row else {
        return Err(AppError::NotFound("论点记录不存在".to_string()));
    };
    if aid != auth.user_id {
        return Err(AppError::Forbidden(
            "仅允许删除本人账号提交的道理，禁止删除对方陈述".to_string(),
        ));
    }
    let before = serde_json::json!({
        "id": arg_id,
        "arg_type": old_type,
        "title": old_title,
        "content": old_content
    });
    db.execute("DELETE FROM dispute_arguments WHERE id = ?1", params![arg_id])?;
    record_history(
        &db,
        &auth,
        "dispute_argument",
        arg_id,
        "dispute",
        dispute_id,
        "delete",
        &format!("删除争议道理「{old_title}」"),
        Some(&before),
        None,
    )?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn add_reflection(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(dispute_id): Path<i64>,
    Json(payload): Json<ReflectionPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let content = payload.content.trim();
    if content.is_empty() {
        return Err(AppError::BadRequest("进展/反思内容不能为空".to_string()));
    }
    let entry_type = match payload.entry_type.trim() {
        "progress" | "execution_check" | "reflection" | "apology" | "agreement_update" => {
            payload.entry_type.trim()
        }
        _ => return Err(AppError::BadRequest("无效的记录类型".to_string())),
    };
    let outcome_rating = payload.outcome_rating.clamp(1, 5);
    let happened_on = payload
        .happened_on
        .as_deref()
        .map(str::trim)
        .filter(|s| s.len() >= 10)
        .map(str::to_string)
        .unwrap_or_else(|| Utc::now().format("%Y-%m-%d").to_string());
    let now = Utc::now().to_rfc3339();

    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    ensure_dispute_in_family(&db, dispute_id, auth.family_id)?;
    db.execute(
        "INSERT INTO dispute_reflections
         (dispute_id, author_user_id, author_name, party_side, entry_type, content, outcome_rating, happened_on, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            dispute_id,
            auth.user_id,
            auth.display_name,
            auth.party_side,
            entry_type,
            content,
            outcome_rating,
            happened_on,
            now
        ],
    )?;
    let id = db.last_insert_rowid();
    db.execute(
        "UPDATE disputes SET updated_at = ?1 WHERE id = ?2",
        params![now, dispute_id],
    )?;
    let after = serde_json::json!({
        "id": id,
        "entry_type": entry_type,
        "content": content,
        "outcome_rating": outcome_rating,
        "happened_on": happened_on
    });
    record_history(
        &db,
        &auth,
        "dispute_reflection",
        id,
        "dispute",
        dispute_id,
        "append_reflection",
        &format!("补充争议事后进展/反思 ({entry_type}, 评分 {outcome_rating}/5)"),
        None,
        Some(&after),
    )?;
    Ok(Json(serde_json::json!({ "ok": true, "id": id })))
}

pub async fn delete_reflection(
    State(state): State<AppState>,
    auth: AuthSession,
    Path((dispute_id, ref_id)): Path<(i64, i64)>,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    ensure_dispute_in_family(&db, dispute_id, auth.family_id)?;
    let old_row: Option<(i64, String, String)> = db
        .query_row(
            "SELECT author_user_id, entry_type, content FROM dispute_reflections WHERE id = ?1 AND dispute_id = ?2",
            params![ref_id, dispute_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let Some((aid, old_type, old_content)) = old_row else {
        return Err(AppError::NotFound("进展记录不存在".to_string()));
    };
    if aid != auth.user_id {
        return Err(AppError::Forbidden("仅允许删除本人记录的进展与反思".to_string()));
    }
    let before = serde_json::json!({ "id": ref_id, "entry_type": old_type, "content": old_content });
    db.execute("DELETE FROM dispute_reflections WHERE id = ?1", params![ref_id])?;
    record_history(
        &db,
        &auth,
        "dispute_reflection",
        ref_id,
        "dispute",
        dispute_id,
        "delete",
        "删除事后进展/反思记录",
        Some(&before),
        None,
    )?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Debug, Deserialize)]
struct LlmRulingOutput {
    step1_facts_emotions: FactsEmotionsAnalysis,
    step2_boundary_checks: Vec<BoundaryCheckItem>,
    step3_point_rulings: Vec<PointRulingItem>,
    primary_supported_side: String,
    ratio_side_a: i64,
    ratio_side_b: i64,
    decisive_verdict: String,
    anti_fence_sitting_note: String,
    action_items: ActionItemsPlan,
    review_date: Option<String>,
}

struct AdjudicateContext {
    title: String,
    category: String,
    summary: String,
    boundary_rules: String,
    side_a_label: String,
    side_b_label: String,
    arguments: Vec<DisputeArgumentDto>,
    reflections: Vec<DisputeReflectionDto>,
    ai_base_url: String,
    ai_api_key: String,
    ai_model: String,
}

pub async fn adjudicate_dispute(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(dispute_id): Path<i64>,
    payload: Option<Json<AdjudicatePayload>>,
) -> Result<Json<serde_json::Value>, AppError> {
    let requested_engine = payload
        .map(|p| p.0.engine.trim().to_lowercase())
        .unwrap_or_else(|| "auto".to_string());

    let ctx = {
        let db = state
            .db
            .lock()
            .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
        let (title, category, _status, summary, boundary_rules, side_a_label, side_b_label) =
            ensure_dispute_in_family(&db, dispute_id, auth.family_id)?;

        let mut arg_stmt = db.prepare(
            "SELECT id, dispute_id, author_user_id, author_name, party_side, arg_type, title, content, weight_claim, created_at, updated_at
             FROM dispute_arguments WHERE dispute_id = ?1 ORDER BY id ASC",
        )?;
        let arguments = arg_stmt
            .query_map(params![dispute_id], |r| {
                let author_id: i64 = r.get(2)?;
                Ok(DisputeArgumentDto {
                    id: r.get(0)?,
                    dispute_id: r.get(1)?,
                    author_user_id: author_id,
                    author_name: r.get(3)?,
                    party_side: r.get(4)?,
                    arg_type: r.get(5)?,
                    title: r.get(6)?,
                    content: r.get(7)?,
                    weight_claim: r.get(8)?,
                    can_edit: author_id == auth.user_id,
                    created_at: r.get(9)?,
                    updated_at: r.get(10)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        if arguments.is_empty() {
            return Err(AppError::BadRequest(
                "请至少由一方提交 1 条以上道理后再请求 AI 边界裁决".to_string(),
            ));
        }

        let mut ref_stmt = db.prepare(
            "SELECT id, dispute_id, author_user_id, author_name, party_side, entry_type, content, outcome_rating, happened_on, created_at
             FROM dispute_reflections WHERE dispute_id = ?1 ORDER BY happened_on DESC LIMIT 10",
        )?;
        let reflections = ref_stmt
            .query_map(params![dispute_id], |r| {
                let author_id: i64 = r.get(2)?;
                Ok(DisputeReflectionDto {
                    id: r.get(0)?,
                    dispute_id: r.get(1)?,
                    author_user_id: author_id,
                    author_name: r.get(3)?,
                    party_side: r.get(4)?,
                    entry_type: r.get(5)?,
                    content: r.get(6)?,
                    outcome_rating: r.get(7)?,
                    happened_on: r.get(8)?,
                    can_delete: author_id == auth.user_id,
                    created_at: r.get(9)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        AdjudicateContext {
            title,
            category,
            summary,
            boundary_rules,
            side_a_label,
            side_b_label,
            arguments,
            reflections,
            ai_base_url: get_setting(&db, "ai_base_url", ""),
            ai_api_key: get_setting(&db, "ai_api_key", ""),
            ai_model: get_setting(&db, "ai_model", "gpt-4o-mini"),
        }
    };

    let has_llm_cfg = !ctx.ai_base_url.trim().is_empty() && !ctx.ai_api_key.trim().is_empty();
    let (engine_used, model_name, mut result) = if requested_engine == "llm" {
        if !has_llm_cfg {
            return Err(AppError::BadRequest(
                "尚未在系统设置中配置 AI 接口地址与 API Key".to_string(),
            ));
        }
        let llm_out = call_llm_adjudicator(&ctx).await?;
        ("llm".to_string(), ctx.ai_model.clone(), llm_out)
    } else if requested_engine == "auto" && has_llm_cfg {
        match call_llm_adjudicator(&ctx).await {
            Ok(llm_out) => ("llm".to_string(), ctx.ai_model.clone(), llm_out),
            Err(err) => {
                state.push_log(format!("LLM adjudication fallback to rules: {err}"));
                (
                    "rules".to_string(),
                    "homeos-boundary-engine-v1".to_string(),
                    run_boundary_rule_engine(&ctx),
                )
            }
        }
    } else {
        (
            "rules".to_string(),
            "homeos-boundary-engine-v1".to_string(),
            run_boundary_rule_engine(&ctx),
        )
    };

    enforce_anti_fence_sitting(&mut result, &ctx);

    let review_date = result
        .review_date
        .clone()
        .filter(|s| s.len() >= 10)
        .unwrap_or_else(|| (Utc::now() + Duration::days(14)).format("%Y-%m-%d").to_string());

    let s1_json = serde_json::to_string(&result.step1_facts_emotions)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let s2_json = serde_json::to_string(&result.step2_boundary_checks)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let s3_json = serde_json::to_string(&result.step3_point_rulings)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let act_json = serde_json::to_string(&result.action_items)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let now = Utc::now().to_rfc3339();
    let ruling_id = {
        let mut db = state
            .db
            .lock()
            .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
        let tx = db.transaction()?;
        let next_round: i64 = tx.query_row(
            "SELECT COALESCE(MAX(round_no), 0) + 1 FROM dispute_rulings WHERE dispute_id = ?1",
            params![dispute_id],
            |r| r.get(0),
        )?;
        tx.execute(
            "INSERT INTO dispute_rulings
             (dispute_id, round_no, engine, model_name, step1_facts_emotions_json, step2_boundary_checks_json,
              step3_point_rulings_json, primary_supported_side, ratio_side_a, ratio_side_b,
              decisive_verdict, anti_fence_sitting_note, action_items_json, review_date, created_by_user_id, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                dispute_id,
                next_round,
                engine_used,
                model_name,
                s1_json,
                s2_json,
                s3_json,
                result.primary_supported_side,
                result.ratio_side_a,
                result.ratio_side_b,
                result.decisive_verdict,
                result.anti_fence_sitting_note,
                act_json,
                review_date,
                auth.user_id,
                now
            ],
        )?;
        let rid = tx.last_insert_rowid();
        tx.execute(
            "UPDATE disputes SET status = 'ruled', updated_at = ?1 WHERE id = ?2 AND status = 'open'",
            params![now, dispute_id],
        )?;
        let ruling_snap = serde_json::json!({
            "round_no": next_round,
            "engine": engine_used,
            "primary_supported_side": result.primary_supported_side,
            "ratio_side_a": result.ratio_side_a,
            "ratio_side_b": result.ratio_side_b,
            "decisive_verdict": result.decisive_verdict
        });
        record_history(
            &tx,
            &auth,
            "dispute_ruling",
            rid,
            "dispute",
            dispute_id,
            "adjudicate",
            &format!("第 {next_round} 轮 AI 边界裁决 ({engine_used}, {}:{} )", result.ratio_side_a, result.ratio_side_b),
            None,
            Some(&ruling_snap),
        )?;
        tx.commit()?;
        rid
    };

    state.push_log(format!(
        "dispute id={dispute_id} adjudicated (engine={engine_used}, ratio={}/{})",
        result.ratio_side_a, result.ratio_side_b
    ));

    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let ruling = db.query_row(
        "SELECT id, dispute_id, round_no, engine, model_name,
                step1_facts_emotions_json, step2_boundary_checks_json, step3_point_rulings_json,
                primary_supported_side, ratio_side_a, ratio_side_b,
                decisive_verdict, anti_fence_sitting_note, action_items_json, review_date, created_at
         FROM dispute_rulings WHERE id = ?1",
        params![ruling_id],
        parse_ruling_row,
    )?;

    Ok(Json(serde_json::json!({ "ok": true, "ruling": ruling })))
}

fn enforce_anti_fence_sitting(out: &mut LlmRulingOutput, ctx: &AdjudicateContext) {
    // Ensure ratios are clamped to [5, 95], sum == 100, and never 50/50 (|a - b| >= 10).
    let mut a = out.ratio_side_a.clamp(5, 95);
    let mut b = out.ratio_side_b.clamp(5, 95);
    if a + b != 100 {
        b = 100 - a;
    }
    if (a - b).abs() < 10 {
        if out.primary_supported_side == "side_b" || (out.primary_supported_side != "side_a" && b > a) {
            a = 44;
            b = 56;
        } else {
            a = 56;
            b = 44;
        }
    }
    out.ratio_side_a = a;
    out.ratio_side_b = b;
    if out.primary_supported_side != "side_a" && out.primary_supported_side != "side_b" {
        out.primary_supported_side = if a >= b {
            "side_a".to_string()
        } else {
            "side_b".to_string()
        };
    }

    // Ensure every submitted argument has an explicit point ruling
    for arg in &ctx.arguments {
        if !out
            .step3_point_rulings
            .iter()
            .any(|p| p.argument_id == arg.id)
        {
            let verdict = if matches!(arg.arg_type.as_str(), "fact" | "evidence" | "bottom_line") {
                "accepted"
            } else if arg.arg_type == "emotion_need" {
                "rejected"
            } else {
                "partial"
            };
            out.step3_point_rulings.push(PointRulingItem {
                argument_id: arg.id,
                party_side: arg.party_side.clone(),
                title: arg.title.clone(),
                verdict: verdict.to_string(),
                reason: "基于论据类型与边界匹配度补充逐条裁定".to_string(),
            });
        }
    }
}

fn run_boundary_rule_engine(ctx: &AdjudicateContext) -> LlmRulingOutput {
    let mut side_a_facts = Vec::new();
    let mut side_b_facts = Vec::new();
    let mut emotional_or_unverified = Vec::new();
    let mut point_rulings = Vec::new();

    let mut score_a: f64 = 0.0;
    let mut score_b: f64 = 0.0;
    let mut a_objective_cnt = 0;
    let mut b_objective_cnt = 0;
    let mut a_emotion_cnt = 0;
    let mut b_emotion_cnt = 0;

    let rules_lower = ctx.boundary_rules.to_lowercase();

    for arg in &ctx.arguments {
        let is_a = arg.party_side == "side_a";
        let side_label = if is_a {
            &ctx.side_a_label
        } else {
            &ctx.side_b_label
        };
        let content_chars = arg.content.chars().count();
        let weight = arg.weight_claim.clamp(1, 5) as f64;

        let type_mult = match arg.arg_type.as_str() {
            "bottom_line" => 2.2,
            "evidence" => 2.0,
            "fact" => 1.8,
            "cost_impact" => 1.7,
            "principle" => 1.3,
            "emotion_need" => 0.5,
            _ => 1.0,
        };

        let mentions_boundary = !rules_lower.is_empty()
            && rules_lower
                .split(|c: char| !c.is_alphanumeric() && !('\u{4e00}'..='\u{9fff}').contains(&c))
                .filter(|tok| tok.chars().count() >= 2)
                .any(|tok| arg.title.to_lowercase().contains(tok) || arg.content.to_lowercase().contains(tok));

        let (verdict, reason, pts) = if arg.arg_type == "emotion_need" {
            if is_a {
                a_emotion_cnt += 1;
            } else {
                b_emotion_cnt += 1;
            }
            emotional_or_unverified.push(format!("[{side_label}] {}：{}", arg.title, arg.content));
            (
                "rejected",
                "此条属于个人情绪或主观期望表达，未构成事实证据或契约边界依据；情绪值得安抚，但不构成对方让步的裁判理由。",
                0.5 * weight,
            )
        } else if content_chars < 10 {
            emotional_or_unverified.push(format!("[{side_label}] {}（陈述过短待举证）", arg.title));
            (
                "rejected",
                "论据陈述过于笼统（不足 10 字），缺少具体时间、金额或事实细节，不予采信。",
                0.4 * weight,
            )
        } else if matches!(
            arg.arg_type.as_str(),
            "bottom_line" | "evidence" | "fact" | "cost_impact"
        ) || mentions_boundary
        {
            if is_a {
                a_objective_cnt += 1;
                side_a_facts.push(format!("{}：{}", arg.title, arg.content));
            } else {
                b_objective_cnt += 1;
                side_b_facts.push(format!("{}：{}", arg.title, arg.content));
            }
            let bonus = if mentions_boundary { 1.35 } else { 1.0 };
            (
                "accepted",
                if mentions_boundary {
                    "命中双方预设边界规则且具备具体事实/成本支撑，予以采信。"
                } else {
                    "提供了具体的客观事实、成本影响或底线依据，逻辑成立，予以采信。"
                },
                weight * type_mult * bonus,
            )
        } else {
            if is_a {
                side_a_facts.push(format!("{}（原则主张）", arg.title));
            } else {
                side_b_facts.push(format!("{}（原则主张）", arg.title));
            }
            (
                "partial",
                "原则立场具有一定合理性，但缺少硬性事实或前置约定佐证，按中等权重参考。",
                weight * 1.1,
            )
        };

        if is_a {
            score_a += pts;
        } else {
            score_b += pts;
        }

        point_rulings.push(PointRulingItem {
            argument_id: arg.id,
            party_side: arg.party_side.clone(),
            title: arg.title.clone(),
            verdict: verdict.to_string(),
            reason: reason.to_string(),
        });
    }

    // Step 2: Explicit boundary checks
    let mut boundary_checks = Vec::new();
    boundary_checks.push(BoundaryCheckItem {
        dimension: "1. 客观事实与情绪剥离边界".to_string(),
        status: if a_emotion_cnt > a_objective_cnt || b_emotion_cnt > b_objective_cnt {
            "tense".to_string()
        } else {
            "compliant".to_string()
        },
        side_affected: if a_emotion_cnt > b_emotion_cnt {
            ctx.side_a_label.clone()
        } else if b_emotion_cnt > a_emotion_cnt {
            ctx.side_b_label.clone()
        } else {
            "双方".to_string()
        },
        detail: format!(
            "{} 提交客观事实/底线 {} 条（情绪诉求 {} 条）；{} 提交客观事实/底线 {} 条（情绪诉求 {} 条）。",
            ctx.side_a_label, a_objective_cnt, a_emotion_cnt,
            ctx.side_b_label, b_objective_cnt, b_emotion_cnt
        ),
    });

    boundary_checks.push(BoundaryCheckItem {
        dimension: "2. 家庭预先约定与底线契约".to_string(),
        status: if ctx.boundary_rules.trim().is_empty() {
            "tense".to_string()
        } else {
            "compliant".to_string()
        },
        side_affected: "双方共同规则".to_string(),
        detail: if ctx.boundary_rules.trim().is_empty() {
            "本次争议未预设书面边界规则，已按事实举证度与成本承受力裁定，建议裁决后补全长期规则。".to_string()
        } else {
            format!("对照已设定边界「{}」进行核验。", ctx.boundary_rules.trim())
        },
    });

    boundary_checks.push(BoundaryCheckItem {
        dimension: "3. 权责对等与可落地执行边界".to_string(),
        status: if (score_a - score_b).abs() > 3.0 {
            "breached".to_string()
        } else {
            "tense".to_string()
        },
        side_affected: if score_a >= score_b {
            ctx.side_b_label.clone()
        } else {
            ctx.side_a_label.clone()
        },
        detail: "单方不能仅凭意愿将额外成本或义务无限转嫁给另一方，须以可验证的事实与家庭整体承受力为限。".to_string(),
    });

    // Step 4: Non-50/50 decisive calculation
    let total_score = score_a + score_b;
    let mut ratio_a = if total_score > 0.01 {
        ((score_a / total_score) * 100.0).round() as i64
    } else {
        56
    };
    ratio_a = ratio_a.clamp(10, 90);
    let mut ratio_b = 100 - ratio_a;
    if (ratio_a - ratio_b).abs() < 12 {
        if score_a > score_b || (score_a == score_b && a_objective_cnt >= b_objective_cnt) {
            ratio_a = 56;
            ratio_b = 44;
        } else {
            ratio_a = 44;
            ratio_b = 56;
        }
    }

    let primary_supported_side = if ratio_a > ratio_b {
        "side_a".to_string()
    } else {
        "side_b".to_string()
    };
    let winner_label = if primary_supported_side == "side_a" {
        &ctx.side_a_label
    } else {
        &ctx.side_b_label
    };
    let loser_label = if primary_supported_side == "side_a" {
        &ctx.side_b_label
    } else {
        &ctx.side_a_label
    };

    let decisive_verdict = format!(
        "经五步边界核验，本次裁决明确支持【{winner_label}】核心主张（支持度对比 {ratio_a}% : {ratio_b}%）。{winner_label}在事实举证、底线规则或成本约束上更充分；{loser_label}须优先在争议点上作出实质性调整，而不能要求双方“各退一半”。"
    );
    let anti_fence_sitting_note = format!(
        "本裁决拒绝 50/50 和稀泥：客观事实/底线得分（{}={score_a:.1} vs {}={score_b:.1}）已拉开有效差距，情绪类诉求未计入核心裁判权重，直接按证据与边界分出主次责任。",
        ctx.side_a_label, ctx.side_b_label
    );

    let action_items = ActionItemsPlan {
        side_a_actions: if primary_supported_side == "side_a" {
            vec![
                format!("保持已成立的边界立场，但对{}的合理情绪诉求给予一次明确沟通安抚。", ctx.side_b_label),
                "在 14 天内按既定方案记录执行结果并在系统补充进展。".to_string(),
            ]
        } else {
            vec![
                format!("按本轮裁决调整当前诉求，停止将情绪压力转化为对{}的额外要求。", ctx.side_b_label),
                "如补充新证据或新客观数据，可在补充道理后发起二轮复裁。".to_string(),
            ]
        },
        side_b_actions: if primary_supported_side == "side_b" {
            vec![
                format!("按主支持方案推进落实，同时给予{}透明的进度反馈。", ctx.side_a_label),
                "在 14 天复盘日填写「进展与反思」核验结果。".to_string(),
            ]
        } else {
            vec![
                format!("正视本轮被驳回或证据不足的论点，在核心边界问题上向{}的合理方案靠拢。", ctx.side_a_label),
                "于 7 日内提交可执行改进时间表并记录到事后进展区。".to_string(),
            ]
        },
        shared_rule_update: format!(
            "建议将「{}」的核心判定口径写入本争议的长期家庭边界规则，避免同类事项再次消耗感情。",
            ctx.title
        ),
    };

    let review_date = (Utc::now() + Duration::days(14))
        .format("%Y-%m-%d")
        .to_string();

    LlmRulingOutput {
        step1_facts_emotions: FactsEmotionsAnalysis {
            side_a_facts,
            side_b_facts,
            emotional_or_unverified,
            core_conflict: format!("围绕「{}」（{}）的事实边界、投入成本与家庭规则归属分歧。", ctx.title, ctx.category),
        },
        step2_boundary_checks: boundary_checks,
        step3_point_rulings: point_rulings,
        primary_supported_side,
        ratio_side_a: ratio_a,
        ratio_side_b: ratio_b,
        decisive_verdict,
        anti_fence_sitting_note,
        action_items,
        review_date: Some(review_date),
    }
}

async fn call_llm_adjudicator(ctx: &AdjudicateContext) -> Result<LlmRulingOutput, AppError> {
    let base = ctx.ai_base_url.trim().trim_end_matches('/');
    let endpoint = if base.ends_with("/chat/completions") {
        base.to_string()
    } else {
        format!("{base}/chat/completions")
    };

    let args_json = serde_json::to_string_pretty(&ctx.arguments)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let refs_json = serde_json::to_string_pretty(&ctx.reflections)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let system_prompt = r#"你是 HomeOS 家庭理性边界裁判 AI。你的核心职责是「分步骤严格判断是非边界，严禁和稀泥、严禁各打五十大板」。
强制约束：
1. 必须严格输出合法 JSON，不要包含 markdown 代码块或额外文本。
2. 禁止输出 50/50 或接近平均的模糊结论：ratio_side_a + ratio_side_b 必须等于 100，且 |ratio_side_a - ratio_side_b| >= 10。
3. 必须对双方提交的每一条 argument_id 逐一给出 verdict（只能是 "accepted"、"partial" 或 "rejected"）及清晰理由。
4. 区分客观事实/事前约定/经济承受力与纯粹情绪宣泄：情感值得被看见，但不能用于绑架原则边界。
JSON Schema:
{
  "step1_facts_emotions": {
    "side_a_facts": ["..."],
    "side_b_facts": ["..."],
    "emotional_or_unverified": ["..."],
    "core_conflict": "..."
  },
  "step2_boundary_checks": [
    {"dimension": "...", "status": "compliant|tense|breached", "side_affected": "...", "detail": "..."}
  ],
  "step3_point_rulings": [
    {"argument_id": 1, "party_side": "side_a|side_b", "title": "...", "verdict": "accepted|partial|rejected", "reason": "..."}
  ],
  "primary_supported_side": "side_a|side_b",
  "ratio_side_a": 68,
  "ratio_side_b": 32,
  "decisive_verdict": "...",
  "anti_fence_sitting_note": "...",
  "action_items": {
    "side_a_actions": ["..."],
    "side_b_actions": ["..."],
    "shared_rule_update": "..."
  },
  "review_date": "YYYY-MM-DD"
}"#;

    let user_prompt = format!(
        "争议标题：{}\n类别：{}\n背景摘要：{}\n双方预设边界规则：{}\n甲方标签：{}\n乙方标签：{}\n\n双方道理列表（JSON）：\n{}\n\n已有进展与反思（JSON）：\n{}",
        ctx.title,
        ctx.category,
        ctx.summary,
        ctx.boundary_rules,
        ctx.side_a_label,
        ctx.side_b_label,
        args_json,
        refs_json
    );

    let client = reqwest::Client::builder()
        .timeout(StdDuration::from_secs(35))
        .build()
        .map_err(|e| AppError::Internal(format!("http client init failed: {e}")))?;

    let req_body = serde_json::json!({
        "model": ctx.ai_model,
        "temperature": 0.2,
        "messages": [
            { "role": "system", "content": system_prompt },
            { "role": "user", "content": user_prompt }
        ]
    });

    let resp = client
        .post(&endpoint)
        .bearer_auth(ctx.ai_api_key.trim())
        .json(&req_body)
        .send()
        .await
        .map_err(|e| AppError::BadRequest(format!("调用 AI 接口失败: {e}")))?;

    let status = resp.status();
    let resp_val: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| AppError::BadRequest(format!("解析 AI 响应失败: {e}")))?;

    if !status.is_success() {
        return Err(AppError::BadRequest(format!(
            "AI 服务返回错误 ({status}): {}",
            resp_val
        )));
    }

    let raw_content = resp_val["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| AppError::BadRequest("AI 响应中缺少 choices[0].message.content".to_string()))?;

    let cleaned = extract_json_object(raw_content);
    serde_json::from_str::<LlmRulingOutput>(cleaned)
        .map_err(|e| AppError::BadRequest(format!("AI 返回 JSON 结构不符合要求: {e}")))
}

fn extract_json_object(text: &str) -> &str {
    let trimmed = text.trim();
    if let Some(start) = trimmed.find('{') {
        if let Some(end) = trimmed.rfind('}') {
            if end >= start {
                return &trimmed[start..=end];
            }
        }
    }
    trimmed
}
