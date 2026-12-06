use axum::{
    extract::{Path, State},
    Json,
};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration as StdDuration;

use crate::{
    auth::AuthSession,
    error::AppError,
    routes::{get_setting, projects_history::record_history},
    state::AppState,
};

#[derive(Debug, Serialize, Clone)]
pub struct LlmProfileDto {
    pub id: i64,
    pub name: String,
    pub provider: String,
    pub base_url: String,
    pub api_key_configured: bool,
    pub api_key_hint: String,
    pub model_name: String,
    pub temperature: f64,
    pub is_default: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone)]
pub struct ResolvedLlmConfig {
    pub profile_id: Option<i64>,
    pub profile_name: String,
    pub provider: String,
    pub base_url: String,
    pub api_key: String,
    pub model_name: String,
    pub temperature: f64,
}

#[derive(Debug, Deserialize)]
pub struct LlmProfilePayload {
    pub name: String,
    #[serde(default = "default_provider")]
    pub provider: String,
    pub base_url: String,
    pub api_key: Option<String>,
    pub model_name: String,
    #[serde(default = "default_temp")]
    pub temperature: f64,
    #[serde(default)]
    pub is_default: bool,
}

fn default_provider() -> String {
    "openai_compatible".to_string()
}

fn default_temp() -> f64 {
    0.2
}

pub fn normalize_provider(p: &str) -> Result<&'static str, AppError> {
    match p.trim().to_lowercase().as_str() {
        "" | "openai" | "openai_compatible" => Ok("openai_compatible"),
        "anthropic" | "claude" => Ok("anthropic"),
        "gemini" | "google" => Ok("gemini"),
        _ => Err(AppError::BadRequest(
            "模型协议仅支持 openai_compatible / anthropic / gemini".to_string(),
        )),
    }
}

pub fn mask_api_key(key: &str) -> String {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 8 {
        return "****".to_string();
    }
    let prefix: String = chars.iter().take(4).collect();
    let suffix: String = chars.iter().skip(chars.len() - 4).collect();
    format!("{prefix}****{suffix}")
}

fn map_profile_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<LlmProfileDto> {
    let raw_key: String = r.get(4)?;
    let is_def: i64 = r.get(7)?;
    Ok(LlmProfileDto {
        id: r.get(0)?,
        name: r.get(1)?,
        provider: r.get(2)?,
        base_url: r.get(3)?,
        api_key_configured: !raw_key.trim().is_empty(),
        api_key_hint: mask_api_key(&raw_key),
        model_name: r.get(5)?,
        temperature: r.get(6)?,
        is_default: is_def != 0,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
    })
}

fn sync_legacy_settings_from_profile(
    conn: &Connection,
    base_url: &str,
    api_key: &str,
    model_name: &str,
    now: &str,
) -> Result<(), AppError> {
    for (k, v) in [
        ("ai_base_url", base_url),
        ("ai_api_key", api_key),
        ("ai_model", model_name),
    ] {
        conn.execute(
            "INSERT INTO app_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![k, v, now],
        )?;
    }
    Ok(())
}

pub fn resolve_llm_config(
    conn: &Connection,
    family_id: i64,
    requested_profile_id: Option<i64>,
) -> Result<Option<ResolvedLlmConfig>, AppError> {
    if let Some(pid) = requested_profile_id {
        let row: Option<(i64, String, String, String, String, String, f64)> = conn
            .query_row(
                "SELECT id, name, provider, base_url, api_key, model_name, temperature
                 FROM llm_profiles WHERE id = ?1 AND family_id = ?2",
                params![pid, family_id],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                    ))
                },
            )
            .optional()?;
        let Some((id, name, provider, base_url, api_key, model_name, temperature)) = row else {
            return Err(AppError::NotFound("指定的大模型配置不存在".to_string()));
        };
        return Ok(Some(ResolvedLlmConfig {
            profile_id: Some(id),
            profile_name: name,
            provider,
            base_url,
            api_key,
            model_name,
            temperature,
        }));
    }

    let default_row: Option<(i64, String, String, String, String, String, f64)> = conn
        .query_row(
            "SELECT id, name, provider, base_url, api_key, model_name, temperature
             FROM llm_profiles
             WHERE family_id = ?1
             ORDER BY is_default DESC, id DESC
             LIMIT 1",
            params![family_id],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                ))
            },
        )
        .optional()?;

    if let Some((id, name, provider, base_url, api_key, model_name, temperature)) = default_row {
        return Ok(Some(ResolvedLlmConfig {
            profile_id: Some(id),
            profile_name: name,
            provider,
            base_url,
            api_key,
            model_name,
            temperature,
        }));
    }

    let base_url = get_setting(conn, "ai_base_url", "");
    let api_key = get_setting(conn, "ai_api_key", "");
    let model_name = get_setting(conn, "ai_model", "gpt-4o-mini");
    if !base_url.trim().is_empty() && !api_key.trim().is_empty() {
        return Ok(Some(ResolvedLlmConfig {
            profile_id: None,
            profile_name: "系统默认 AI 配置".to_string(),
            provider: "openai_compatible".to_string(),
            base_url,
            api_key,
            model_name,
            temperature: 0.2,
        }));
    }
    Ok(None)
}

pub async fn list_profiles(
    State(state): State<AppState>,
    auth: AuthSession,
) -> Result<Json<Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let mut stmt = db.prepare(
        "SELECT id, name, provider, base_url, api_key, model_name, temperature, is_default, created_at, updated_at
         FROM llm_profiles
         WHERE family_id = ?1
         ORDER BY is_default DESC, id ASC",
    )?;
    let items = stmt
        .query_map(params![auth.family_id], map_profile_row)?
        .collect::<Result<Vec<_>, _>>()?;
    let active_profile_id = items.iter().find(|p| p.is_default).map(|p| p.id);
    Ok(Json(serde_json::json!({
        "ok": true,
        "items": items,
        "active_profile_id": active_profile_id
    })))
}

pub async fn create_profile(
    State(state): State<AppState>,
    auth: AuthSession,
    Json(payload): Json<LlmProfilePayload>,
) -> Result<Json<Value>, AppError> {
    let name = payload.name.trim();
    let base_url = payload.base_url.trim();
    let model_name = payload.model_name.trim();
    if name.is_empty() || base_url.is_empty() || model_name.is_empty() {
        return Err(AppError::BadRequest(
            "配置名称、Base URL 与模型名称不能为空".to_string(),
        ));
    }
    let provider = normalize_provider(&payload.provider)?;
    let api_key = payload.api_key.unwrap_or_default().trim().to_string();
    let temp = payload.temperature.clamp(0.0, 2.0);
    let now = Utc::now().to_rfc3339();

    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;
    let existing_count: i64 = tx.query_row(
        "SELECT COUNT(*) FROM llm_profiles WHERE family_id = ?1",
        params![auth.family_id],
        |r| r.get(0),
    )?;
    let make_default = payload.is_default || existing_count == 0;
    if make_default {
        tx.execute(
            "UPDATE llm_profiles SET is_default = 0 WHERE family_id = ?1",
            params![auth.family_id],
        )?;
    }

    tx.execute(
        "INSERT INTO llm_profiles
         (family_id, name, provider, base_url, api_key, model_name, temperature, is_default, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
        params![
            auth.family_id,
            name,
            provider,
            base_url,
            api_key,
            model_name,
            temp,
            if make_default { 1 } else { 0 },
            now
        ],
    )?;
    let id = tx.last_insert_rowid();
    if make_default {
        sync_legacy_settings_from_profile(&tx, base_url, &api_key, model_name, &now)?;
    }

    let snap = serde_json::json!({
        "id": id,
        "name": name,
        "provider": provider,
        "base_url": base_url,
        "model_name": model_name,
        "temperature": temp,
        "is_default": make_default,
        "api_key_configured": !api_key.is_empty()
    });
    record_history(
        &tx,
        &auth,
        "llm_profile",
        id,
        "",
        0,
        "create",
        &format!("新增大模型配置「{name}」({provider}: {model_name})"),
        None,
        Some(&snap),
    )?;
    tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true, "id": id, "is_default": make_default })))
}

pub async fn update_profile(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
    Json(payload): Json<LlmProfilePayload>,
) -> Result<Json<Value>, AppError> {
    let name = payload.name.trim();
    let base_url = payload.base_url.trim();
    let model_name = payload.model_name.trim();
    if name.is_empty() || base_url.is_empty() || model_name.is_empty() {
        return Err(AppError::BadRequest(
            "配置名称、Base URL 与模型名称不能为空".to_string(),
        ));
    }
    let provider = normalize_provider(&payload.provider)?;
    let temp = payload.temperature.clamp(0.0, 2.0);
    let now = Utc::now().to_rfc3339();

    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;
    let existing: Option<(i64, String, String, String, String, String, f64, i64)> = tx
        .query_row(
            "SELECT family_id, name, provider, base_url, api_key, model_name, temperature, is_default
             FROM llm_profiles WHERE id = ?1",
            params![id],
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
    let Some((fid, old_name, old_provider, old_base, old_key, old_model, old_temp, old_def)) =
        existing
    else {
        return Err(AppError::NotFound("大模型配置不存在".to_string()));
    };
    if fid != auth.family_id {
        return Err(AppError::Forbidden("无权修改其他家庭的大模型配置".to_string()));
    }

    let final_key = payload
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| old_key.clone());
    let make_default = payload.is_default || old_def != 0;
    if payload.is_default {
        tx.execute(
            "UPDATE llm_profiles SET is_default = 0 WHERE family_id = ?1",
            params![auth.family_id],
        )?;
    }

    tx.execute(
        "UPDATE llm_profiles
         SET name = ?1, provider = ?2, base_url = ?3, api_key = ?4, model_name = ?5,
             temperature = ?6, is_default = ?7, updated_at = ?8
         WHERE id = ?9",
        params![
            name,
            provider,
            base_url,
            final_key,
            model_name,
            temp,
            if make_default { 1 } else { 0 },
            now,
            id
        ],
    )?;

    if make_default {
        sync_legacy_settings_from_profile(&tx, base_url, &final_key, model_name, &now)?;
    }

    let before = serde_json::json!({
        "id": id,
        "name": old_name,
        "provider": old_provider,
        "base_url": old_base,
        "model_name": old_model,
        "temperature": old_temp,
        "is_default": old_def != 0,
        "api_key_configured": !old_key.is_empty()
    });
    let after = serde_json::json!({
        "id": id,
        "name": name,
        "provider": provider,
        "base_url": base_url,
        "model_name": model_name,
        "temperature": temp,
        "is_default": make_default,
        "api_key_configured": !final_key.is_empty()
    });
    record_history(
        &tx,
        &auth,
        "llm_profile",
        id,
        "",
        0,
        "update",
        &format!("更新大模型配置「{name}」({provider}: {model_name})"),
        Some(&before),
        Some(&after),
    )?;
    tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn activate_profile(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
) -> Result<Json<Value>, AppError> {
    let now = Utc::now().to_rfc3339();
    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;
    let row: Option<(i64, String, String, String, String, String)> = tx
        .query_row(
            "SELECT family_id, name, provider, base_url, api_key, model_name
             FROM llm_profiles WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
        )
        .optional()?;
    let Some((fid, name, provider, base_url, api_key, model_name)) = row else {
        return Err(AppError::NotFound("大模型配置不存在".to_string()));
    };
    if fid != auth.family_id {
        return Err(AppError::Forbidden("无权切换其他家庭的大模型配置".to_string()));
    }

    tx.execute(
        "UPDATE llm_profiles SET is_default = 0 WHERE family_id = ?1",
        params![auth.family_id],
    )?;
    tx.execute(
        "UPDATE llm_profiles SET is_default = 1, updated_at = ?1 WHERE id = ?2",
        params![now, id],
    )?;
    sync_legacy_settings_from_profile(&tx, &base_url, &api_key, &model_name, &now)?;

    let snap = serde_json::json!({
        "id": id,
        "name": name,
        "provider": provider,
        "model_name": model_name,
        "is_default": true
    });
    record_history(
        &tx,
        &auth,
        "llm_profile",
        id,
        "",
        0,
        "switch_model",
        &format!("切换默认大模型为「{name}」({provider}: {model_name})"),
        None,
        Some(&snap),
    )?;
    tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true, "active_profile_id": id, "model_name": model_name })))
}

pub async fn delete_profile(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
) -> Result<Json<Value>, AppError> {
    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let tx = db.transaction()?;
    let row: Option<(i64, String, String, i64)> = tx
        .query_row(
            "SELECT family_id, name, model_name, is_default FROM llm_profiles WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((fid, name, model_name, was_default)) = row else {
        return Err(AppError::NotFound("大模型配置不存在".to_string()));
    };
    if fid != auth.family_id {
        return Err(AppError::Forbidden("无权删除其他家庭的大模型配置".to_string()));
    }

    tx.execute("DELETE FROM llm_profiles WHERE id = ?1", params![id])?;
    if was_default != 0 {
        let next: Option<(i64, String, String, String)> = tx
            .query_row(
                "SELECT id, base_url, api_key, model_name FROM llm_profiles WHERE family_id = ?1 ORDER BY id DESC LIMIT 1",
                params![auth.family_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?;
        if let Some((nid, b, k, m)) = next {
            let now = Utc::now().to_rfc3339();
            tx.execute(
                "UPDATE llm_profiles SET is_default = 1 WHERE id = ?1",
                params![nid],
            )?;
            sync_legacy_settings_from_profile(&tx, &b, &k, &m, &now)?;
        }
    }

    let before = serde_json::json!({ "id": id, "name": name, "model_name": model_name });
    record_history(
        &tx,
        &auth,
        "llm_profile",
        id,
        "",
        0,
        "delete",
        &format!("删除大模型配置「{name}」({model_name})"),
        Some(&before),
        None,
    )?;
    tx.commit()?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn test_profile(
    State(state): State<AppState>,
    auth: AuthSession,
    Path(id): Path<i64>,
) -> Result<Json<Value>, AppError> {
    let cfg = {
        let db = state
            .db
            .lock()
            .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
        resolve_llm_config(&db, auth.family_id, Some(id))?.ok_or_else(|| {
            AppError::NotFound("指定的大模型配置不存在".to_string())
        })?
    };
    if cfg.base_url.trim().is_empty() || cfg.api_key.trim().is_empty() {
        return Err(AppError::BadRequest(
            "该模型配置缺少 Base URL 或 API Key，请先补充保存".to_string(),
        ));
    }
    let reply = call_llm_chat(
        &cfg,
        "You are a concise health probe.",
        "Reply with OK",
        Some(32),
    )
    .await?;
    Ok(Json(serde_json::json!({
        "ok": true,
        "id": id,
        "name": cfg.profile_name,
        "provider": cfg.provider,
        "model_name": cfg.model_name,
        "reply": reply.chars().take(80).collect::<String>()
    })))
}

pub async fn call_llm_chat(
    cfg: &ResolvedLlmConfig,
    system_prompt: &str,
    user_prompt: &str,
    max_tokens: Option<u32>,
) -> Result<String, AppError> {
    if cfg.base_url.trim().is_empty() || cfg.api_key.trim().is_empty() {
        return Err(AppError::BadRequest(format!(
            "大模型「{}」缺少 Base URL 或 API Key",
            cfg.profile_name
        )));
    }
    let client = reqwest::Client::builder()
        .timeout(StdDuration::from_secs(35))
        .build()
        .map_err(|e| AppError::Internal(format!("http client init failed: {e}")))?;

    let base = cfg.base_url.trim().trim_end_matches('/');
    let key = cfg.api_key.trim();

    match cfg.provider.as_str() {
        "anthropic" => {
            let endpoint = if base.ends_with("/messages") {
                base.to_string()
            } else if base.ends_with("/v1") {
                format!("{base}/messages")
            } else {
                format!("{base}/v1/messages")
            };
            let body = serde_json::json!({
                "model": cfg.model_name,
                "max_tokens": max_tokens.unwrap_or(2048),
                "temperature": cfg.temperature,
                "system": system_prompt,
                "messages": [{ "role": "user", "content": user_prompt }]
            });
            let resp = client
                .post(&endpoint)
                .header("x-api-key", key)
                .header("anthropic-version", "2023-06-01")
                .json(&body)
                .send()
                .await
                .map_err(|e| AppError::BadRequest(format!("调用 Anthropic 接口失败: {e}")))?;
            let status = resp.status();
            let val: Value = resp
                .json()
                .await
                .map_err(|e| AppError::BadRequest(format!("解析 Anthropic 响应失败: {e}")))?;
            if !status.is_success() {
                return Err(AppError::BadRequest(format!(
                    "Anthropic 服务返回 {status}: {val}"
                )));
            }
            val["content"][0]["text"]
                .as_str()
                .map(|s| s.to_string())
                .ok_or_else(|| {
                    AppError::BadRequest("Anthropic 响应缺少 content[0].text".to_string())
                })
        }
        "gemini" => {
            let endpoint = if base.contains(":generateContent") {
                format!("{base}?key={key}")
            } else {
                format!(
                    "{base}/models/{}:generateContent?key={key}",
                    cfg.model_name.trim()
                )
            };
            let mut gen_cfg = serde_json::json!({ "temperature": cfg.temperature });
            if let Some(mt) = max_tokens {
                gen_cfg["maxOutputTokens"] = serde_json::json!(mt);
            }
            let body = serde_json::json!({
                "systemInstruction": { "parts": [{ "text": system_prompt }] },
                "contents": [{ "role": "user", "parts": [{ "text": user_prompt }] }],
                "generationConfig": gen_cfg
            });
            let resp = client
                .post(&endpoint)
                .json(&body)
                .send()
                .await
                .map_err(|e| AppError::BadRequest(format!("调用 Gemini 接口失败: {e}")))?;
            let status = resp.status();
            let val: Value = resp
                .json()
                .await
                .map_err(|e| AppError::BadRequest(format!("解析 Gemini 响应失败: {e}")))?;
            if !status.is_success() {
                return Err(AppError::BadRequest(format!(
                    "Gemini 服务返回 {status}: {val}"
                )));
            }
            val["candidates"][0]["content"]["parts"][0]["text"]
                .as_str()
                .map(|s| s.to_string())
                .ok_or_else(|| {
                    AppError::BadRequest(
                        "Gemini 响应缺少 candidates[0].content.parts[0].text".to_string(),
                    )
                })
        }
        _ => {
            let endpoint = if base.ends_with("/chat/completions") {
                base.to_string()
            } else {
                format!("{base}/chat/completions")
            };
            let mut body = serde_json::json!({
                "model": cfg.model_name,
                "temperature": cfg.temperature,
                "messages": [
                    { "role": "system", "content": system_prompt },
                    { "role": "user", "content": user_prompt }
                ]
            });
            if let Some(mt) = max_tokens {
                body["max_tokens"] = serde_json::json!(mt);
            }
            let resp = client
                .post(&endpoint)
                .bearer_auth(key)
                .json(&body)
                .send()
                .await
                .map_err(|e| AppError::BadRequest(format!("调用 AI 接口失败: {e}")))?;
            let status = resp.status();
            let val: Value = resp
                .json()
                .await
                .map_err(|e| AppError::BadRequest(format!("解析 AI 响应失败: {e}")))?;
            if !status.is_success() {
                return Err(AppError::BadRequest(format!(
                    "AI 服务返回错误 ({status}): {val}"
                )));
            }
            val["choices"][0]["message"]["content"]
                .as_str()
                .map(|s| s.to_string())
                .ok_or_else(|| {
                    AppError::BadRequest(
                        "AI 响应中缺少 choices[0].message.content".to_string(),
                    )
                })
        }
    }
}
