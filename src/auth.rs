use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    async_trait,
    extract::{FromRequestParts, Path, State},
    http::{
        header::{AUTHORIZATION, COOKIE, SET_COOKIE, USER_AGENT},
        request::Parts,
        HeaderMap, HeaderValue,
    },
    response::{IntoResponse, Response},
    Json,
};
use chrono::{Duration, Utc};
use rand::rngs::OsRng;
use rand::RngCore;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    error::AppError,
    routes::projects_history::record_history,
    state::{AppState, APP_VERSION},
};

const SESSION_COOKIE_NAME: &str = "homeos_session";
const SESSION_DAYS: i64 = 30;
const RATE_LIMIT_WINDOW_SECS: i64 = 300;
const RATE_LIMIT_MAX_ATTEMPTS: usize = 10;

#[derive(Debug, Clone)]
pub struct AuthSession {
    pub user_id: i64,
    pub family_id: i64,
    pub username: String,
    pub display_name: String,
    pub gender: String,
    pub avatar: String,
    pub party_side: String,
    pub is_admin: bool,
    pub token_hash: String,
}

#[async_trait]
impl FromRequestParts<AppState> for AuthSession {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = extract_token(&parts.headers)
            .ok_or_else(|| AppError::Unauthorized("未登录或会话凭证缺失".to_string()))?;
        let token_hash = hash_token(&token);
        let db = state
            .db
            .lock()
            .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
        verify_session(&db, &token_hash)
    }
}

fn verify_session(conn: &Connection, token_hash: &str) -> Result<AuthSession, AppError> {
    let row: Option<(i64, i64, String, String, String, String, String, i64, String)> = conn
        .query_row(
            "SELECT u.id, u.family_id, u.username, u.display_name, u.gender, u.avatar, u.party_side, u.is_admin, s.expires_at
             FROM sessions s
             JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = ?1",
            params![token_hash],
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
                ))
            },
        )
        .optional()?;

    let Some((
        user_id,
        family_id,
        username,
        display_name,
        gender,
        raw_avatar,
        party_side,
        is_admin,
        expires_at,
    )) = row
    else {
        return Err(AppError::Unauthorized("会话无效或已退出".to_string()));
    };

    let parsed = chrono::DateTime::parse_from_rfc3339(&expires_at)
        .map_err(|_| AppError::Unauthorized("会话时间戳无效".to_string()))?;
    if parsed.with_timezone(&Utc) <= Utc::now() {
        let _ = conn.execute(
            "DELETE FROM sessions WHERE token_hash = ?1",
            params![token_hash],
        );
        return Err(AppError::Unauthorized("会话已过期，请重新登录".to_string()));
    }

    let avatar = effective_avatar(&raw_avatar, &gender);
    Ok(AuthSession {
        user_id,
        family_id,
        username,
        display_name,
        gender,
        avatar,
        party_side,
        is_admin: is_admin != 0,
        token_hash: token_hash.to_string(),
    })
}

pub fn extract_token(headers: &HeaderMap) -> Option<String> {
    if let Some(auth) = headers.get(AUTHORIZATION).and_then(|v| v.to_str().ok()) {
        if let Some(bearer) = auth
            .strip_prefix("Bearer ")
            .or_else(|| auth.strip_prefix("bearer "))
        {
            let trimmed = bearer.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    if let Some(cookie_hdr) = headers.get(COOKIE).and_then(|v| v.to_str().ok()) {
        for part in cookie_hdr.split(';') {
            let kv = part.trim();
            if let Some(val) = kv.strip_prefix(&format!("{SESSION_COOKIE_NAME}=")) {
                let trimmed = val.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
    }
    None
}

pub fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

fn generate_raw_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn generate_invite_code() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut bytes = [0u8; 6];
    OsRng.fill_bytes(&mut bytes);
    let suffix: String = bytes
        .iter()
        .map(|b| ALPHABET[(*b as usize) % ALPHABET.len()] as char)
        .collect();
    format!("HOME-{suffix}")
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("password hashing failed: {e}")))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn normalize_party_side(side: Option<&str>, default_side: &str) -> Result<String, AppError> {
    let s = side
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or(default_side);
    match s {
        "side_a" | "side_b" | "member" => Ok(s.to_string()),
        _ => Err(AppError::BadRequest(
            "成员角色必须是 side_a、side_b 或 member".to_string(),
        )),
    }
}

pub fn normalize_gender(input: Option<&str>) -> Result<String, AppError> {
    let s = input
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or("unspecified")
        .to_lowercase();
    match s.as_str() {
        "male" | "female" | "other" | "unspecified" => Ok(s),
        _ => Err(AppError::BadRequest(
            "性别仅支持 male / female / other / unspecified".to_string(),
        )),
    }
}

pub fn default_avatar_for_gender(gender: &str) -> &'static str {
    match gender {
        "male" => "preset:m_gentleman",
        "female" => "preset:f_elegant",
        _ => "preset:n_star",
    }
}

pub fn effective_avatar(raw: &str, gender: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        default_avatar_for_gender(gender).to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn normalize_avatar(input: Option<&str>, gender: &str) -> Result<String, AppError> {
    let Some(raw) = input.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(default_avatar_for_gender(gender).to_string());
    };
    if let Some(pid) = raw.strip_prefix("preset:") {
        if !pid.is_empty()
            && pid.len() <= 36
            && pid
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Ok(raw.to_string());
        }
        return Err(AppError::BadRequest("无效的预设头像编号".to_string()));
    }
    let allowed_img = raw.starts_with("data:image/jpeg;base64,")
        || raw.starts_with("data:image/jpg;base64,")
        || raw.starts_with("data:image/png;base64,")
        || raw.starts_with("data:image/webp;base64,");
    if allowed_img {
        if raw.len() > 200_000 {
            return Err(AppError::BadRequest(
                "上传的头像图片过大，请控制在 150KB 以内".to_string(),
            ));
        }
        return Ok(raw.to_string());
    }
    Err(AppError::BadRequest(
        "头像仅支持系统预设（preset:*）或 JPEG/PNG/WebP 图片".to_string(),
    ))
}

fn history_avatar_label(avatar: &str) -> String {
    if avatar.starts_with("data:image/") {
        "[custom_photo]".to_string()
    } else {
        avatar.to_string()
    }
}

pub fn seed_admin_from_env(state: &AppState) -> anyhow::Result<()> {
    let Ok(user) = std::env::var("HOMEOS_INIT_ADMIN_USER") else {
        return Ok(());
    };
    let Ok(pass) = std::env::var("HOMEOS_INIT_ADMIN_PASSWORD") else {
        return Ok(());
    };
    let user = user.trim();
    if user.is_empty() || pass.len() < 6 {
        return Ok(());
    }
    let mut db = state
        .db
        .lock()
        .map_err(|_| anyhow::anyhow!("db lock poisoned"))?;
    let count: i64 = db.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))?;
    if count == 0 {
        let pw_hash = hash_password(&pass).map_err(|e| anyhow::anyhow!(e.to_string()))?;
        let now = Utc::now().to_rfc3339();
        let invite = generate_invite_code();
        let tx = db.transaction()?;
        tx.execute(
            "INSERT INTO families (name, invite_code, created_at) VALUES (?1, ?2, ?3)",
            params!["家庭财富与决策中心", invite, now],
        )?;
        let family_id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO users (family_id, username, display_name, party_side, is_admin, password_hash, created_at, updated_at)
             VALUES (?1, ?2, ?3, 'side_a', 1, ?4, ?5, ?5)",
            params![family_id, user, user, pw_hash, now],
        )?;
        tx.commit()?;
        state.push_log(format!("seeded initial admin account '{user}' from environment"));
    }
    Ok(())
}

#[derive(Serialize)]
pub struct AuthStatusResponse {
    pub ok: bool,
    pub initialized: bool,
    pub authenticated: bool,
    pub user_id: Option<i64>,
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub gender: Option<String>,
    pub avatar: Option<String>,
    pub party_side: Option<String>,
    pub is_admin: bool,
    pub family_id: Option<i64>,
    pub family_name: String,
    pub version: &'static str,
}

#[derive(Deserialize)]
pub struct SetupPayload {
    pub username: String,
    pub password: String,
    pub display_name: Option<String>,
    pub family_name: Option<String>,
    pub gender: Option<String>,
    pub avatar: Option<String>,
}

#[derive(Deserialize)]
pub struct JoinFamilyPayload {
    pub invite_code: String,
    pub username: String,
    pub password: String,
    pub display_name: Option<String>,
    pub party_side: Option<String>,
    pub gender: Option<String>,
    pub avatar: Option<String>,
}

#[derive(Deserialize)]
pub struct LoginPayload {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct CreateMemberPayload {
    pub username: String,
    pub password: String,
    pub display_name: Option<String>,
    pub party_side: Option<String>,
    pub gender: Option<String>,
    pub avatar: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateProfilePayload {
    pub display_name: Option<String>,
    pub gender: Option<String>,
    pub avatar: Option<String>,
    pub party_side: Option<String>,
}

#[derive(Deserialize)]
pub struct ChangePasswordPayload {
    pub old_password: String,
    pub new_password: String,
}

#[derive(Serialize)]
pub struct AuthSuccessBody {
    pub ok: bool,
    pub user_id: i64,
    pub username: String,
    pub display_name: String,
    pub gender: String,
    pub avatar: String,
    pub party_side: String,
    pub is_admin: bool,
    pub family_id: i64,
    pub family_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invite_code: Option<String>,
    pub token: String,
}

#[derive(Serialize)]
pub struct FamilyMemberDto {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub gender: String,
    pub avatar: String,
    pub party_side: String,
    pub is_admin: bool,
    pub created_at: String,
}

fn build_session_cookie(token: &str, secure: bool, max_age_secs: i64) -> String {
    let mut cookie = format!(
        "{SESSION_COOKIE_NAME}={token}; HttpOnly; SameSite=Lax; Path=/; Max-Age={max_age_secs}"
    );
    if secure {
        cookie.push_str("; Secure");
    }
    cookie
}

fn respond_with_cookie(body: AuthSuccessBody, cookie_val: String) -> Response {
    let mut resp = Json(body).into_response();
    if let Ok(hdr) = HeaderValue::from_str(&cookie_val) {
        resp.headers_mut().insert(SET_COOKIE, hdr);
    }
    resp
}

fn create_session_row(
    conn: &Connection,
    user_id: i64,
    user_agent: &str,
) -> Result<String, AppError> {
    let raw = generate_raw_token();
    let hashed = hash_token(&raw);
    let now = Utc::now();
    let expires = (now + Duration::days(SESSION_DAYS)).to_rfc3339();
    conn.execute(
        "INSERT INTO sessions (token_hash, user_id, expires_at, created_at, user_agent)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![hashed, user_id, expires, now.to_rfc3339(), user_agent],
    )?;
    Ok(raw)
}

fn client_rate_key(headers: &HeaderMap) -> String {
    if let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        if let Some(first) = xff.split(',').next() {
            let trimmed = first.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    if let Some(real_ip) = headers.get("x-real-ip").and_then(|v| v.to_str().ok()) {
        let trimmed = real_ip.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    "default-client".to_string()
}

fn check_rate_limit(state: &AppState, key: &str) -> Result<(), AppError> {
    let now = Utc::now();
    let cutoff = now - Duration::seconds(RATE_LIMIT_WINDOW_SECS);
    let guard = state
        .rate_limiter
        .lock()
        .map_err(|_| AppError::Internal("rate limiter poisoned".to_string()))?;
    if let Some(attempts) = guard.get(key) {
        let recent = attempts.iter().filter(|ts| **ts > cutoff).count();
        if recent >= RATE_LIMIT_MAX_ATTEMPTS {
            return Err(AppError::TooManyRequests(
                "尝试过于频繁，请 5 分钟后再试".to_string(),
            ));
        }
    }
    Ok(())
}

fn record_failed_attempt(state: &AppState, key: &str) {
    let now = Utc::now();
    let cutoff = now - Duration::seconds(RATE_LIMIT_WINDOW_SECS);
    if let Ok(mut guard) = state.rate_limiter.lock() {
        let entry = guard.entry(key.to_string()).or_default();
        entry.retain(|ts| *ts > cutoff);
        entry.push(now);
    }
}

fn clear_failed_attempts(state: &AppState, key: &str) {
    if let Ok(mut guard) = state.rate_limiter.lock() {
        guard.remove(key);
    }
}

pub async fn auth_status(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<AuthStatusResponse>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let user_count: i64 = db.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))?;
    let initialized = user_count > 0;
    let mut family_name: String = db
        .query_row(
            "SELECT value FROM app_settings WHERE key = 'family_name'",
            [],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| "家庭财富与决策中心".to_string());

    let mut authenticated = false;
    let mut user_id = None;
    let mut username = None;
    let mut display_name = None;
    let mut gender = None;
    let mut avatar = None;
    let mut party_side = None;
    let mut is_admin = false;
    let mut family_id = None;

    if let Some(raw) = extract_token(&headers) {
        if let Ok(session) = verify_session(&db, &hash_token(&raw)) {
            authenticated = true;
            user_id = Some(session.user_id);
            username = Some(session.username);
            display_name = Some(session.display_name);
            gender = Some(session.gender);
            avatar = Some(session.avatar);
            party_side = Some(session.party_side);
            is_admin = session.is_admin;
            family_id = Some(session.family_id);
            if let Ok(fname) = db.query_row(
                "SELECT name FROM families WHERE id = ?1",
                params![session.family_id],
                |r| r.get::<_, String>(0),
            ) {
                family_name = fname;
            }
        }
    }

    Ok(Json(AuthStatusResponse {
        ok: true,
        initialized,
        authenticated,
        user_id,
        username,
        display_name,
        gender,
        avatar,
        party_side,
        is_admin,
        family_id,
        family_name,
        version: APP_VERSION,
    }))
}

pub async fn auth_setup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<SetupPayload>,
) -> Result<Response, AppError> {
    let username = payload.username.trim();
    if username.len() < 2 || username.len() > 32 {
        return Err(AppError::BadRequest(
            "管理员用户名长度需在 2~32 个字符之间".to_string(),
        ));
    }
    if payload.password.len() < 6 {
        return Err(AppError::BadRequest("密码长度至少需要 6 位".to_string()));
    }
    let display_name = payload
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(username)
        .to_string();
    let family_name = payload
        .family_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("家庭财富与决策中心")
        .to_string();

    let gender = normalize_gender(payload.gender.as_deref())?;
    let avatar = normalize_avatar(payload.avatar.as_deref(), &gender)?;

    let ua = headers
        .get(USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let pw_hash = hash_password(&payload.password)?;
    let now = Utc::now().to_rfc3339();
    let invite_code = generate_invite_code();

    let (user_id, family_id, raw_token) = {
        let mut db = state
            .db
            .lock()
            .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
        let tx = db.transaction()?;
        let count: i64 = tx.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))?;
        if count > 0 {
            return Err(AppError::Conflict(
                "系统已初始化，请直接登录或使用家庭邀请码加入".to_string(),
            ));
        }
        tx.execute(
            "INSERT INTO families (name, invite_code, created_at) VALUES (?1, ?2, ?3)",
            params![family_name, invite_code, now],
        )?;
        let fid = tx.last_insert_rowid();
        tx.execute(
            "INSERT OR REPLACE INTO app_settings (key, value, updated_at) VALUES ('family_name', ?1, ?2)",
            params![family_name, now],
        )?;
        tx.execute(
            "INSERT INTO users (family_id, username, display_name, gender, avatar, party_side, is_admin, password_hash, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 'side_a', 1, ?6, ?7, ?7)",
            params![fid, username, display_name, gender, avatar, pw_hash, now],
        )?;
        let user_id = tx.last_insert_rowid();
        let token = create_session_row(&tx, user_id, &ua)?;
        tx.commit()?;
        (user_id, fid, token)
    };

    state.push_log(format!("family & admin initialized: username={username}"));
    let cookie = build_session_cookie(&raw_token, state.cookie_secure, SESSION_DAYS * 86400);
    Ok(respond_with_cookie(
        AuthSuccessBody {
            ok: true,
            user_id,
            username: username.to_string(),
            display_name,
            gender,
            avatar,
            party_side: "side_a".to_string(),
            is_admin: true,
            family_id,
            family_name,
            invite_code: Some(invite_code),
            token: raw_token,
        },
        cookie,
    ))
}

pub async fn auth_join(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<JoinFamilyPayload>,
) -> Result<Response, AppError> {
    let rate_key = client_rate_key(&headers);
    check_rate_limit(&state, &rate_key)?;

    let invite = payload.invite_code.trim().to_uppercase();
    let username = payload.username.trim();
    if invite.is_empty() {
        return Err(AppError::BadRequest("请输入家庭邀请码".to_string()));
    }
    if username.len() < 2 || username.len() > 32 {
        return Err(AppError::BadRequest("用户名长度需在 2~32 个字符之间".to_string()));
    }
    if payload.password.len() < 6 {
        return Err(AppError::BadRequest("密码长度至少需要 6 位".to_string()));
    }
    let party_side = normalize_party_side(payload.party_side.as_deref(), "side_b")?;
    let display_name = payload
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(username)
        .to_string();

    let gender = normalize_gender(payload.gender.as_deref())?;
    let avatar = normalize_avatar(payload.avatar.as_deref(), &gender)?;

    let ua = headers
        .get(USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let pw_hash = hash_password(&payload.password)?;
    let now = Utc::now().to_rfc3339();

    let (user_id, family_id, family_name, raw_token) = {
        let mut db = state
            .db
            .lock()
            .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
        let tx = db.transaction()?;
        let fam: Option<(i64, String)> = tx
            .query_row(
                "SELECT id, name FROM families WHERE invite_code = ?1",
                params![invite],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((fid, fname)) = fam else {
            record_failed_attempt(&state, &rate_key);
            return Err(AppError::Forbidden("家庭邀请码无效".to_string()));
        };

        let exists: i64 = tx.query_row(
            "SELECT COUNT(*) FROM users WHERE username = ?1",
            params![username],
            |r| r.get(0),
        )?;
        if exists > 0 {
            return Err(AppError::Conflict("该账号名已被占用，请换一个用户名".to_string()));
        }

        tx.execute(
            "INSERT INTO users (family_id, username, display_name, gender, avatar, party_side, is_admin, password_hash, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7, ?8, ?8)",
            params![fid, username, display_name, gender, avatar, party_side, pw_hash, now],
        )?;
        let uid = tx.last_insert_rowid();
        let token = create_session_row(&tx, uid, &ua)?;
        tx.commit()?;
        (uid, fid, fname, token)
    };

    clear_failed_attempts(&state, &rate_key);
    state.push_log(format!("member '{username}' ({party_side}) joined family_id={family_id}"));
    let cookie = build_session_cookie(&raw_token, state.cookie_secure, SESSION_DAYS * 86400);
    Ok(respond_with_cookie(
        AuthSuccessBody {
            ok: true,
            user_id,
            username: username.to_string(),
            display_name,
            gender,
            avatar,
            party_side,
            is_admin: false,
            family_id,
            family_name,
            invite_code: None,
            token: raw_token,
        },
        cookie,
    ))
}

pub async fn auth_login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<LoginPayload>,
) -> Result<Response, AppError> {
    let rate_key = client_rate_key(&headers);
    check_rate_limit(&state, &rate_key)?;

    let username = payload.username.trim();
    if username.is_empty() || payload.password.is_empty() {
        return Err(AppError::BadRequest("请输入用户名和密码".to_string()));
    }

    let ua = headers
        .get(USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let (user_id, family_id, family_name, stored_username, display_name, gender, raw_avatar, party_side, is_admin, stored_hash) = {
        let db = state
            .db
            .lock()
            .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
        let user_row: Option<(i64, i64, String, String, String, String, String, String, i64, String)> = db
            .query_row(
                "SELECT u.id, u.family_id, f.name, u.username, u.display_name, u.gender, u.avatar, u.party_side, u.is_admin, u.password_hash
                 FROM users u
                 JOIN families f ON f.id = u.family_id
                 WHERE u.username = ?1",
                params![username],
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
                    ))
                },
            )
            .optional()?;
        match user_row {
            Some(row) => row,
            None => {
                record_failed_attempt(&state, &rate_key);
                state.push_log(format!("failed login attempt (unknown user) from {rate_key}"));
                return Err(AppError::Unauthorized("用户名或密码错误".to_string()));
            }
        }
    };

    if !verify_password(&payload.password, &stored_hash) {
        record_failed_attempt(&state, &rate_key);
        state.push_log(format!(
            "failed login attempt for '{stored_username}' from {rate_key}"
        ));
        return Err(AppError::Unauthorized("用户名或密码错误".to_string()));
    }

    clear_failed_attempts(&state, &rate_key);
    let raw_token = {
        let db = state
            .db
            .lock()
            .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
        create_session_row(&db, user_id, &ua)?
    };
    let avatar = effective_avatar(&raw_avatar, &gender);

    state.push_log(format!("user '{stored_username}' signed in from {rate_key}"));
    let cookie = build_session_cookie(&raw_token, state.cookie_secure, SESSION_DAYS * 86400);
    Ok(respond_with_cookie(
        AuthSuccessBody {
            ok: true,
            user_id,
            username: stored_username,
            display_name,
            gender,
            avatar,
            party_side,
            is_admin: is_admin != 0,
            family_id,
            family_name,
            invite_code: None,
            token: raw_token,
        },
        cookie,
    ))
}

pub async fn auth_logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if let Some(raw) = extract_token(&headers) {
        let hashed = hash_token(&raw);
        if let Ok(db) = state.db.lock() {
            let _ = db.execute("DELETE FROM sessions WHERE token_hash = ?1", params![hashed]);
        }
    }
    let cookie = build_session_cookie("", state.cookie_secure, 0);
    let mut resp = Json(serde_json::json!({ "ok": true })).into_response();
    if let Ok(hdr) = HeaderValue::from_str(&cookie) {
        resp.headers_mut().insert(SET_COOKIE, hdr);
    }
    Ok(resp)
}

pub async fn auth_change_password(
    State(state): State<AppState>,
    session: AuthSession,
    headers: HeaderMap,
    Json(payload): Json<ChangePasswordPayload>,
) -> Result<Response, AppError> {
    if payload.new_password.len() < 6 {
        return Err(AppError::BadRequest("新密码长度至少需要 6 位".to_string()));
    }
    let ua = headers
        .get(USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let new_hash = hash_password(&payload.new_password)?;
    let now = Utc::now().to_rfc3339();

    let (family_name, raw_token) = {
        let mut db = state
            .db
            .lock()
            .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
        let current_hash: String = db.query_row(
            "SELECT password_hash FROM users WHERE id = ?1",
            params![session.user_id],
            |r| r.get(0),
        )?;
        if !verify_password(&payload.old_password, &current_hash) {
            return Err(AppError::Unauthorized("原密码验证失败".to_string()));
        }
        let fname: String = db.query_row(
            "SELECT name FROM families WHERE id = ?1",
            params![session.family_id],
            |r| r.get(0),
        )?;
        let tx = db.transaction()?;
        tx.execute(
            "UPDATE users SET password_hash = ?1, updated_at = ?2 WHERE id = ?3",
            params![new_hash, now, session.user_id],
        )?;
        tx.execute(
            "DELETE FROM sessions WHERE user_id = ?1",
            params![session.user_id],
        )?;
        let token = create_session_row(&tx, session.user_id, &ua)?;
        tx.commit()?;
        (fname, token)
    };

    state.push_log(format!("user '{}' changed password", session.username));
    let cookie = build_session_cookie(&raw_token, state.cookie_secure, SESSION_DAYS * 86400);
    Ok(respond_with_cookie(
        AuthSuccessBody {
            ok: true,
            user_id: session.user_id,
            username: session.username,
            display_name: session.display_name,
            gender: session.gender,
            avatar: session.avatar,
            party_side: session.party_side,
            is_admin: session.is_admin,
            family_id: session.family_id,
            family_name,
            invite_code: None,
            token: raw_token,
        },
        cookie,
    ))
}

pub async fn list_family_members(
    State(state): State<AppState>,
    session: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let (family_name, invite_code): (String, String) = db.query_row(
        "SELECT name, invite_code FROM families WHERE id = ?1",
        params![session.family_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let mut stmt = db.prepare(
        "SELECT id, username, display_name, gender, avatar, party_side, is_admin, created_at
         FROM users WHERE family_id = ?1 ORDER BY is_admin DESC, id ASC",
    )?;
    let members = stmt
        .query_map(params![session.family_id], |r| {
            let gender: String = r.get(3)?;
            let raw_av: String = r.get(4)?;
            Ok(FamilyMemberDto {
                id: r.get(0)?,
                username: r.get(1)?,
                display_name: r.get(2)?,
                avatar: effective_avatar(&raw_av, &gender),
                gender,
                party_side: r.get(5)?,
                is_admin: r.get::<_, i64>(6)? != 0,
                created_at: r.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "family_id": session.family_id,
        "family_name": family_name,
        "invite_code": if session.is_admin { Some(invite_code) } else { None },
        "members": members
    })))
}

pub async fn create_family_member(
    State(state): State<AppState>,
    session: AuthSession,
    Json(payload): Json<CreateMemberPayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    if !session.is_admin {
        return Err(AppError::Forbidden("仅家庭管理员可直接创建成员账号".to_string()));
    }
    let username = payload.username.trim();
    if username.len() < 2 || username.len() > 32 {
        return Err(AppError::BadRequest("用户名长度需在 2~32 个字符之间".to_string()));
    }
    if payload.password.len() < 6 {
        return Err(AppError::BadRequest("密码长度至少需要 6 位".to_string()));
    }
    let party_side = normalize_party_side(payload.party_side.as_deref(), "side_b")?;
    let gender = normalize_gender(payload.gender.as_deref())?;
    let avatar = normalize_avatar(payload.avatar.as_deref(), &gender)?;
    let display_name = payload
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(username)
        .to_string();
    let pw_hash = hash_password(&payload.password)?;
    let now = Utc::now().to_rfc3339();

    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let exists: i64 = db.query_row(
        "SELECT COUNT(*) FROM users WHERE username = ?1",
        params![username],
        |r| r.get(0),
    )?;
    if exists > 0 {
        return Err(AppError::Conflict("该用户名已存在".to_string()));
    }
    db.execute(
        "INSERT INTO users (family_id, username, display_name, gender, avatar, party_side, is_admin, password_hash, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7, ?8, ?8)",
        params![
            session.family_id,
            username,
            display_name,
            gender,
            avatar,
            party_side,
            pw_hash,
            now
        ],
    )?;
    let id = db.last_insert_rowid();
    state.push_log(format!(
        "admin '{}' created family member '{}' ({party_side}, {gender})",
        session.username, username
    ));
    Ok(Json(serde_json::json!({ "ok": true, "id": id })))
}

fn update_user_profile_inner(
    conn: &mut Connection,
    session: &AuthSession,
    target_user_id: i64,
    payload: UpdateProfilePayload,
) -> Result<serde_json::Value, AppError> {
    let tx = conn.transaction()?;
    let row: Option<(i64, String, String, String, String, String, i64)> = tx
        .query_row(
            "SELECT family_id, username, display_name, gender, avatar, party_side, is_admin
             FROM users WHERE id = ?1",
            params![target_user_id],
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
    let Some((fid, username, old_disp, old_gender, old_avatar, old_side, is_admin)) = row else {
        return Err(AppError::NotFound("成员账号不存在".to_string()));
    };
    if fid != session.family_id {
        return Err(AppError::Forbidden("无权修改其他家庭的成员资料".to_string()));
    }
    if target_user_id != session.user_id && !session.is_admin {
        return Err(AppError::Forbidden("仅管理员或本人可修改该成员资料".to_string()));
    }

    let display_name = payload
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&old_disp)
        .to_string();
    let gender = if payload.gender.is_some() {
        normalize_gender(payload.gender.as_deref())?
    } else {
        old_gender.clone()
    };
    let avatar = match payload.avatar.as_deref() {
        Some(raw) => normalize_avatar(Some(raw), &gender)?,
        None => effective_avatar(&old_avatar, &gender),
    };
    let party_side = if payload.party_side.is_some() {
        normalize_party_side(payload.party_side.as_deref(), &old_side)?
    } else {
        old_side.clone()
    };

    let now = Utc::now().to_rfc3339();
    tx.execute(
        "UPDATE users
         SET display_name = ?1, gender = ?2, avatar = ?3, party_side = ?4, updated_at = ?5
         WHERE id = ?6",
        params![display_name, gender, avatar, party_side, now, target_user_id],
    )?;

    let before = serde_json::json!({
        "display_name": old_disp,
        "gender": old_gender,
        "avatar": history_avatar_label(&effective_avatar(&old_avatar, &old_gender)),
        "party_side": old_side
    });
    let after = serde_json::json!({
        "display_name": display_name,
        "gender": gender,
        "avatar": history_avatar_label(&avatar),
        "party_side": party_side
    });
    record_history(
        &tx,
        session,
        "user_profile",
        target_user_id,
        "",
        0,
        "update_profile",
        &format!("更新成员「{display_name}」性别与头像资料 ({gender})"),
        Some(&before),
        Some(&after),
    )?;
    tx.commit()?;

    Ok(serde_json::json!({
        "id": target_user_id,
        "username": username,
        "display_name": display_name,
        "gender": gender,
        "avatar": avatar,
        "party_side": party_side,
        "is_admin": is_admin != 0
    }))
}

pub async fn update_my_profile(
    State(state): State<AppState>,
    session: AuthSession,
    Json(payload): Json<UpdateProfilePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let user = update_user_profile_inner(&mut db, &session, session.user_id, payload)?;
    state.push_log(format!("user '{}' updated profile/avatar", session.username));
    Ok(Json(serde_json::json!({ "ok": true, "user": user })))
}

pub async fn update_family_member(
    State(state): State<AppState>,
    session: AuthSession,
    Path(member_id): Path<i64>,
    Json(payload): Json<UpdateProfilePayload>,
) -> Result<Json<serde_json::Value>, AppError> {
    let mut db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    let user = update_user_profile_inner(&mut db, &session, member_id, payload)?;
    state.push_log(format!(
        "user '{}' updated family member id={member_id}",
        session.username
    ));
    Ok(Json(serde_json::json!({ "ok": true, "user": user })))
}

pub async fn rotate_invite_code(
    State(state): State<AppState>,
    session: AuthSession,
) -> Result<Json<serde_json::Value>, AppError> {
    if !session.is_admin {
        return Err(AppError::Forbidden("仅家庭管理员可刷新邀请码".to_string()));
    }
    let new_code = generate_invite_code();
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("db lock poisoned".to_string()))?;
    db.execute(
        "UPDATE families SET invite_code = ?1 WHERE id = ?2",
        params![new_code, session.family_id],
    )?;
    state.push_log(format!("admin '{}' rotated family invite code", session.username));
    Ok(Json(serde_json::json!({ "ok": true, "invite_code": new_code })))
}
