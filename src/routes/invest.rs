use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::{
    auth::AuthSession,
    error::AppError,
    routes::{fx_multiplier, load_fx_rates, projects_history::record_history},
    state::AppState,
};

#[derive(Debug, Serialize, Clone)]
pub struct HoldingDto {
    pub id: i64,
    pub symbol: String,
    pub name: String,
    pub asset_class: String,
    pub market: String,
    pub currency: String,
    pub quantity: f64,
    pub avg_cost: f64,
    pub current_price: f64,
    pub market_value: f64,
    pub market_value_cny: f64,
    pub cost_basis_cny: f64,
    pub unrealized_pnl_cny: f64,
    pub unrealized_pnl_pct: f64,
    pub account_id: Option<i64>,
    pub note: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct HoldingPayload {
    pub symbol: String,
    pub name: String,
    pub asset_class: String,
    #[serde(default = "default_market")]
    pub market: String,
    #[serde(default = "default_cny")]
    pub currency: String,
    pub quantity: f64,
    pub avg_cost: f64,
    pub current_price: f64,
    pub account_id: Option<i64>,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Serialize)]
pub struct TradeDto {
    pub id: i64,
    pub holding_id: i64,
    pub symbol: String,
    pub holding_name: String,
    pub side: String,
    pub quantity: f64,
    pub price: f64,
    pub fee: f64,
    pub total_amount: f64,
    pub traded_on: String,
    pub note: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct TradePayload {
    pub holding_id: i64,
    pub side: String,
    pub quantity: f64,
    pub price: f64,
    #[serde(default)]
    pub fee: f64,
    pub traded_on: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Deserialize)]
pub struct TradeQuery {
    pub holding_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AllocationTargetDto {
    pub asset_class: String,
    pub target_pct: f64,
    pub tolerance_pct: f64,
    pub note: String,
}

#[derive(Debug, Deserialize)]
pub struct AllocationTargetsPayload {
    pub targets: Vec<AllocationTargetDto>,
}

#[derive(Debug, Serialize)]
pub struct RebalanceItem {
    pub asset_class: String,
    pub current_value_cny: f64,
    pub actual_pct: f64,
    pub target_pct: f64,
    pub tolerance_pct: f64,
    pub diff_pct: f64,
    pub status: String,
    pub suggested_action_cny: f64,
    pub note: String,
}

#[derive(Debug, Serialize)]
pub struct InvestSummaryResponse {
    pub ok: bool,
    pub total_market_value_cny: f64,
    pub total_cost_cny: f64,
    pub unrealized_pnl_cny: f64,
    pub unrealized_pnl_pct: f64,
    pub total_dividends_cny: f64,
    pub holdings_count: usize,
    pub top5_concentration_pct: f64,
    pub rebalance: Vec<RebalanceItem>,
}

fn default_market() -> String {
    "A-SHARE".to_string()
}

fn default_cny() -> String {
    "CNY".to_string()
}

fn normalize_asset_class(cls: &str) -> Result<String, AppError> {
    let lower = cls.trim().to_lowercase();
    match lower.as_str() {
        "equity" | "fund" | "bond" | "cash" | "other" => Ok(lower),
        _ => Err(AppError::BadRequest(
            "资产大类必须是 equity、fund、bond、cash 或 other".to_string(),
        )),
    }
}

fn round2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

pub fn load_holdings_internal(conn: &rusqlite::Connection) -> Result<Vec<HoldingDto>, AppError> {
    let (usd_cny, hkd_cny) = load_fx_rates(conn)?;
    let mut stmt = conn.prepare(
        "SELECT id, symbol, name, asset_class, market, currency,
                quantity, avg_cost, current_price, account_id, note, updated_at
         FROM holdings
         ORDER BY (quantity * current_price) DESC, id ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        let currency: String = r.get(5)?;
        let quantity: f64 = r.get(6)?;
        let avg_cost: f64 = r.get(7)?;
        let current_price: f64 = r.get(8)?;
        let fx = fx_multiplier(&currency, usd_cny, hkd_cny);
        let mv = quantity * current_price;
        let mv_cny = mv * fx;
        let cost_cny = quantity * avg_cost * fx;
        let pnl_cny = mv_cny - cost_cny;
        let pnl_pct = if cost_cny > 1e-6 {
            (pnl_cny / cost_cny) * 100.0
        } else {
            0.0
        };
        Ok(HoldingDto {
            id: r.get(0)?,
            symbol: r.get(1)?,
            name: r.get(2)?,
            asset_class: r.get(3)?,
            market: r.get(4)?,
            currency,
            quantity,
            avg_cost: round2(avg_cost),
            current_price: round2(current_price),
            market_value: round2(mv),
            market_value_cny: round2(mv_cny),
            cost_basis_cny: round2(cost_cny),
            unrealized_pnl_cny: round2(pnl_cny),
            unrealized_pnl_pct: round2(pnl_pct),
            account_id: r.get(9)?,
            note: r.get(10)?,
            updated_at: r.get(11)?,
        })
    })?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

pub fn compute_rebalance_internal(
    conn: &rusqlite::Connection,
    holdings: &[HoldingDto],
) -> Result<(f64, Vec<RebalanceItem>), AppError> {
    let total_cny: f64 = holdings.iter().map(|h| h.market_value_cny).sum();
    let mut class_values: BTreeMap<String, f64> = BTreeMap::new();
    for h in holdings {
        *class_values.entry(h.asset_class.clone()).or_insert(0.0) += h.market_value_cny;
    }

    let mut stmt = conn.prepare(
        "SELECT asset_class, target_pct, tolerance_pct, note FROM allocation_targets ORDER BY target_pct DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(AllocationTargetDto {
            asset_class: r.get(0)?,
            target_pct: r.get(1)?,
            tolerance_pct: r.get(2)?,
            note: r.get(3)?,
        })
    })?;
    let mut seen = BTreeMap::new();
    let mut items = Vec::new();
    for row in rows {
        let t = row?;
        let val = *class_values.get(&t.asset_class).unwrap_or(&0.0);
        seen.insert(t.asset_class.clone(), true);
        let actual_pct = if total_cny > 1e-6 {
            (val / total_cny) * 100.0
        } else {
            0.0
        };
        let diff_pct = actual_pct - t.target_pct;
        let status = if total_cny <= 1e-6 {
            "ok"
        } else if diff_pct > t.tolerance_pct {
            "over"
        } else if diff_pct < -t.tolerance_pct {
            "under"
        } else {
            "ok"
        };
        let suggested = (t.target_pct / 100.0) * total_cny - val;
        items.push(RebalanceItem {
            asset_class: t.asset_class,
            current_value_cny: round2(val),
            actual_pct: round2(actual_pct),
            target_pct: round2(t.target_pct),
            tolerance_pct: round2(t.tolerance_pct),
            diff_pct: round2(diff_pct),
            status: status.to_string(),
            suggested_action_cny: round2(suggested),
            note: t.note,
        });
    }

    for (cls, val) in class_values {
        if !seen.contains_key(&cls) {
            let actual_pct = if total_cny > 1e-6 {
                (val / total_cny) * 100.0
            } else {
                0.0
            };
            items.push(RebalanceItem {
                asset_class: cls,
                current_value_cny: round2(val),
                actual_pct: round2(actual_pct),
                target_pct: 0.0,
                tolerance_pct: 0.0,
                diff_pct: round2(actual_pct),
                status: if val > 0.0 { "over" } else { "ok" }.to_string(),
                suggested_action_cny: round2(-val),
                note: "未配置目标占比".to_string(),
            });
        }
    }

    Ok((round2(total_cny), items))
}

pub async fn list_holdings(
    State(state): State<AppState>,
    _auth: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let items = load_holdings_internal(&db)?;
    Ok(Json(serde_json::json!({ "ok": true, "items": items })))
}

pub async fn create_holding(
    State(state): State<AppState>,
    auth: AuthSession,
    Json(payload): Json<HoldingPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let symbol = payload.symbol.trim().to_uppercase();
    let name = payload.name.trim();
    if symbol.is_empty() || name.is_empty() {
        return Err(AppError::BadRequest("标的代码和名称不能为空".to_string()));
    }
    if payload.quantity < 0.0 || payload.avg_cost < 0.0 || payload.current_price < 0.0 {
        return Err(AppError::BadRequest("数量和价格不能为负数".to_string()));
    }
    let asset_class = normalize_asset_class(&payload.asset_class)?;
    let currency = payload.currency.trim().to_uppercase();
    let now = Utc::now().to_rfc3339();

    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    db.execute(
        "INSERT INTO holdings
         (symbol, name, asset_class, market, currency, quantity, avg_cost, current_price, account_id, note, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            symbol,
            name,
            asset_class,
            payload.market.trim().to_uppercase(),
            if currency.is_empty() { "CNY" } else { currency.as_str() },
            payload.quantity,
            payload.avg_cost,
            payload.current_price,
            payload.account_id,
            payload.note.trim(),
            now
        ],
    )?;
    let id = db.last_insert_rowid();
    let after = serde_json::json!({ "id": id, "symbol": symbol, "name": name, "quantity": payload.quantity, "avg_cost": payload.avg_cost });
    record_history(&db, &auth, "holding", id, "holding", id, "create", &format!("新增持仓 {symbol} {name}"), None, Some(&after))?;
    Ok(Json(serde_json::json!({ "ok": true, "id": id })))
}

pub async fn update_holding(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
    Json(payload): Json<HoldingPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let symbol = payload.symbol.trim().to_uppercase();
    let name = payload.name.trim();
    if symbol.is_empty() || name.is_empty() {
        return Err(AppError::BadRequest("标的代码和名称不能为空".to_string()));
    }
    if payload.quantity < 0.0 || payload.avg_cost < 0.0 || payload.current_price < 0.0 {
        return Err(AppError::BadRequest("数量和价格不能为负数".to_string()));
    }
    let asset_class = normalize_asset_class(&payload.asset_class)?;
    let currency = payload.currency.trim().to_uppercase();
    let now = Utc::now().to_rfc3339();

    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let changed = db.execute(
        "UPDATE holdings
         SET symbol = ?1, name = ?2, asset_class = ?3, market = ?4, currency = ?5,
             quantity = ?6, avg_cost = ?7, current_price = ?8, account_id = ?9, note = ?10, updated_at = ?11
         WHERE id = ?12",
        params![
            symbol,
            name,
            asset_class,
            payload.market.trim().to_uppercase(),
            if currency.is_empty() { "CNY" } else { currency.as_str() },
            payload.quantity,
            payload.avg_cost,
            payload.current_price,
            payload.account_id,
            payload.note.trim(),
            now,
            id
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound("持仓标的不存在".to_string()));
    }
    let after = serde_json::json!({ "id": id, "symbol": symbol, "quantity": payload.quantity, "current_price": payload.current_price });
    record_history(&db, &auth, "holding", id, "holding", id, "update", &format!("更新持仓 {symbol} {name}"), None, Some(&after))?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn delete_holding(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let changed = db.execute("DELETE FROM holdings WHERE id = ?1", params![id])?;
    if changed == 0 {
        return Err(AppError::NotFound("持仓标的不存在".to_string()));
    }
    record_history(&db, &auth, "holding", id, "holding", id, "delete", &format!("删除持仓 #{id}"), None, None)?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn list_trades(
    State(state): State<AppState>,
    _auth: AuthSession,
    Query(query): Query<TradeQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let mut sql = String::from(
        "SELECT t.id, t.holding_id, h.symbol, h.name, t.side, t.quantity, t.price, t.fee,
                t.total_amount, t.traded_on, t.note, t.created_at
         FROM investment_trades t
         JOIN holdings h ON h.id = t.holding_id",
    );
    let mut args: Vec<rusqlite::types::Value> = Vec::new();
    if let Some(hid) = query.holding_id {
        sql.push_str(" WHERE t.holding_id = ?");
        args.push(hid.into());
    }
    sql.push_str(" ORDER BY t.traded_on DESC, t.id DESC LIMIT 300");

    let mut stmt = db.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(args), |r| {
        Ok(TradeDto {
            id: r.get(0)?,
            holding_id: r.get(1)?,
            symbol: r.get(2)?,
            holding_name: r.get(3)?,
            side: r.get(4)?,
            quantity: r.get(5)?,
            price: r.get(6)?,
            fee: r.get(7)?,
            total_amount: r.get(8)?,
            traded_on: r.get(9)?,
            note: r.get(10)?,
            created_at: r.get(11)?,
        })
    })?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(Json(serde_json::json!({ "ok": true, "items": items })))
}

pub async fn create_trade(
    State(state): State<AppState>,
    auth: AuthSession,
    Json(payload): Json<TradePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let side = payload.side.trim().to_lowercase();
    if !matches!(side.as_str(), "buy" | "sell" | "dividend") {
        return Err(AppError::BadRequest(
            "交易方向必须是 buy、sell 或 dividend".to_string(),
        ));
    }
    if payload.price < 0.0 || payload.fee < 0.0 || payload.quantity < 0.0 {
        return Err(AppError::BadRequest("数量、价格与手续费不能为负".to_string()));
    }
    if side != "dividend" && payload.quantity <= 0.0 {
        return Err(AppError::BadRequest("买入或卖出数量必须大于 0".to_string()));
    }
    let traded_on = payload.traded_on.trim();
    if traded_on.len() < 10 {
        return Err(AppError::BadRequest("交易日期格式应为 YYYY-MM-DD".to_string()));
    }

    let now = Utc::now().to_rfc3339();
    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;

    let holding: Option<(f64, f64, f64)> = tx
        .query_row(
            "SELECT quantity, avg_cost, current_price FROM holdings WHERE id = ?1",
            params![payload.holding_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let Some((old_qty, old_avg, old_price)) = holding else {
        return Err(AppError::NotFound("持仓标的不存在".to_string()));
    };

    let (new_qty, new_avg, new_current_price, total_amount) = match side.as_str() {
        "buy" => {
            let cost = payload.quantity * payload.price + payload.fee;
            let nq = old_qty + payload.quantity;
            let na = if nq > 1e-9 {
                (old_qty * old_avg + cost) / nq
            } else {
                0.0
            };
            let cp = if payload.price > 0.0 { payload.price } else { old_price };
            (nq, na, cp, cost)
        }
        "sell" => {
            if payload.quantity > old_qty + 1e-9 {
                return Err(AppError::BadRequest("卖出数量超过当前持仓数量".to_string()));
            }
            let nq = (old_qty - payload.quantity).max(0.0);
            let na = if nq <= 1e-9 { 0.0 } else { old_avg };
            let net_proceeds = (payload.quantity * payload.price - payload.fee).max(0.0);
            let cp = if payload.price > 0.0 { payload.price } else { old_price };
            (if nq <= 1e-9 { 0.0 } else { nq }, na, cp, net_proceeds)
        }
        _ => {
            let div_amt = if payload.quantity > 0.0 {
                payload.quantity * payload.price - payload.fee
            } else {
                payload.price - payload.fee
            }
            .max(0.0);
            (old_qty, old_avg, old_price, div_amt)
        }
    };

    tx.execute(
        "UPDATE holdings SET quantity = ?1, avg_cost = ?2, current_price = ?3, updated_at = ?4 WHERE id = ?5",
        params![new_qty, new_avg, new_current_price, now, payload.holding_id],
    )?;
    tx.execute(
        "INSERT INTO investment_trades (holding_id, side, quantity, price, fee, total_amount, traded_on, note, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            payload.holding_id,
            side,
            payload.quantity,
            payload.price,
            payload.fee,
            round2(total_amount),
            traded_on,
            payload.note.trim(),
            now
        ],
    )?;
    let id = tx.last_insert_rowid();
    let after = serde_json::json!({ "id": id, "holding_id": payload.holding_id, "side": side, "quantity": payload.quantity, "price": payload.price, "total_amount": round2(total_amount) });
    record_history(&tx, &auth, "investment_trade", id, "holding", payload.holding_id, "create", &format!("投资交易 {side} 总额 {:.2}", round2(total_amount)), None, Some(&after))?;
    tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true, "id": id })))
}

pub async fn delete_trade(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, AppError> {
    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;
    let row: Option<(i64, String, f64, f64)> = tx
        .query_row(
            "SELECT holding_id, side, quantity, total_amount FROM investment_trades WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((holding_id, side, qty, total_amount)) = row else {
        return Err(AppError::NotFound("交易记录不存在".to_string()));
    };

    if side == "buy" || side == "sell" {
        let (cur_qty, cur_avg): (f64, f64) = tx.query_row(
            "SELECT quantity, avg_cost FROM holdings WHERE id = ?1",
            params![holding_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let (reverted_qty, reverted_avg) = if side == "buy" {
            let nq = (cur_qty - qty).max(0.0);
            let na = if nq > 1e-9 {
                ((cur_qty * cur_avg - total_amount) / nq).max(0.0)
            } else {
                0.0
            };
            (if nq <= 1e-9 { 0.0 } else { nq }, na)
        } else {
            (cur_qty + qty, cur_avg)
        };
        tx.execute(
            "UPDATE holdings SET quantity = ?1, avg_cost = ?2, updated_at = ?3 WHERE id = ?4",
            params![reverted_qty, reverted_avg, Utc::now().to_rfc3339(), holding_id],
        )?;
    }

    tx.execute("DELETE FROM investment_trades WHERE id = ?1", params![id])?;
    let before = serde_json::json!({ "id": id, "holding_id": holding_id, "side": side, "quantity": qty, "total_amount": total_amount });
    record_history(&tx, &auth, "investment_trade", id, "holding", holding_id, "delete", &format!("撤销投资交易 #{id} ({side})"), Some(&before), None)?;
    tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn get_targets(
    State(state): State<AppState>,
    _auth: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let mut stmt = db.prepare(
        "SELECT asset_class, target_pct, tolerance_pct, note FROM allocation_targets ORDER BY target_pct DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(AllocationTargetDto {
            asset_class: r.get(0)?,
            target_pct: r.get(1)?,
            tolerance_pct: r.get(2)?,
            note: r.get(3)?,
        })
    })?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(Json(serde_json::json!({ "ok": true, "items": items })))
}

pub async fn update_targets(
    State(state): State<AppState>,
    _auth: AuthSession,
    Json(payload): Json<AllocationTargetsPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    if payload.targets.is_empty() {
        return Err(AppError::BadRequest("至少需要一个资产配置目标".to_string()));
    }
    let sum: f64 = payload.targets.iter().map(|t| t.target_pct).sum();
    if (sum - 100.0).abs() > 0.5 {
        return Err(AppError::BadRequest(format!(
            "各资产目标比例之和应为 100%，当前为 {sum:.2}%"
        )));
    }
    let now = Utc::now().to_rfc3339();
    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;
    for item in &payload.targets {
        let cls = normalize_asset_class(&item.asset_class)?;
        if item.target_pct < 0.0 || item.tolerance_pct < 0.0 {
            return Err(AppError::BadRequest("比例与阈值不能为负".to_string()));
        }
        tx.execute(
            "INSERT INTO allocation_targets (asset_class, target_pct, tolerance_pct, note, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(asset_class) DO UPDATE SET
               target_pct = excluded.target_pct,
               tolerance_pct = excluded.tolerance_pct,
               note = excluded.note,
               updated_at = excluded.updated_at",
            params![cls, item.target_pct, item.tolerance_pct, item.note.trim(), now],
        )?;
    }
    tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn rebalance_plan(
    State(state): State<AppState>,
    _auth: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let holdings = load_holdings_internal(&db)?;
    let (total_cny, items) = compute_rebalance_internal(&db, &holdings)?;
    Ok(Json(serde_json::json!({
        "ok": true,
        "total_market_value_cny": total_cny,
        "items": items
    })))
}

pub async fn invest_summary(
    State(state): State<AppState>,
    _auth: AuthSession,
) -> Result<Json<InvestSummaryResponse>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let holdings = load_holdings_internal(&db)?;
    let (usd_cny, hkd_cny) = load_fx_rates(&db)?;

    let (total_mv, rebalance) = compute_rebalance_internal(&db, &holdings)?;
    let total_cost: f64 = holdings.iter().map(|h| h.cost_basis_cny).sum();
    let pnl = total_mv - total_cost;
    let pnl_pct = if total_cost > 1e-6 {
        (pnl / total_cost) * 100.0
    } else {
        0.0
    };

    let mut div_stmt = db.prepare(
        "SELECT t.total_amount, h.currency
         FROM investment_trades t
         JOIN holdings h ON h.id = t.holding_id
         WHERE t.side = 'dividend'",
    )?;
    let div_rows = div_stmt.query_map([], |r| Ok((r.get::<_, f64>(0)?, r.get::<_, String>(1)?)))?;
    let mut total_dividends_cny = 0.0;
    for row in div_rows {
        let (amt, cur) = row?;
        total_dividends_cny += amt * fx_multiplier(&cur, usd_cny, hkd_cny);
    }

    let mut sorted_mvs: Vec<f64> = holdings.iter().map(|h| h.market_value_cny).collect();
    sorted_mvs.sort_by(|a, b| b.total_cmp(a));
    let top5_sum: f64 = sorted_mvs.into_iter().take(5).sum();
    let top5_pct = if total_mv > 1e-6 {
        (top5_sum / total_mv) * 100.0
    } else {
        0.0
    };

    Ok(Json(InvestSummaryResponse {
        ok: true,
        total_market_value_cny: round2(total_mv),
        total_cost_cny: round2(total_cost),
        unrealized_pnl_cny: round2(pnl),
        unrealized_pnl_pct: round2(pnl_pct),
        total_dividends_cny: round2(total_dividends_cny),
        holdings_count: holdings.len(),
        top5_concentration_pct: round2(top5_pct),
        rebalance,
    }))
}
