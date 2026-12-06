pub mod decisions_resources;
pub mod disputes;
pub mod finance;
pub mod invest;
pub mod llm;
pub mod projects_history;
pub mod system;

use rusqlite::{params, Connection};
use std::collections::HashMap;

use crate::error::AppError;

pub fn load_fx_rates(conn: &Connection) -> Result<(f64, f64), AppError> {
    let mut stmt = conn.prepare(
        "SELECT key, value FROM app_settings WHERE key IN ('fx_usd_cny', 'fx_hkd_cny')",
    )?;
    let mut map = HashMap::new();
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    for row in rows {
        let (k, v) = row?;
        map.insert(k, v);
    }
    let usd = map
        .get("fx_usd_cny")
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|v| *v > 0.0)
        .unwrap_or(7.20);
    let hkd = map
        .get("fx_hkd_cny")
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|v| *v > 0.0)
        .unwrap_or(0.92);
    Ok((usd, hkd))
}

pub fn fx_multiplier(currency: &str, usd_cny: f64, hkd_cny: f64) -> f64 {
    match currency.trim().to_uppercase().as_str() {
        "USD" => usd_cny,
        "HKD" => hkd_cny,
        _ => 1.0,
    }
}

pub fn get_setting(conn: &Connection, key: &str, default: &str) -> String {
    conn.query_row(
        "SELECT value FROM app_settings WHERE key = ?1",
        params![key],
        |r| r.get(0),
    )
    .unwrap_or_else(|_| default.to_string())
}
