use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::{auth::AuthSession, error::AppError, state::AppState};

#[derive(Debug, Serialize)]
pub struct ProjectSummaryDto {
    pub id: i64,
    pub title: String,
    pub category: String,
    pub status: String,
    pub progress_pct: i64,
    pub owner_user_id: Option<i64>,
    pub owner_name: String,
    pub reviewer_user_id: Option<i64>,
    pub reviewer_name: String,
    pub target_date: String,
    pub description: String,
    pub updates_count: i64,
    pub latest_update_title: Option<String>,
    pub latest_update_at: Option<String>,
    pub reviews_count: i64,
    pub latest_review_satisfaction: Option<String>,
    pub latest_review_stance: Option<String>,
    pub latest_review_reservation_target: Option<String>,
    pub latest_review_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct ProjectReviewDto {
    pub id: i64,
    pub project_id: i64,
    pub reviewer_user_id: i64,
    pub reviewer_name: String,
    pub reviewer_side: String,
    pub progress_pct_at_review: i64,
    pub satisfaction: String,
    pub stance: String,
    pub reservation_target: String,
    pub evidence_basis: String,
    pub comment: String,
    pub revision_no: i64,
    pub can_edit: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct ProjectUpdateDto {
    pub id: i64,
    pub project_id: i64,
    pub author_user_id: i64,
    pub author_name: String,
    pub party_side: String,
    pub update_type: String,
    pub progress_pct_snapshot: i64,
    pub title: String,
    pub content: String,
    pub revision_no: i64,
    pub can_edit: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct ImmutableHistoryDto {
    pub id: i64,
    pub family_id: i64,
    pub entity_type: String,
    pub entity_id: i64,
    pub parent_entity_type: String,
    pub parent_entity_id: i64,
    pub action: String,
    pub actor_user_id: i64,
    pub actor_name: String,
    pub actor_side: String,
    pub summary: String,
    pub before_json: String,
    pub after_json: String,
    pub prev_hash: String,
    pub entry_hash: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct ProjectPayload {
    pub title: String,
    #[serde(default = "default_proj_cat")]
    pub category: String,
    #[serde(default = "default_proj_status")]
    pub status: String,
    #[serde(default)]
    pub progress_pct: i64,
    #[serde(default)]
    pub owner_user_id: Option<i64>,
    #[serde(default = "default_owner")]
    pub owner_name: String,
    #[serde(default)]
    pub reviewer_user_id: Option<i64>,
    #[serde(default)]
    pub reviewer_name: String,
    #[serde(default)]
    pub target_date: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct ProjectUpdatePayload {
    #[serde(default = "default_update_type")]
    pub update_type: String,
    pub progress_pct_snapshot: Option<i64>,
    pub title: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct ProjectReviewPayload {
    pub satisfaction: String,
    pub stance: String,
    #[serde(default)]
    pub reservation_target: String,
    pub evidence_basis: String,
    #[serde(default)]
    pub comment: String,
    pub progress_pct_at_review: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct HistoryQuery {
    pub entity_type: Option<String>,
    pub entity_id: Option<i64>,
    pub q: Option<String>,
    pub limit: Option<i64>,
}

fn default_proj_cat() -> String {
    "家庭事务".to_string()
}
fn default_proj_status() -> String {
    "in_progress".to_string()
}
fn default_owner() -> String {
    "家庭共有".to_string()
}
fn default_update_type() -> String {
    "progress".to_string()
}

pub fn compute_history_hash(
    prev_hash: &str,
    family_id: i64,
    entity_type: &str,
    entity_id: i64,
    action: &str,
    actor_user_id: i64,
    summary: &str,
    before_json: &str,
    after_json: &str,
    created_at: &str,
) -> String {
    let raw = format!(
        "{prev_hash}|{family_id}|{entity_type}|{entity_id}|{action}|{actor_user_id}|{summary}|{before_json}|{after_json}|{created_at}"
    );
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    hex::encode(hasher.finalize())
}

#[allow(clippy::too_many_arguments)]
pub fn append_history_raw(
    conn: &Connection,
    family_id: i64,
    entity_type: &str,
    entity_id: i64,
    parent_entity_type: &str,
    parent_entity_id: i64,
    action: &str,
    actor_user_id: i64,
    actor_name: &str,
    actor_side: &str,
    summary: &str,
    before_val: Option<&Value>,
    after_val: Option<&Value>,
) -> Result<i64, AppError> {
    let prev_hash: String = conn
        .query_row(
            "SELECT entry_hash FROM immutable_history WHERE family_id = ?1 ORDER BY id DESC LIMIT 1",
            params![family_id],
            |r| r.get(0),
        )
        .optional()?
        .unwrap_or_else(|| "GENESIS".to_string());

    let before_json = before_val.map(|v| v.to_string()).unwrap_or_default();
    let after_json = after_val.map(|v| v.to_string()).unwrap_or_default();
    let created_at = Utc::now().to_rfc3339();
    let entry_hash = compute_history_hash(
        &prev_hash,
        family_id,
        entity_type,
        entity_id,
        action,
        actor_user_id,
        summary,
        &before_json,
        &after_json,
        &created_at,
    );

    conn.execute(
        "INSERT INTO immutable_history
         (family_id, entity_type, entity_id, parent_entity_type, parent_entity_id, action,
          actor_user_id, actor_name, actor_side, summary, before_json, after_json, prev_hash, entry_hash, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        params![
            family_id,
            entity_type,
            entity_id,
            parent_entity_type,
            parent_entity_id,
            action,
            actor_user_id,
            actor_name,
            actor_side,
            summary,
            before_json,
            after_json,
            prev_hash,
            entry_hash,
            created_at
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

#[allow(clippy::too_many_arguments)]
pub fn record_history(
    conn: &Connection,
    auth: &AuthSession,
    entity_type: &str,
    entity_id: i64,
    parent_entity_type: &str,
    parent_entity_id: i64,
    action: &str,
    summary: &str,
    before_val: Option<&Value>,
    after_val: Option<&Value>,
) -> Result<i64, AppError> {
    append_history_raw(
        conn,
        auth.family_id,
        entity_type,
        entity_id,
        parent_entity_type,
        parent_entity_id,
        action,
        auth.user_id,
        &auth.display_name,
        &auth.party_side,
        summary,
        before_val,
        after_val,
    )
}

fn validate_project_status(s: &str) -> Result<&str, AppError> {
    match s.trim() {
        "planning" | "in_progress" | "paused" | "completed" | "archived" => Ok(s.trim()),
        _ => Err(AppError::BadRequest("无效的项目状态".to_string())),
    }
}

fn resolve_family_member_label(
    conn: &Connection,
    family_id: i64,
    user_id_opt: Option<i64>,
    explicit_name: &str,
    fallback: &str,
) -> Result<(Option<i64>, String), AppError> {
    if let Some(uid) = user_id_opt {
        let name: Option<String> = conn
            .query_row(
                "SELECT display_name FROM users WHERE id = ?1 AND family_id = ?2",
                params![uid, family_id],
                |r| r.get(0),
            )
            .optional()?;
        let Some(display_name) = name else {
            return Err(AppError::BadRequest("所选负责人或复核人不属于当前家庭".to_string()));
        };
        let label = if explicit_name.trim().is_empty() {
            display_name
        } else {
            explicit_name.trim().to_string()
        };
        return Ok((Some(uid), label));
    }
    let trimmed = explicit_name.trim();
    if trimmed.is_empty() {
        Ok((None, fallback.to_string()))
    } else {
        Ok((None, trimmed.to_string()))
    }
}

fn validate_review_fields(
    payload: &ProjectReviewPayload,
) -> Result<(&'static str, &'static str, &'static str, String), AppError> {
    let satisfaction = match payload.satisfaction.trim() {
        "satisfied" => "satisfied",
        "partially_satisfied" => "partially_satisfied",
        "unsatisfied" => "unsatisfied",
        _ => return Err(AppError::BadRequest("满意度仅支持 满意 / 部分满意 / 不满意".to_string())),
    };
    let stance = match payload.stance.trim() {
        "approve" => "approve",
        "oppose" => "oppose",
        "reserve" => "reserve",
        _ => return Err(AppError::BadRequest("复核立场仅支持 认可 / 反对 / 持保留意见".to_string())),
    };
    let basis = payload.evidence_basis.trim();
    if basis.is_empty() {
        return Err(AppError::BadRequest("请填写复核依据（如数据、约定条文或客观事实）".to_string()));
    }
    let reservation_target = if stance == "reserve" {
        match payload.reservation_target.trim() {
            "result_progress" => "result_progress",
            "plan_approach" => "plan_approach",
            "both" => "both",
            _ => {
                return Err(AppError::BadRequest(
                    "持保留意见时，必须明确针对「效果/进度」「计划/思路」或「两者皆有」".to_string(),
                ))
            }
        }
    } else {
        ""
    };
    Ok((satisfaction, stance, reservation_target, basis.to_string()))
}

fn ensure_project_in_family(
    conn: &Connection,
    project_id: i64,
    family_id: i64,
) -> Result<Value, AppError> {
    let row: Option<(
        i64,
        String,
        String,
        String,
        i64,
        Option<i64>,
        String,
        Option<i64>,
        String,
        String,
        String,
        String,
        String,
    )> = conn
        .query_row(
            "SELECT family_id, title, category, status, progress_pct,
                    owner_user_id, owner_name, reviewer_user_id, reviewer_name,
                    target_date, description, created_at, updated_at
             FROM family_projects WHERE id = ?1",
            params![project_id],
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
                    r.get(8)?,
                    r.get(9)?,
                    r.get(10)?,
                    r.get(11)?,
                    r.get(12)?,
                ))
            },
        )
        .optional()?;
    let Some((
        fid,
        title,
        category,
        status,
        progress_pct,
        owner_user_id,
        owner_name,
        reviewer_user_id,
        reviewer_name,
        target_date,
        description,
        created_at,
        updated_at,
    )) = row
    else {
        return Err(AppError::NotFound("家庭项目不存在".to_string()));
    };
    if fid != family_id {
        return Err(AppError::Forbidden("无权访问其他家庭的项目".to_string()));
    }
    Ok(serde_json::json!({
        "id": project_id,
        "title": title,
        "category": category,
        "status": status,
        "progress_pct": progress_pct,
        "owner_user_id": owner_user_id,
        "owner_name": owner_name,
        "reviewer_user_id": reviewer_user_id,
        "reviewer_name": reviewer_name,
        "target_date": target_date,
        "description": description,
        "created_at": created_at,
        "updated_at": updated_at
    }))
}

pub async fn list_projects(
    State(state): State<AppState>,
    auth: AuthSession,
) -> Result<Json<Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let mut stmt = db.prepare(
        "SELECT p.id, p.title, p.category, p.status, p.progress_pct,
                p.owner_user_id, p.owner_name, p.reviewer_user_id, p.reviewer_name,
                p.target_date, p.description, p.created_at, p.updated_at,
                (SELECT COUNT(*) FROM project_updates u WHERE u.project_id = p.id),
                (SELECT u.title FROM project_updates u WHERE u.project_id = p.id ORDER BY u.id DESC LIMIT 1),
                (SELECT u.updated_at FROM project_updates u WHERE u.project_id = p.id ORDER BY u.id DESC LIMIT 1),
                (SELECT COUNT(*) FROM project_reviews r WHERE r.project_id = p.id),
                (SELECT r.satisfaction FROM project_reviews r WHERE r.project_id = p.id ORDER BY r.id DESC LIMIT 1),
                (SELECT r.stance FROM project_reviews r WHERE r.project_id = p.id ORDER BY r.id DESC LIMIT 1),
                (SELECT r.reservation_target FROM project_reviews r WHERE r.project_id = p.id ORDER BY r.id DESC LIMIT 1),
                (SELECT r.updated_at FROM project_reviews r WHERE r.project_id = p.id ORDER BY r.id DESC LIMIT 1)
         FROM family_projects p
         WHERE p.family_id = ?1
         ORDER BY CASE p.status WHEN 'in_progress' THEN 0 WHEN 'planning' THEN 1 WHEN 'paused' THEN 2 WHEN 'completed' THEN 3 ELSE 4 END, p.id DESC",
    )?;
    let rows = stmt
        .query_map(params![auth.family_id], |r| {
            Ok(ProjectSummaryDto {
                id: r.get(0)?,
                title: r.get(1)?,
                category: r.get(2)?,
                status: r.get(3)?,
                progress_pct: r.get(4)?,
                owner_user_id: r.get(5)?,
                owner_name: r.get(6)?,
                reviewer_user_id: r.get(7)?,
                reviewer_name: r.get(8)?,
                target_date: r.get(9)?,
                description: r.get(10)?,
                created_at: r.get(11)?,
                updated_at: r.get(12)?,
                updates_count: r.get(13)?,
                latest_update_title: r.get(14)?,
                latest_update_at: r.get(15)?,
                reviews_count: r.get(16)?,
                latest_review_satisfaction: r.get(17)?,
                latest_review_stance: r.get(18)?,
                latest_review_reservation_target: r.get(19)?,
                latest_review_at: r.get(20)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(serde_json::json!({ "ok": true, "items": rows })))
}

pub async fn create_project(
    State(state): State<AppState>,
    auth: AuthSession,
    Json(payload): Json<ProjectPayload>,
) -> Result<Json<Value>, AppError> {
    let title = payload.title.trim();
    if title.is_empty() {
        return Err(AppError::BadRequest("项目名称不能为空".to_string()));
    }
    let status = validate_project_status(&payload.status)?;
    let pct = payload.progress_pct.clamp(0, 100);
    let now = Utc::now().to_rfc3339();

    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;
    let (owner_uid, owner_name) = resolve_family_member_label(
        &tx,
        auth.family_id,
        payload.owner_user_id,
        &payload.owner_name,
        "家庭共有",
    )?;
    let (reviewer_uid, reviewer_name) = resolve_family_member_label(
        &tx,
        auth.family_id,
        payload.reviewer_user_id,
        &payload.reviewer_name,
        "",
    )?;

    tx.execute(
        "INSERT INTO family_projects
         (family_id, title, category, status, progress_pct, owner_user_id, owner_name, reviewer_user_id, reviewer_name,
          target_date, description, created_by_user_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13)",
        params![
            auth.family_id,
            title,
            payload.category.trim(),
            status,
            pct,
            owner_uid,
            owner_name,
            reviewer_uid,
            reviewer_name,
            payload.target_date.trim(),
            payload.description.trim(),
            auth.user_id,
            now
        ],
    )?;
    let id = tx.last_insert_rowid();
    let after = serde_json::json!({
        "id": id,
        "title": title,
        "category": payload.category.trim(),
        "status": status,
        "progress_pct": pct,
        "owner_user_id": owner_uid,
        "owner_name": owner_name,
        "reviewer_user_id": reviewer_uid,
        "reviewer_name": reviewer_name,
        "target_date": payload.target_date.trim(),
        "description": payload.description.trim()
    });
    record_history(
        &tx,
        &auth,
        "project",
        id,
        "project",
        id,
        "create",
        &format!("创建家庭项目「{title}」(进度 {pct}%, 负责人 {owner_name}, 复核人 {})", if reviewer_name.is_empty() { "未指定" } else { &reviewer_name }),
        None,
        Some(&after),
    )?;
    tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true, "id": id })))
}

pub async fn get_project_detail(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
) -> Result<Json<Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let project = ensure_project_in_family(&db, id, auth.family_id)?;
    let reviewer_uid = project["reviewer_user_id"].as_i64();
    let can_review = reviewer_uid.map(|r| r == auth.user_id).unwrap_or(true);

    let mut u_stmt = db.prepare(
        "SELECT id, project_id, author_user_id, author_name, party_side, update_type,
                progress_pct_snapshot, title, content, revision_no, created_at, updated_at
         FROM project_updates WHERE project_id = ?1 ORDER BY id DESC",
    )?;
    let updates = u_stmt
        .query_map(params![id], |r| {
            let author_id: i64 = r.get(2)?;
            Ok(ProjectUpdateDto {
                id: r.get(0)?,
                project_id: r.get(1)?,
                author_user_id: author_id,
                author_name: r.get(3)?,
                party_side: r.get(4)?,
                update_type: r.get(5)?,
                progress_pct_snapshot: r.get(6)?,
                title: r.get(7)?,
                content: r.get(8)?,
                revision_no: r.get(9)?,
                can_edit: author_id == auth.user_id,
                created_at: r.get(10)?,
                updated_at: r.get(11)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut r_stmt = db.prepare(
        "SELECT id, project_id, reviewer_user_id, reviewer_name, reviewer_side,
                progress_pct_at_review, satisfaction, stance, reservation_target,
                evidence_basis, comment, revision_no, created_at, updated_at
         FROM project_reviews WHERE project_id = ?1 ORDER BY id DESC",
    )?;
    let reviews = r_stmt
        .query_map(params![id], |r| {
            let uid: i64 = r.get(2)?;
            Ok(ProjectReviewDto {
                id: r.get(0)?,
                project_id: r.get(1)?,
                reviewer_user_id: uid,
                reviewer_name: r.get(3)?,
                reviewer_side: r.get(4)?,
                progress_pct_at_review: r.get(5)?,
                satisfaction: r.get(6)?,
                stance: r.get(7)?,
                reservation_target: r.get(8)?,
                evidence_basis: r.get(9)?,
                comment: r.get(10)?,
                revision_no: r.get(11)?,
                can_edit: uid == auth.user_id,
                created_at: r.get(12)?,
                updated_at: r.get(13)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut h_stmt = db.prepare(
        "SELECT id, family_id, entity_type, entity_id, parent_entity_type, parent_entity_id,
                action, actor_user_id, actor_name, actor_side, summary, before_json, after_json,
                prev_hash, entry_hash, created_at
         FROM immutable_history
         WHERE family_id = ?1
           AND ((entity_type = 'project' AND entity_id = ?2)
                OR (parent_entity_type = 'project' AND parent_entity_id = ?2))
         ORDER BY id DESC",
    )?;
    let history = h_stmt
        .query_map(params![auth.family_id, id], map_history_row)?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "project": project,
        "can_review": can_review,
        "updates": updates,
        "reviews": reviews,
        "history": history
    })))
}

pub async fn update_project(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
    Json(payload): Json<ProjectPayload>,
) -> Result<Json<Value>, AppError> {
    let title = payload.title.trim();
    if title.is_empty() {
        return Err(AppError::BadRequest("项目名称不能为空".to_string()));
    }
    let status = validate_project_status(&payload.status)?;
    let pct = payload.progress_pct.clamp(0, 100);
    let now = Utc::now().to_rfc3339();

    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;
    let before = ensure_project_in_family(&tx, id, auth.family_id)?;
    let (owner_uid, owner_name) = resolve_family_member_label(
        &tx,
        auth.family_id,
        payload.owner_user_id,
        &payload.owner_name,
        "家庭共有",
    )?;
    let (reviewer_uid, reviewer_name) = resolve_family_member_label(
        &tx,
        auth.family_id,
        payload.reviewer_user_id,
        &payload.reviewer_name,
        "",
    )?;

    tx.execute(
        "UPDATE family_projects
         SET title = ?1, category = ?2, status = ?3, progress_pct = ?4,
             owner_user_id = ?5, owner_name = ?6, reviewer_user_id = ?7, reviewer_name = ?8,
             target_date = ?9, description = ?10, updated_at = ?11
         WHERE id = ?12",
        params![
            title,
            payload.category.trim(),
            status,
            pct,
            owner_uid,
            owner_name,
            reviewer_uid,
            reviewer_name,
            payload.target_date.trim(),
            payload.description.trim(),
            now,
            id
        ],
    )?;
    let after = serde_json::json!({
        "id": id,
        "title": title,
        "category": payload.category.trim(),
        "status": status,
        "progress_pct": pct,
        "owner_user_id": owner_uid,
        "owner_name": owner_name,
        "reviewer_user_id": reviewer_uid,
        "reviewer_name": reviewer_name,
        "target_date": payload.target_date.trim(),
        "description": payload.description.trim()
    });
    record_history(
        &tx,
        &auth,
        "project",
        id,
        "project",
        id,
        "update",
        &format!("修改项目「{title}」(状态 {status}, 进度 {pct}%)"),
        Some(&before),
        Some(&after),
    )?;
    tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn submit_project_review(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(project_id): Path<i64>,
    Json(payload): Json<ProjectReviewPayload>,
) -> Result<Json<Value>, AppError> {
    let (satisfaction, stance, reservation_target, basis) = validate_review_fields(&payload)?;
    let comment = payload.comment.trim();
    let now = Utc::now().to_rfc3339();

    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;
    let proj = ensure_project_in_family(&tx, project_id, auth.family_id)?;
    if let Some(assigned_reviewer) = proj["reviewer_user_id"].as_i64() {
        if assigned_reviewer != auth.user_id {
            return Err(AppError::Forbidden(
                "仅该项目指定的复核人可提交复核意见".to_string(),
            ));
        }
    }
    let current_pct = proj["progress_pct"].as_i64().unwrap_or(0);
    let rev_pct = payload
        .progress_pct_at_review
        .map(|p| p.clamp(0, 100))
        .unwrap_or(current_pct);

    tx.execute(
        "INSERT INTO project_reviews
         (project_id, reviewer_user_id, reviewer_name, reviewer_side, progress_pct_at_review,
          satisfaction, stance, reservation_target, evidence_basis, comment, revision_no, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 1, ?11, ?11)",
        params![
            project_id,
            auth.user_id,
            auth.display_name,
            auth.party_side,
            rev_pct,
            satisfaction,
            stance,
            reservation_target,
            basis,
            comment,
            now
        ],
    )?;
    let review_id = tx.last_insert_rowid();

    let after = serde_json::json!({
        "id": review_id,
        "project_id": project_id,
        "reviewer_user_id": auth.user_id,
        "reviewer_name": auth.display_name,
        "progress_pct_at_review": rev_pct,
        "satisfaction": satisfaction,
        "stance": stance,
        "reservation_target": reservation_target,
        "evidence_basis": basis,
        "comment": comment,
        "revision_no": 1
    });
    record_history(
        &tx,
        &auth,
        "project_review",
        review_id,
        "project",
        project_id,
        "review",
        &format!(
            "复核项目「{}」：立场={stance}{}，满意度={satisfaction}",
            proj["title"].as_str().unwrap_or(""),
            if reservation_target.is_empty() {
                String::new()
            } else {
                format!("(针对 {reservation_target})")
            }
        ),
        None,
        Some(&after),
    )?;
    tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true, "id": review_id })))
}

pub async fn edit_project_review(
    State(state): State<AppState>,
    auth: AuthSession,
    Path((project_id, review_id)): Path<(i64, i64)>,
    Json(payload): Json<ProjectReviewPayload>,
) -> Result<Json<Value>, AppError> {
    let (satisfaction, stance, reservation_target, basis) = validate_review_fields(&payload)?;
    let comment = payload.comment.trim();
    let now = Utc::now().to_rfc3339();

    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;
    ensure_project_in_family(&tx, project_id, auth.family_id)?;

    let row: Option<(i64, i64, String, String, String, String, String, i64)> = tx
        .query_row(
            "SELECT reviewer_user_id, progress_pct_at_review, satisfaction, stance, reservation_target,
                    evidence_basis, comment, revision_no
             FROM project_reviews WHERE id = ?1 AND project_id = ?2",
            params![review_id, project_id],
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
    let Some((uid, old_pct, old_sat, old_stance, old_res_t, old_basis, old_comment, old_rev)) = row
    else {
        return Err(AppError::NotFound("复核记录不存在".to_string()));
    };
    if uid != auth.user_id {
        return Err(AppError::Forbidden("仅允许修改本人提交的复核记录".to_string()));
    }
    let rev_pct = payload
        .progress_pct_at_review
        .map(|p| p.clamp(0, 100))
        .unwrap_or(old_pct);
    let new_rev = old_rev + 1;

    tx.execute(
        "UPDATE project_reviews
         SET progress_pct_at_review = ?1, satisfaction = ?2, stance = ?3, reservation_target = ?4,
             evidence_basis = ?5, comment = ?6, revision_no = ?7, updated_at = ?8
         WHERE id = ?9",
        params![
            rev_pct,
            satisfaction,
            stance,
            reservation_target,
            basis,
            comment,
            new_rev,
            now,
            review_id
        ],
    )?;

    let before = serde_json::json!({
        "id": review_id,
        "progress_pct_at_review": old_pct,
        "satisfaction": old_sat,
        "stance": old_stance,
        "reservation_target": old_res_t,
        "evidence_basis": old_basis,
        "comment": old_comment,
        "revision_no": old_rev
    });
    let after = serde_json::json!({
        "id": review_id,
        "progress_pct_at_review": rev_pct,
        "satisfaction": satisfaction,
        "stance": stance,
        "reservation_target": reservation_target,
        "evidence_basis": basis,
        "comment": comment,
        "revision_no": new_rev
    });
    record_history(
        &tx,
        &auth,
        "project_review",
        review_id,
        "project",
        project_id,
        "edit_review",
        &format!("修订复核意见(第 {new_rev} 版)：立场={stance}，满意度={satisfaction}"),
        Some(&before),
        Some(&after),
    )?;
    tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true, "revision_no": new_rev })))
}

pub async fn append_project_update(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(project_id): Path<i64>,
    Json(payload): Json<ProjectUpdatePayload>,
) -> Result<Json<Value>, AppError> {
    let title = payload.title.trim();
    let content = payload.content.trim();
    if title.is_empty() || content.is_empty() {
        return Err(AppError::BadRequest("进展标题与内容不能为空".to_string()));
    }
    let update_type = match payload.update_type.trim() {
        "progress" | "milestone" | "blocker" | "note" => payload.update_type.trim(),
        _ => return Err(AppError::BadRequest("无效的进展类型".to_string())),
    };
    let now = Utc::now().to_rfc3339();

    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;
    let proj_before = ensure_project_in_family(&tx, project_id, auth.family_id)?;
    let current_pct = proj_before["progress_pct"].as_i64().unwrap_or(0);
    let new_pct = payload
        .progress_pct_snapshot
        .map(|p| p.clamp(0, 100))
        .unwrap_or(current_pct);

    tx.execute(
        "INSERT INTO project_updates
         (project_id, author_user_id, author_name, party_side, update_type, progress_pct_snapshot, title, content, revision_no, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1, ?9, ?9)",
        params![
            project_id,
            auth.user_id,
            auth.display_name,
            auth.party_side,
            update_type,
            new_pct,
            title,
            content,
            now
        ],
    )?;
    let upd_id = tx.last_insert_rowid();

    tx.execute(
        "UPDATE family_projects SET progress_pct = ?1, updated_at = ?2 WHERE id = ?3",
        params![new_pct, now, project_id],
    )?;

    let after = serde_json::json!({
        "id": upd_id,
        "project_id": project_id,
        "update_type": update_type,
        "progress_pct_snapshot": new_pct,
        "title": title,
        "content": content,
        "revision_no": 1
    });
    record_history(
        &tx,
        &auth,
        "project_update",
        upd_id,
        "project",
        project_id,
        "append_progress",
        &format!("为项目「{}」追加进展：{title} (进度 {new_pct}%)", proj_before["title"].as_str().unwrap_or("")),
        None,
        Some(&after),
    )?;
    tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true, "id": upd_id })))
}

pub async fn edit_project_update(
    State(state): State<AppState>,
    auth: AuthSession,
    Path((project_id, upd_id)): Path<(i64, i64)>,
    Json(payload): Json<ProjectUpdatePayload>,
) -> Result<Json<Value>, AppError> {
    let title = payload.title.trim();
    let content = payload.content.trim();
    if title.is_empty() || content.is_empty() {
        return Err(AppError::BadRequest("进展标题与内容不能为空".to_string()));
    }
    let update_type = match payload.update_type.trim() {
        "progress" | "milestone" | "blocker" | "note" => payload.update_type.trim(),
        _ => return Err(AppError::BadRequest("无效的进展类型".to_string())),
    };
    let now = Utc::now().to_rfc3339();

    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;
    ensure_project_in_family(&tx, project_id, auth.family_id)?;

    let row: Option<(i64, String, i64, String, String, i64)> = tx
        .query_row(
            "SELECT author_user_id, update_type, progress_pct_snapshot, title, content, revision_no
             FROM project_updates WHERE id = ?1 AND project_id = ?2",
            params![upd_id, project_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
        )
        .optional()?;
    let Some((author_id, old_type, old_pct, old_title, old_content, old_rev)) = row else {
        return Err(AppError::NotFound("进展记录不存在".to_string()));
    };
    if author_id != auth.user_id {
        return Err(AppError::Forbidden(
            "仅允许修改本人提交的进展内容".to_string(),
        ));
    }

    let new_pct = payload
        .progress_pct_snapshot
        .map(|p| p.clamp(0, 100))
        .unwrap_or(old_pct);
    let new_rev = old_rev + 1;

    tx.execute(
        "UPDATE project_updates
         SET update_type = ?1, progress_pct_snapshot = ?2, title = ?3, content = ?4, revision_no = ?5, updated_at = ?6
         WHERE id = ?7",
        params![update_type, new_pct, title, content, new_rev, now, upd_id],
    )?;

    if payload.progress_pct_snapshot.is_some() {
        tx.execute(
            "UPDATE family_projects SET progress_pct = ?1, updated_at = ?2 WHERE id = ?3",
            params![new_pct, now, project_id],
        )?;
    }

    let before = serde_json::json!({
        "id": upd_id,
        "update_type": old_type,
        "progress_pct_snapshot": old_pct,
        "title": old_title,
        "content": old_content,
        "revision_no": old_rev
    });
    let after = serde_json::json!({
        "id": upd_id,
        "update_type": update_type,
        "progress_pct_snapshot": new_pct,
        "title": title,
        "content": content,
        "revision_no": new_rev
    });
    record_history(
        &tx,
        &auth,
        "project_update",
        upd_id,
        "project",
        project_id,
        "update",
        &format!("修订进展「{title}」(第 {new_rev} 版)"),
        Some(&before),
        Some(&after),
    )?;
    tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true, "revision_no": new_rev })))
}

fn map_history_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<ImmutableHistoryDto> {
    Ok(ImmutableHistoryDto {
        id: r.get(0)?,
        family_id: r.get(1)?,
        entity_type: r.get(2)?,
        entity_id: r.get(3)?,
        parent_entity_type: r.get(4)?,
        parent_entity_id: r.get(5)?,
        action: r.get(6)?,
        actor_user_id: r.get(7)?,
        actor_name: r.get(8)?,
        actor_side: r.get(9)?,
        summary: r.get(10)?,
        before_json: r.get(11)?,
        after_json: r.get(12)?,
        prev_hash: r.get(13)?,
        entry_hash: r.get(14)?,
        created_at: r.get(15)?,
    })
}

pub async fn list_history(
    State(state): State<AppState>,
    auth: AuthSession,
    Query(query): Query<HistoryQuery>,
) -> Result<Json<Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let mut sql = String::from(
        "SELECT id, family_id, entity_type, entity_id, parent_entity_type, parent_entity_id,
                action, actor_user_id, actor_name, actor_side, summary, before_json, after_json,
                prev_hash, entry_hash, created_at
         FROM immutable_history WHERE family_id = ?",
    );
    let mut args: Vec<rusqlite::types::Value> = vec![auth.family_id.into()];

    if let Some(et) = query.entity_type.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        sql.push_str(" AND entity_type = ?");
        args.push(et.to_string().into());
    }
    if let Some(eid) = query.entity_id {
        sql.push_str(" AND (entity_id = ? OR parent_entity_id = ?)");
        args.push(eid.into());
        args.push(eid.into());
    }
    if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        sql.push_str(" AND (summary LIKE ? OR actor_name LIKE ? OR before_json LIKE ? OR after_json LIKE ?)");
        let pat = format!("%{q}%");
        args.push(pat.clone().into());
        args.push(pat.clone().into());
        args.push(pat.clone().into());
        args.push(pat.into());
    }
    let limit = query.limit.unwrap_or(200).clamp(1, 1000);
    sql.push_str(" ORDER BY id DESC LIMIT ?");
    args.push(limit.into());

    let mut stmt = db.prepare(&sql)?;
    let items = stmt
        .query_map(rusqlite::params_from_iter(args), map_history_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(serde_json::json!({ "ok": true, "items": items })))
}

pub async fn verify_history_chain(
    State(state): State<AppState>,
    auth: AuthSession,
) -> Result<Json<Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let mut stmt = db.prepare(
        "SELECT id, family_id, entity_type, entity_id, parent_entity_type, parent_entity_id,
                action, actor_user_id, actor_name, actor_side, summary, before_json, after_json,
                prev_hash, entry_hash, created_at
         FROM immutable_history WHERE family_id = ?1 ORDER BY id ASC",
    )?;
    let rows = stmt
        .query_map(params![auth.family_id], map_history_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let mut expected_prev = "GENESIS".to_string();
    let mut valid = true;
    let mut broken_id: Option<i64> = None;

    for row in &rows {
        if row.prev_hash != expected_prev {
            valid = false;
            broken_id = Some(row.id);
            break;
        }
        let recomputed = compute_history_hash(
            &row.prev_hash,
            row.family_id,
            &row.entity_type,
            row.entity_id,
            &row.action,
            row.actor_user_id,
            &row.summary,
            &row.before_json,
            &row.after_json,
            &row.created_at,
        );
        if recomputed != row.entry_hash {
            valid = false;
            broken_id = Some(row.id);
            break;
        }
        expected_prev = row.entry_hash.clone();
    }

    Ok(Json(serde_json::json!({
        "ok": true,
        "valid": valid,
        "total_entries": rows.len(),
        "head_hash": expected_prev,
        "broken_id": broken_id
    })))
}
