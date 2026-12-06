use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::Utc;
use rusqlite::{params, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::{
    auth::AuthSession,
    error::AppError,
    routes::projects_history::record_history,
    state::AppState,
};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AccountDto {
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

#[derive(Debug, Deserialize)]
pub struct AccountPayload {
    pub name: String,
    pub account_type: String,
    #[serde(default = "default_cny")]
    pub currency: String,
    pub balance_cents: i64,
    #[serde(default)]
    pub institution: String,
    pub is_liability: Option<bool>,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TransactionDto {
    pub id: i64,
    pub account_id: i64,
    pub account_name: String,
    pub transfer_to_account_id: Option<i64>,
    pub transfer_to_account_name: Option<String>,
    pub tx_type: String,
    pub category: String,
    pub amount_cents: i64,
    pub occurred_on: String,
    pub merchant: String,
    pub note: String,
    pub tags: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct TransactionPayload {
    pub account_id: i64,
    pub transfer_to_account_id: Option<i64>,
    pub tx_type: String,
    pub category: String,
    pub amount_cents: i64,
    pub occurred_on: String,
    #[serde(default)]
    pub merchant: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub tags: String,
}

#[derive(Debug, Deserialize)]
pub struct TransactionFilter {
    pub month: Option<String>,
    pub account_id: Option<i64>,
    pub tx_type: Option<String>,
    pub category: Option<String>,
    pub q: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct BudgetDto {
    pub id: i64,
    pub month: String,
    pub category: String,
    pub limit_cents: i64,
    pub spent_cents: i64,
    pub remaining_cents: i64,
    pub usage_pct: f64,
    pub over_budget: bool,
    pub note: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct BudgetPayload {
    pub month: String,
    pub category: String,
    pub limit_cents: i64,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Deserialize)]
pub struct BudgetQuery {
    pub month: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CashflowQuery {
    pub months: Option<usize>,
    pub month: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct MonthlyCashflow {
    pub month: String,
    pub income_cents: i64,
    pub expense_cents: i64,
    pub net_cents: i64,
    pub savings_rate_pct: f64,
}

#[derive(Debug, Serialize)]
pub struct CategoryBreakdown {
    pub category: String,
    pub amount_cents: i64,
    pub share_pct: f64,
}

#[derive(Debug, Serialize)]
pub struct CashflowResponse {
    pub ok: bool,
    pub series: Vec<MonthlyCashflow>,
    pub active_month: String,
    pub expense_categories: Vec<CategoryBreakdown>,
    pub income_categories: Vec<CategoryBreakdown>,
}

fn default_cny() -> String {
    "CNY".to_string()
}

fn validate_tx_type(tx_type: &str) -> Result<&str, AppError> {
    let trimmed = tx_type.trim();
    match trimmed {
        "income" | "expense" | "transfer" => Ok(trimmed),
        _ => Err(AppError::BadRequest(
            "交易类型必须是 income、expense 或 transfer".to_string(),
        )),
    }
}

fn account_is_liability(tx: &Transaction<'_>, account_id: i64) -> Result<bool, AppError> {
    let liab: Option<i64> = tx
        .query_row(
            "SELECT is_liability FROM accounts WHERE id = ?1",
            params![account_id],
            |r| r.get(0),
        )
        .optional()?;
    match liab {
        Some(v) => Ok(v != 0),
        None => Err(AppError::NotFound(format!("账户 {account_id} 不存在"))),
    }
}

fn apply_tx_delta(
    tx: &Transaction<'_>,
    account_id: i64,
    transfer_to_account_id: Option<i64>,
    tx_type: &str,
    amount_cents: i64,
    sign: i64,
) -> Result<(), AppError> {
    let src_liab = account_is_liability(tx, account_id)?;
    let now = Utc::now().to_rfc3339();
    match tx_type {
        "income" => {
            let delta = if src_liab {
                -amount_cents * sign
            } else {
                amount_cents * sign
            };
            tx.execute(
                "UPDATE accounts SET balance_cents = balance_cents + ?1, updated_at = ?2 WHERE id = ?3",
                params![delta, now, account_id],
            )?;
        }
        "expense" => {
            let delta = if src_liab {
                amount_cents * sign
            } else {
                -amount_cents * sign
            };
            tx.execute(
                "UPDATE accounts SET balance_cents = balance_cents + ?1, updated_at = ?2 WHERE id = ?3",
                params![delta, now, account_id],
            )?;
        }
        "transfer" => {
            let to_id = transfer_to_account_id.ok_or_else(|| {
                AppError::BadRequest("转账交易必须指定转入账户".to_string())
            })?;
            if to_id == account_id {
                return Err(AppError::BadRequest("转出与转入账户不能相同".to_string()));
            }
            let dst_liab = account_is_liability(tx, to_id)?;
            let src_delta = if src_liab {
                amount_cents * sign
            } else {
                -amount_cents * sign
            };
            let dst_delta = if dst_liab {
                -amount_cents * sign
            } else {
                amount_cents * sign
            };
            tx.execute(
                "UPDATE accounts SET balance_cents = balance_cents + ?1, updated_at = ?2 WHERE id = ?3",
                params![src_delta, now, account_id],
            )?;
            tx.execute(
                "UPDATE accounts SET balance_cents = balance_cents + ?1, updated_at = ?2 WHERE id = ?3",
                params![dst_delta, now, to_id],
            )?;
        }
        _ => return Err(AppError::BadRequest("不支持的交易类型".to_string())),
    }
    Ok(())
}

pub async fn list_accounts(
    State(state): State<AppState>,
    _auth: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let mut stmt = db.prepare(
        "SELECT id, name, account_type, currency, balance_cents, initial_balance_cents,
                institution, is_liability, archived, note, created_at, updated_at
         FROM accounts
         ORDER BY archived ASC, is_liability ASC, id ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(AccountDto {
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
    })?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(Json(serde_json::json!({ "ok": true, "items": items })))
}

pub async fn create_account(
    State(state): State<AppState>,
    auth: AuthSession,
    Json(payload): Json<AccountPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let name = payload.name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("账户名称不能为空".to_string()));
    }
    let account_type = payload.account_type.trim();
    if account_type.is_empty() {
        return Err(AppError::BadRequest("账户类型不能为空".to_string()));
    }
    let is_liability = payload
        .is_liability
        .unwrap_or_else(|| matches!(account_type, "credit" | "loan"));
    let now = Utc::now().to_rfc3339();
    let currency = payload.currency.trim().to_uppercase();

    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    db.execute(
        "INSERT INTO accounts
         (name, account_type, currency, balance_cents, initial_balance_cents, institution, is_liability, archived, note, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
        params![
            name,
            account_type,
            if currency.is_empty() { "CNY" } else { currency.as_str() },
            payload.balance_cents,
            payload.institution.trim(),
            if is_liability { 1 } else { 0 },
            if payload.archived { 1 } else { 0 },
            payload.note.trim(),
            now
        ],
    )?;
    let id = db.last_insert_rowid();
    let after = serde_json::json!({ "id": id, "name": name, "account_type": account_type, "balance_cents": payload.balance_cents });
    record_history(&db, &auth, "account", id, "account", id, "create", &format!("创建账户「{name}」"), None, Some(&after))?;
    state.push_log(format!("account created id={id} name={name}"));
    Ok(Json(serde_json::json!({ "ok": true, "id": id })))
}

pub async fn update_account(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
    Json(payload): Json<AccountPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let name = payload.name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("账户名称不能为空".to_string()));
    }
    let account_type = payload.account_type.trim();
    let is_liability = payload
        .is_liability
        .unwrap_or_else(|| matches!(account_type, "credit" | "loan"));
    let currency = payload.currency.trim().to_uppercase();
    let now = Utc::now().to_rfc3339();

    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let changed = db.execute(
        "UPDATE accounts
         SET name = ?1, account_type = ?2, currency = ?3, balance_cents = ?4,
             institution = ?5, is_liability = ?6, archived = ?7, note = ?8, updated_at = ?9
         WHERE id = ?10",
        params![
            name,
            account_type,
            if currency.is_empty() { "CNY" } else { currency.as_str() },
            payload.balance_cents,
            payload.institution.trim(),
            if is_liability { 1 } else { 0 },
            if payload.archived { 1 } else { 0 },
            payload.note.trim(),
            now,
            id
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound("账户不存在".to_string()));
    }
    let after = serde_json::json!({ "id": id, "name": name, "account_type": account_type, "balance_cents": payload.balance_cents });
    record_history(&db, &auth, "account", id, "account", id, "update", &format!("更新账户「{name}」"), None, Some(&after))?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn delete_account(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx_count: i64 = db.query_row(
        "SELECT COUNT(*) FROM transactions WHERE account_id = ?1 OR transfer_to_account_id = ?1",
        params![id],
        |r| r.get(0),
    )?;
    if tx_count > 0 {
        return Err(AppError::Conflict(
            "该账户下仍有流水记录，请先删除流水或将其归档".to_string(),
        ));
    }
    let changed = db.execute("DELETE FROM accounts WHERE id = ?1", params![id])?;
    if changed == 0 {
        return Err(AppError::NotFound("账户不存在".to_string()));
    }
    record_history(&db, &auth, "account", id, "account", id, "delete", &format!("删除账户 #{id}"), None, None)?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn list_transactions(
    State(state): State<AppState>,
    _auth: AuthSession,
    Query(filter): Query<TransactionFilter>,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;

    let mut sql = String::from(
        "SELECT t.id, t.account_id, a.name, t.transfer_to_account_id, b.name,
                t.tx_type, t.category, t.amount_cents, t.occurred_on,
                t.merchant, t.note, t.tags, t.created_at
         FROM transactions t
         JOIN accounts a ON a.id = t.account_id
         LEFT JOIN accounts b ON b.id = t.transfer_to_account_id
         WHERE 1=1",
    );
    let mut params_vec: Vec<rusqlite::types::Value> = Vec::new();

    if let Some(month) = filter.month.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        sql.push_str(" AND substr(t.occurred_on, 1, 7) = ?");
        params_vec.push(month.to_string().into());
    }
    if let Some(account_id) = filter.account_id {
        sql.push_str(" AND (t.account_id = ? OR t.transfer_to_account_id = ?)");
        params_vec.push(account_id.into());
        params_vec.push(account_id.into());
    }
    if let Some(tx_type) = filter.tx_type.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        sql.push_str(" AND t.tx_type = ?");
        params_vec.push(tx_type.to_string().into());
    }
    if let Some(category) = filter.category.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        sql.push_str(" AND t.category = ?");
        params_vec.push(category.to_string().into());
    }
    if let Some(q) = filter.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        sql.push_str(" AND (t.category LIKE ? OR t.merchant LIKE ? OR t.note LIKE ? OR t.tags LIKE ?)");
        let pat = format!("%{q}%");
        params_vec.push(pat.clone().into());
        params_vec.push(pat.clone().into());
        params_vec.push(pat.clone().into());
        params_vec.push(pat.into());
    }

    let limit = filter.limit.unwrap_or(200).clamp(1, 1000);
    sql.push_str(" ORDER BY t.occurred_on DESC, t.id DESC LIMIT ?");
    params_vec.push(limit.into());

    let mut stmt = db.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(params_vec), |r| {
        Ok(TransactionDto {
            id: r.get(0)?,
            account_id: r.get(1)?,
            account_name: r.get(2)?,
            transfer_to_account_id: r.get(3)?,
            transfer_to_account_name: r.get(4)?,
            tx_type: r.get(5)?,
            category: r.get(6)?,
            amount_cents: r.get(7)?,
            occurred_on: r.get(8)?,
            merchant: r.get(9)?,
            note: r.get(10)?,
            tags: r.get(11)?,
            created_at: r.get(12)?,
        })
    })?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(Json(serde_json::json!({ "ok": true, "items": items })))
}

pub async fn create_transaction(
    State(state): State<AppState>,
    auth: AuthSession,
    Json(payload): Json<TransactionPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let tx_type = validate_tx_type(&payload.tx_type)?;
    if payload.amount_cents <= 0 {
        return Err(AppError::BadRequest("交易金额必须大于 0".to_string()));
    }
    let category = payload.category.trim();
    if category.is_empty() {
        return Err(AppError::BadRequest("交易分类不能为空".to_string()));
    }
    let occurred_on = payload.occurred_on.trim();
    if occurred_on.len() < 10 {
        return Err(AppError::BadRequest("交易日期格式应为 YYYY-MM-DD".to_string()));
    }
    let now = Utc::now().to_rfc3339();

    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let db_tx = db.transaction()?;
    apply_tx_delta(
        &db_tx,
        payload.account_id,
        payload.transfer_to_account_id,
        tx_type,
        payload.amount_cents,
        1,
    )?;
    db_tx.execute(
        "INSERT INTO transactions
         (account_id, transfer_to_account_id, tx_type, category, amount_cents, occurred_on, merchant, note, tags, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            payload.account_id,
            if tx_type == "transfer" { payload.transfer_to_account_id } else { None },
            tx_type,
            category,
            payload.amount_cents,
            occurred_on,
            payload.merchant.trim(),
            payload.note.trim(),
            payload.tags.trim(),
            now
        ],
    )?;
    let id = db_tx.last_insert_rowid();
    let after = serde_json::json!({ "id": id, "tx_type": tx_type, "category": category, "amount_cents": payload.amount_cents, "occurred_on": occurred_on });
    record_history(&db_tx, &auth, "transaction", id, "account", payload.account_id, "create", &format!("记账 {tx_type} {category} ¥{:.2}", payload.amount_cents as f64 / 100.0), None, Some(&after))?;
    db_tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true, "id": id })))
}

pub async fn update_transaction(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
    Json(payload): Json<TransactionPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let new_type = validate_tx_type(&payload.tx_type)?;
    if payload.amount_cents <= 0 {
        return Err(AppError::BadRequest("交易金额必须大于 0".to_string()));
    }
    let category = payload.category.trim();
    if category.is_empty() {
        return Err(AppError::BadRequest("交易分类不能为空".to_string()));
    }
    let occurred_on = payload.occurred_on.trim();
    if occurred_on.len() < 10 {
        return Err(AppError::BadRequest("交易日期格式应为 YYYY-MM-DD".to_string()));
    }

    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let db_tx = db.transaction()?;
    let old: Option<(i64, Option<i64>, String, i64)> = db_tx
        .query_row(
            "SELECT account_id, transfer_to_account_id, tx_type, amount_cents FROM transactions WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((old_acc, old_to, old_type, old_amt)) = old else {
        return Err(AppError::NotFound("流水记录不存在".to_string()));
    };

    apply_tx_delta(&db_tx, old_acc, old_to, &old_type, old_amt, -1)?;
    apply_tx_delta(
        &db_tx,
        payload.account_id,
        payload.transfer_to_account_id,
        new_type,
        payload.amount_cents,
        1,
    )?;

    db_tx.execute(
        "UPDATE transactions
         SET account_id = ?1, transfer_to_account_id = ?2, tx_type = ?3, category = ?4,
             amount_cents = ?5, occurred_on = ?6, merchant = ?7, note = ?8, tags = ?9
         WHERE id = ?10",
        params![
            payload.account_id,
            if new_type == "transfer" { payload.transfer_to_account_id } else { None },
            new_type,
            category,
            payload.amount_cents,
            occurred_on,
            payload.merchant.trim(),
            payload.note.trim(),
            payload.tags.trim(),
            id
        ],
    )?;
    let before = serde_json::json!({ "id": id, "account_id": old_acc, "tx_type": old_type, "amount_cents": old_amt });
    let after = serde_json::json!({ "id": id, "account_id": payload.account_id, "tx_type": new_type, "category": category, "amount_cents": payload.amount_cents });
    record_history(&db_tx, &auth, "transaction", id, "account", payload.account_id, "update", &format!("修改流水 #{id} ({category})"), Some(&before), Some(&after))?;
    db_tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn delete_transaction(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, AppError> {
    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let db_tx = db.transaction()?;
    let old: Option<(i64, Option<i64>, String, i64)> = db_tx
        .query_row(
            "SELECT account_id, transfer_to_account_id, tx_type, amount_cents FROM transactions WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((old_acc, old_to, old_type, old_amt)) = old else {
        return Err(AppError::NotFound("流水记录不存在".to_string()));
    };
    apply_tx_delta(&db_tx, old_acc, old_to, &old_type, old_amt, -1)?;
    db_tx.execute("DELETE FROM transactions WHERE id = ?1", params![id])?;
    let before = serde_json::json!({ "id": id, "account_id": old_acc, "tx_type": old_type, "amount_cents": old_amt });
    record_history(&db_tx, &auth, "transaction", id, "account", old_acc, "delete", &format!("删除流水 #{id} (¥{:.2})", old_amt as f64 / 100.0), Some(&before), None)?;
    db_tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn list_budgets(
    State(state): State<AppState>,
    _auth: AuthSession,
    Query(query): Query<BudgetQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let month = query
        .month
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| Utc::now().format("%Y-%m").to_string());

    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let mut stmt = db.prepare(
        "SELECT b.id, b.month, b.category, b.limit_cents, b.note, b.created_at,
                COALESCE((
                    SELECT SUM(t.amount_cents)
                    FROM transactions t
                    WHERE t.tx_type = 'expense'
                      AND substr(t.occurred_on, 1, 7) = b.month
                      AND t.category = b.category
                ), 0) AS spent_cents
         FROM budgets b
         WHERE b.month = ?1
         ORDER BY b.limit_cents DESC, b.category ASC",
    )?;
    let rows = stmt.query_map(params![month], |r| {
        let limit_cents: i64 = r.get(3)?;
        let spent_cents: i64 = r.get(6)?;
        let remaining_cents = limit_cents - spent_cents;
        let usage_pct = if limit_cents > 0 {
            (spent_cents as f64 / limit_cents as f64) * 100.0
        } else {
            0.0
        };
        Ok(BudgetDto {
            id: r.get(0)?,
            month: r.get(1)?,
            category: r.get(2)?,
            limit_cents,
            spent_cents,
            remaining_cents,
            usage_pct: (usage_pct * 10.0).round() / 10.0,
            over_budget: spent_cents > limit_cents,
            note: r.get(4)?,
            created_at: r.get(5)?,
        })
    })?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(Json(serde_json::json!({ "ok": true, "month": month, "items": items })))
}

pub async fn upsert_budget(
    State(state): State<AppState>,
    _auth: AuthSession,
    Json(payload): Json<BudgetPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let month = payload.month.trim();
    let category = payload.category.trim();
    if month.len() != 7 {
        return Err(AppError::BadRequest("月份格式应为 YYYY-MM".to_string()));
    }
    if category.is_empty() {
        return Err(AppError::BadRequest("预算分类不能为空".to_string()));
    }
    if payload.limit_cents <= 0 {
        return Err(AppError::BadRequest("预算限额必须大于 0".to_string()));
    }
    let now = Utc::now().to_rfc3339();
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    db.execute(
        "INSERT INTO budgets (month, category, limit_cents, note, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(month, category) DO UPDATE SET
           limit_cents = excluded.limit_cents,
           note = excluded.note",
        params![month, category, payload.limit_cents, payload.note.trim(), now],
    )?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn delete_budget(
    State(state): State<AppState>,
    _auth: AuthSession,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let changed = db.execute("DELETE FROM budgets WHERE id = ?1", params![id])?;
    if changed == 0 {
        return Err(AppError::NotFound("预算记录不存在".to_string()));
    }
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn cashflow_report(
    State(state): State<AppState>,
    _auth: AuthSession,
    Query(query): Query<CashflowQuery>,
) -> Result<Json<CashflowResponse>, AppError> {
    let months_limit = query.months.unwrap_or(12).clamp(1, 36);
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;

    let mut stmt = db.prepare(
        "SELECT substr(occurred_on, 1, 7) AS ym, tx_type, SUM(amount_cents)
         FROM transactions
         WHERE tx_type IN ('income', 'expense')
         GROUP BY ym, tx_type
         ORDER BY ym ASC",
    )?;
    let mut map: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, i64>(2)?,
        ))
    })?;
    for row in rows {
        let (ym, tx_type, total) = row?;
        let entry = map.entry(ym).or_insert((0, 0));
        if tx_type == "income" {
            entry.0 += total;
        } else {
            entry.1 += total;
        }
    }

    let mut all_series: Vec<MonthlyCashflow> = map
        .into_iter()
        .map(|(month, (income, expense))| {
            let net = income - expense;
            let rate = if income > 0 {
                (net as f64 / income as f64) * 100.0
            } else {
                0.0
            };
            MonthlyCashflow {
                month,
                income_cents: income,
                expense_cents: expense,
                net_cents: net,
                savings_rate_pct: (rate * 10.0).round() / 10.0,
            }
        })
        .collect();
    if all_series.len() > months_limit {
        let start = all_series.len() - months_limit;
        all_series = all_series.split_off(start);
    }

    let active_month = query
        .month
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| all_series.last().map(|s| s.month.clone()))
        .unwrap_or_else(|| Utc::now().format("%Y-%m").to_string());

    let expense_categories = query_category_breakdown(&db, &active_month, "expense")?;
    let income_categories = query_category_breakdown(&db, &active_month, "income")?;

    Ok(Json(CashflowResponse {
        ok: true,
        series: all_series,
        active_month,
        expense_categories,
        income_categories,
    }))
}

fn query_category_breakdown(
    conn: &rusqlite::Connection,
    month: &str,
    tx_type: &str,
) -> Result<Vec<CategoryBreakdown>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT category, SUM(amount_cents) AS total
         FROM transactions
         WHERE substr(occurred_on, 1, 7) = ?1 AND tx_type = ?2
         GROUP BY category
         ORDER BY total DESC",
    )?;
    let rows = stmt.query_map(params![month, tx_type], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
    })?;
    let mut raw = Vec::new();
    let mut grand_total: i64 = 0;
    for row in rows {
        let (cat, amt) = row?;
        grand_total += amt;
        raw.push((cat, amt));
    }
    Ok(raw
        .into_iter()
        .map(|(category, amount_cents)| {
            let share = if grand_total > 0 {
                (amount_cents as f64 / grand_total as f64) * 100.0
            } else {
                0.0
            };
            CategoryBreakdown {
                category,
                amount_cents,
                share_pct: (share * 10.0).round() / 10.0,
            }
        })
        .collect())
}
