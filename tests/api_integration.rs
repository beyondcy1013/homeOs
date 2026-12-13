use axum::{
    body::Body,
    http::{header, Request, StatusCode},
    Router,
};
use chrono::Utc;
use homeos::{build_app, db::open_and_init_db, state::AppState};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
};
use tempfile::TempDir;
use tower::ServiceExt;

fn test_app() -> (TempDir, Router) {
    let dir = TempDir::new().expect("tempdir");
    let db_path = dir.path().join("homeos.db");
    let conn = open_and_init_db(&db_path).expect("init db");
    let state = AppState {
        db: Arc::new(Mutex::new(conn)),
        data_dir: dir.path().to_path_buf(),
        static_dir: dir.path().to_path_buf(),
        updates_dir: dir.path().to_path_buf(),
        icon_path: dir.path().join("icon.ico"),
        cookie_secure: false,
        started_at: Utc::now(),
        logs: Arc::new(Mutex::new(VecDeque::new())),
        rate_limiter: Arc::new(Mutex::new(HashMap::new())),
    };
    (dir, build_app(state))
}

async fn send_json(
    app: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }
    let req = if let Some(json_val) = body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json_val.to_string()))
            .expect("request")
    } else {
        builder.body(Body::empty()).expect("request")
    };

    let resp = app.clone().oneshot(req).await.expect("oneshot");
    let status = resp.status();
    let bytes = resp.into_body().collect().await.expect("collect").to_bytes();
    let val: Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    (status, val)
}

#[tokio::test]
async fn test_auth_lifecycle_and_protection() {
    let (_dir, app) = test_app();

    // Public probe works
    let (status, health) = send_json(&app, "GET", "/healthz", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(health["ok"], true);
    assert_eq!(health["service"], "homeOs");

    // Protected route rejects unauthenticated access
    let (status, _) = send_json(&app, "GET", "/api/overview", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Setup initial admin
    let (status, setup_res) = send_json(
        &app,
        "POST",
        "/api/auth/setup",
        None,
        Some(json!({ "username": "family_admin", "password": "StrongPass123" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let token = setup_res["token"].as_str().expect("token").to_string();

    // Duplicate setup must return 409 Conflict
    let (status, _) = send_json(
        &app,
        "POST",
        "/api/auth/setup",
        None,
        Some(json!({ "username": "other", "password": "StrongPass123" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Wrong password returns 401
    let (status, _) = send_json(
        &app,
        "POST",
        "/api/auth/login",
        None,
        Some(json!({ "username": "family_admin", "password": "WrongPassword" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Valid token accesses protected overview
    let (status, ov) = send_json(&app, "GET", "/api/overview", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ov["ok"], true);

    // Change password invalidates old token and issues a new token
    let (status, cp_res) = send_json(
        &app,
        "POST",
        "/api/auth/change-password",
        Some(&token),
        Some(json!({ "old_password": "StrongPass123", "new_password": "NewPass456" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let new_token = cp_res["token"].as_str().expect("new token").to_string();
    assert_ne!(token, new_token);

    let (status, _) = send_json(&app, "GET", "/api/overview", Some(&token), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = send_json(&app, "GET", "/api/overview", Some(&new_token), None).await;
    assert_eq!(status, StatusCode::OK);

    // Logout revokes token
    let (status, _) = send_json(&app, "POST", "/api/auth/logout", Some(&new_token), None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = send_json(&app, "GET", "/api/overview", Some(&new_token), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_finance_atomic_balances_budgets_and_cashflow() {
    let (_dir, app) = test_app();
    let (_, setup) = send_json(
        &app,
        "POST",
        "/api/auth/setup",
        None,
        Some(json!({ "username": "admin", "password": "Password123" })),
    )
    .await;
    let token = setup["token"].as_str().unwrap().to_string();

    // Create bank asset account (10000.00 CNY) and credit card liability (2000.00 CNY debt)
    let (s, bank) = send_json(
        &app,
        "POST",
        "/api/finance/accounts",
        Some(&token),
        Some(json!({
            "name": "主储蓄卡",
            "account_type": "bank",
            "currency": "CNY",
            "balance_cents": 1000000
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let bank_id = bank["id"].as_i64().unwrap();

    let (s, card) = send_json(
        &app,
        "POST",
        "/api/finance/accounts",
        Some(&token),
        Some(json!({
            "name": "信用卡",
            "account_type": "credit",
            "currency": "CNY",
            "balance_cents": 200000
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let card_id = card["id"].as_i64().unwrap();

    // Income 5000.00 to bank -> bank becomes 15000.00
    let (s, _) = send_json(
        &app,
        "POST",
        "/api/finance/transactions",
        Some(&token),
        Some(json!({
            "account_id": bank_id,
            "tx_type": "income",
            "category": "工资",
            "amount_cents": 500000,
            "occurred_on": "2026-12-01"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    // Expense 300.00 on credit card -> card debt becomes 2300.00
    let (s, exp_tx) = send_json(
        &app,
        "POST",
        "/api/finance/transactions",
        Some(&token),
        Some(json!({
            "account_id": card_id,
            "tx_type": "expense",
            "category": "餐饮",
            "amount_cents": 30000,
            "occurred_on": "2026-12-02"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let exp_tx_id = exp_tx["id"].as_i64().unwrap();

    // Transfer 1000.00 from bank to credit card (repayment): bank=14000.00, card=1300.00
    let (s, _) = send_json(
        &app,
        "POST",
        "/api/finance/transactions",
        Some(&token),
        Some(json!({
            "account_id": bank_id,
            "transfer_to_account_id": card_id,
            "tx_type": "transfer",
            "category": "信用卡还款",
            "amount_cents": 100000,
            "occurred_on": "2026-12-03"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    let (_, accs) = send_json(&app, "GET", "/api/finance/accounts", Some(&token), None).await;
    let list = accs["items"].as_array().unwrap();
    let b_bal = list.iter().find(|a| a["id"] == bank_id).unwrap()["balance_cents"].as_i64().unwrap();
    let c_bal = list.iter().find(|a| a["id"] == card_id).unwrap()["balance_cents"].as_i64().unwrap();
    assert_eq!(b_bal, 1400000);
    assert_eq!(c_bal, 130000);

    // Budget check
    let (s, _) = send_json(
        &app,
        "POST",
        "/api/finance/budgets",
        Some(&token),
        Some(json!({ "month": "2026-12", "category": "餐饮", "limit_cents": 20000 })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (_, budgets) = send_json(&app, "GET", "/api/finance/budgets?month=2026-12", Some(&token), None).await;
    let food = &budgets["items"][0];
    assert_eq!(food["spent_cents"], 30000);
    assert_eq!(food["over_budget"], true);

    // Deleting expense reverts card debt back to 1000.00
    let (s, _) = send_json(
        &app,
        "DELETE",
        &format!("/api/finance/transactions/{exp_tx_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (_, accs2) = send_json(&app, "GET", "/api/finance/accounts", Some(&token), None).await;
    let c_bal2 = accs2["items"].as_array().unwrap().iter().find(|a| a["id"] == card_id).unwrap()["balance_cents"].as_i64().unwrap();
    assert_eq!(c_bal2, 100000);
}

#[tokio::test]
async fn test_invest_rebalance_decisions_resources_and_backup() {
    let (_dir, app) = test_app();
    let (_, setup) = send_json(
        &app,
        "POST",
        "/api/auth/setup",
        None,
        Some(json!({ "username": "admin", "password": "Password123" })),
    )
    .await;
    let token = setup["token"].as_str().unwrap().to_string();

    // Create holding (100 shares @ 10.0)
    let (s, h_res) = send_json(
        &app,
        "POST",
        "/api/invest/holdings",
        Some(&token),
        Some(json!({
            "symbol": "510300",
            "name": "沪深300ETF",
            "asset_class": "equity",
            "market": "A-SHARE",
            "currency": "CNY",
            "quantity": 100.0,
            "avg_cost": 10.0,
            "current_price": 10.0
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let hid = h_res["id"].as_i64().unwrap();

    // Buy 100 more @ 12.0 + 20.0 fee -> qty=200, avg_cost=(1000+1220)/200=11.10
    let (s, _) = send_json(
        &app,
        "POST",
        "/api/invest/trades",
        Some(&token),
        Some(json!({
            "holding_id": hid,
            "side": "buy",
            "quantity": 100.0,
            "price": 12.0,
            "fee": 20.0,
            "traded_on": "2026-12-05"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    let (_, sum) = send_json(&app, "GET", "/api/invest/summary", Some(&token), None).await;
    assert_eq!(sum["total_market_value_cny"], 2400.0);
    assert_eq!(sum["total_cost_cny"], 2220.0);

    // Equity is 100% vs 45% target -> status "over"
    let eq_reb = sum["rebalance"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["asset_class"] == "equity")
        .unwrap();
    assert_eq!(eq_reb["status"], "over");
    assert_eq!(eq_reb["actual_pct"], 100.0);

    // Decision scoring
    let (s, dec) = send_json(
        &app,
        "POST",
        "/api/decisions",
        Some(&token),
        Some(json!({
            "title": "购置家庭备用电源",
            "category": "家庭设备",
            "score_impact": 8,
            "score_risk": 2,
            "score_urgency": 7
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(dec["weighted_score"], 8.1);

    // Resource expiring soon
    let soon = (Utc::now() + chrono::Duration::days(15)).format("%Y-%m-%d").to_string();
    let (s, _) = send_json(
        &app,
        "POST",
        "/api/resources",
        Some(&token),
        Some(json!({
            "name": "家庭财产保险",
            "resource_type": "保单",
            "valuation_cents": 5000000,
            "renewal_cost_cents": 120000,
            "expires_on": soon
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (_, res_list) = send_json(&app, "GET", "/api/resources", Some(&token), None).await;
    assert_eq!(res_list["items"][0]["expiring_soon"], true);

    // Export and import roundtrip into a fresh DB
    let (s, exported) = send_json(&app, "GET", "/api/export", Some(&token), None).await;
    assert_eq!(s, StatusCode::OK);
    let (_dir2, app2) = test_app();
    let (_, setup2) = send_json(
        &app2,
        "POST",
        "/api/auth/setup",
        None,
        Some(json!({ "username": "admin2", "password": "Password123" })),
    )
    .await;
    let token2 = setup2["token"].as_str().unwrap().to_string();
    let (s, _) = send_json(&app2, "POST", "/api/import", Some(&token2), Some(exported)).await;
    assert_eq!(s, StatusCode::OK);

    let (_, sum2) = send_json(&app2, "GET", "/api/invest/summary", Some(&token2), None).await;
    assert_eq!(sum2["total_market_value_cny"], 2400.0);
}

#[tokio::test]
async fn test_same_family_two_accounts_dispute_ai_adjudication_and_reflection() {
    let (_dir, app) = test_app();

    // Side A initializes family and gets invite_code
    let (s, setup_a) = send_json(
        &app,
        "POST",
        "/api/auth/setup",
        None,
        Some(json!({
            "username": "husband",
            "display_name": "先生",
            "family_name": "测试之家",
            "password": "Password123"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let token_a = setup_a["token"].as_str().unwrap().to_string();
    let invite_code = setup_a["invite_code"].as_str().unwrap().to_string();
    assert_eq!(setup_a["party_side"], "side_a");

    // Wrong invite code fails with 403
    let (s, _) = send_json(
        &app,
        "POST",
        "/api/auth/join",
        None,
        Some(json!({
            "invite_code": "HOME-WRONG1",
            "username": "wife",
            "password": "Password123"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Side B joins the exact same family using invite_code
    let (s, join_b) = send_json(
        &app,
        "POST",
        "/api/auth/join",
        None,
        Some(json!({
            "invite_code": invite_code,
            "username": "wife",
            "display_name": "太太",
            "party_side": "side_b",
            "password": "Password456"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let token_b = join_b["token"].as_str().unwrap().to_string();
    assert_eq!(join_b["family_id"], setup_a["family_id"]);
    assert_eq!(join_b["party_side"], "side_b");

    // Both accounts appear in family members list
    let (s, mems) = send_json(&app, "GET", "/api/family/members", Some(&token_b), None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(mems["members"].as_array().unwrap().len(), 2);
    // Non-admin member does not receive invite_code
    assert!(mems["invite_code"].is_null());

    // Side A creates a dispute with explicit boundary rules
    let (s, disp) = send_json(
        &app,
        "POST",
        "/api/disputes",
        Some(&token_a),
        Some(json!({
            "title": "大额非计划消费争议",
            "category": "财务规则",
            "summary": "未经事前沟通单笔消费超过约定上限",
            "boundary_rules": "单笔超3000元必须提前沟通",
            "side_a_label": "先生",
            "side_b_label": "太太"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let dispute_id = disp["id"].as_i64().unwrap();

    // Side A adds strong bottom_line + cost_impact arguments
    let (s, arg_a1) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/arguments"),
        Some(&token_a),
        Some(json!({
            "arg_type": "bottom_line",
            "title": "事先约定超过3000元需沟通",
            "content": "双方年初已经明确约定超过3000元大额支出必须提前打招呼确认。",
            "weight_claim": 5
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let arg_a1_id = arg_a1["id"].as_i64().unwrap();
    assert_eq!(arg_a1["party_side"], "side_a");

    // Side B tries to tamper with Side A's argument -> 403 Forbidden
    let (s, _) = send_json(
        &app,
        "DELETE",
        &format!("/api/disputes/{dispute_id}/arguments/{arg_a1_id}"),
        Some(&token_b),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Side B adds emotion_need argument using her own account
    let (s, arg_b1) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/arguments"),
        Some(&token_b),
        Some(json!({
            "arg_type": "emotion_need",
            "title": "觉得管太严心情不好",
            "content": "我当时就是很想立刻买下来，不想事事报备。",
            "weight_claim": 3
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(arg_b1["party_side"], "side_b");

    // Trigger AI 5-step boundary adjudication (built-in rule engine when no external LLM key)
    let (s, adj) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/adjudicate"),
        Some(&token_a),
        Some(json!({ "engine": "rules" })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let ruling = &adj["ruling"];
    let ratio_a = ruling["ratio_side_a"].as_i64().unwrap();
    let ratio_b = ruling["ratio_side_b"].as_i64().unwrap();
    assert_eq!(ratio_a + ratio_b, 100);
    assert!((ratio_a - ratio_b).abs() >= 10, "must not fence-sit 50/50");
    assert_eq!(ruling["primary_supported_side"], "side_a");
    assert_eq!(ruling["step3_point_rulings"].as_array().unwrap().len(), 2);
    assert!(!ruling["step2_boundary_checks"].as_array().unwrap().is_empty());

    // Side B logs post-ruling reflection/progress
    let (s, refl) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/reflections"),
        Some(&token_b),
        Some(json!({
            "entry_type": "reflection",
            "content": "同意先分立个人零花钱账户，公共支出严格遵守3000元红线。",
            "outcome_rating": 5,
            "happened_on": "2026-12-06"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let refl_id = refl["id"].as_i64().unwrap();

    // Side A cannot delete Side B's reflection
    let (s, _) = send_json(
        &app,
        "DELETE",
        &format!("/api/disputes/{dispute_id}/reflections/{refl_id}"),
        Some(&token_a),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Detail endpoint returns arguments, rulings, and reflections
    let (s, detail) = send_json(
        &app,
        "GET",
        &format!("/api/disputes/{dispute_id}"),
        Some(&token_b),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(detail["arguments"].as_array().unwrap().len(), 2);
    assert_eq!(detail["rulings"].as_array().unwrap().len(), 1);
    assert_eq!(detail["reflections"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn test_projects_progress_edit_and_immutable_history_chain() {
    let (dir, app) = test_app();

    let (s, setup_a) = send_json(
        &app,
        "POST",
        "/api/auth/setup",
        None,
        Some(json!({
            "username": "husband",
            "display_name": "先生",
            "family_name": "测试之家",
            "password": "Password123"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let token_a = setup_a["token"].as_str().unwrap().to_string();
    let invite_code = setup_a["invite_code"].as_str().unwrap().to_string();

    let (s, join_b) = send_json(
        &app,
        "POST",
        "/api/auth/join",
        None,
        Some(json!({
            "invite_code": invite_code,
            "username": "wife",
            "display_name": "太太",
            "party_side": "side_b",
            "password": "Password456"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let token_b = join_b["token"].as_str().unwrap().to_string();

    // Query member IDs to assign distinct owner vs reviewer
    let (s, fam) = send_json(&app, "GET", "/api/family/members", Some(&token_a), None).await;
    assert_eq!(s, StatusCode::OK);
    let members = fam["members"].as_array().unwrap();
    let husband_id = members.iter().find(|m| m["username"] == "husband").unwrap()["id"].as_i64().unwrap();
    let wife_id = members.iter().find(|m| m["username"] == "wife").unwrap()["id"].as_i64().unwrap();

    // Unauthenticated history / projects / llm endpoints reject with 401
    let (s, _) = send_json(&app, "GET", "/api/projects", None, None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let (s, _) = send_json(&app, "GET", "/api/history", None, None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let (s, _) = send_json(&app, "GET", "/api/llm/profiles", None, None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    // Side A creates a project assigning husband as owner and wife as reviewer
    let (s, p_res) = send_json(
        &app,
        "POST",
        "/api/projects",
        Some(&token_a),
        Some(json!({
            "title": "阳台封窗与防水改造",
            "category": "居家建设",
            "status": "in_progress",
            "progress_pct": 15,
            "owner_user_id": husband_id,
            "owner_name": "先生",
            "reviewer_user_id": wife_id,
            "reviewer_name": "太太",
            "target_date": "2027-02-01",
            "description": "选材比价与施工验收"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let proj_id = p_res["id"].as_i64().unwrap();

    // Side A appends a progress update (moves progress to 50%)
    let (s, u_res) = send_json(
        &app,
        "POST",
        &format!("/api/projects/{proj_id}/updates"),
        Some(&token_a),
        Some(json!({
            "update_type": "progress",
            "progress_pct_snapshot": 50,
            "title": "已完成三家测量报价",
            "content": "初步选定断桥铝方案，总价1.2万元。"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let upd_id = u_res["id"].as_i64().unwrap();

    // Side B tries to edit Side A's submitted progress update -> 403 Forbidden
    let (s, _) = send_json(
        &app,
        "PUT",
        &format!("/api/projects/{proj_id}/updates/{upd_id}"),
        Some(&token_b),
        Some(json!({
            "update_type": "progress",
            "progress_pct_snapshot": 60,
            "title": "擅自修改",
            "content": "不应该成功"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Side A edits own submitted progress update (revision_no -> 2)
    let (s, edit_res) = send_json(
        &app,
        "PUT",
        &format!("/api/projects/{proj_id}/updates/{upd_id}"),
        Some(&token_a),
        Some(json!({
            "update_type": "milestone",
            "progress_pct_snapshot": 65,
            "title": "已签约断桥铝方案并付定金",
            "content": "砍价后总价1.12万元，工期15天。"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(edit_res["revision_no"], 2);

    // Owner (husband) trying to review own project assigned to reviewer (wife) -> 403 Forbidden
    let (s, _) = send_json(
        &app,
        "POST",
        &format!("/api/projects/{proj_id}/reviews"),
        Some(&token_a),
        Some(json!({
            "satisfaction": "satisfied",
            "stance": "approve",
            "evidence_basis": "自己批准自己",
            "comment": "应被拒绝"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Assigned reviewer submitting stance="reserve" without reservation_target -> 400 Bad Request
    let (s, _) = send_json(
        &app,
        "POST",
        &format!("/api/projects/{proj_id}/reviews"),
        Some(&token_b),
        Some(json!({
            "satisfaction": "partially_satisfied",
            "stance": "reserve",
            "evidence_basis": "未说明保留维度"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    // Assigned reviewer submits structured reservation against plan_approach with evidence basis
    let (s, rev_res) = send_json(
        &app,
        "POST",
        &format!("/api/projects/{proj_id}/reviews"),
        Some(&token_b),
        Some(json!({
            "satisfaction": "partially_satisfied",
            "stance": "reserve",
            "reservation_target": "plan_approach",
            "evidence_basis": "报价已压至1.12万且进度65%达标，但15天工期跨雨季且合同未约定防雨保护方案",
            "comment": "对目前价格与进度满意，仅对施工防雨思路与工期安排持保留意见"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let rev_id = rev_res["id"].as_i64().unwrap();

    // Owner cannot edit reviewer's review -> 403
    let (s, _) = send_json(
        &app,
        "PUT",
        &format!("/api/projects/{proj_id}/reviews/{rev_id}"),
        Some(&token_a),
        Some(json!({
            "satisfaction": "satisfied",
            "stance": "approve",
            "evidence_basis": "篡改他人复核",
            "comment": ""
        })),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Reviewer edits own review (revision_no -> 2) after plan adjustment
    let (s, rev_edit) = send_json(
        &app,
        "PUT",
        &format!("/api/projects/{proj_id}/reviews/{rev_id}"),
        Some(&token_b),
        Some(json!({
            "satisfaction": "satisfied",
            "stance": "approve",
            "evidence_basis": "施工方已签署雨天搭建防雨棚补充协议，风险消除",
            "comment": "同意按修正方案推进"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(rev_edit["revision_no"], 2);

    // Project detail preserves owner, reviewer, reviews, updates AND immutable history snapshots
    let (s, detail) = send_json(
        &app,
        "GET",
        &format!("/api/projects/{proj_id}"),
        Some(&token_b),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(detail["project"]["progress_pct"], 65);
    assert_eq!(detail["project"]["owner_name"], "先生");
    assert_eq!(detail["project"]["reviewer_name"], "太太");
    assert_eq!(detail["updates"][0]["revision_no"], 2);
    assert_eq!(detail["reviews"][0]["revision_no"], 2);
    assert_eq!(detail["reviews"][0]["stance"], "approve");
    let hist = detail["history"].as_array().unwrap();
    assert_eq!(hist.len(), 5); // create project + append_progress + update progress + review + edit_review
    assert!(hist[0]["before_json"].as_str().unwrap().contains("plan_approach"));
    assert!(hist[0]["after_json"].as_str().unwrap().contains("approve"));

    // Verify SHA-256 history chain integrity
    let (s, verify) = send_json(&app, "GET", "/api/history/verify", Some(&token_a), None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(verify["valid"], true);
    assert_eq!(verify["total_entries"], 5);

    // Confirm history endpoint rejects mutation methods (405 Method Not Allowed)
    let (s, _) = send_json(&app, "DELETE", "/api/history", Some(&token_a), None).await;
    assert_eq!(s, StatusCode::METHOD_NOT_ALLOWED);

    // Confirm SQLite triggers physically block UPDATE and DELETE on immutable_history
    let raw_conn = rusqlite::Connection::open(dir.path().join("homeos.db")).unwrap();
    let upd_err = raw_conn.execute("UPDATE immutable_history SET summary = 'tampered' WHERE id = 1", []);
    assert!(upd_err.is_err());
    let del_err = raw_conn.execute("DELETE FROM immutable_history WHERE id = 1", []);
    assert!(del_err.is_err());
}

#[tokio::test]
async fn test_multi_llm_profile_management_and_switching() {
    let (_dir, app) = test_app();
    let (s, setup) = send_json(
        &app,
        "POST",
        "/api/auth/setup",
        None,
        Some(json!({ "username": "admin", "display_name": "家长", "password": "Password123" })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let token = setup["token"].as_str().unwrap().to_string();

    // Create first LLM profile (DeepSeek) -> auto default
    let (s, p1) = send_json(
        &app,
        "POST",
        "/api/llm/profiles",
        Some(&token),
        Some(json!({
            "name": "DeepSeek Chat",
            "provider": "openai_compatible",
            "base_url": "https://api.deepseek.com/v1",
            "api_key": "sk-deepseek-secret1234",
            "model_name": "deepseek-chat",
            "temperature": 0.2
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let id1 = p1["id"].as_i64().unwrap();
    assert_eq!(p1["is_default"], true);

    // Create second LLM profile (Anthropic Claude) -> non-default
    let (s, p2) = send_json(
        &app,
        "POST",
        "/api/llm/profiles",
        Some(&token),
        Some(json!({
            "name": "Claude Sonnet",
            "provider": "anthropic",
            "base_url": "https://api.anthropic.com/v1",
            "api_key": "sk-ant-secret5678",
            "model_name": "claude-sonnet-4-20250514",
            "temperature": 0.1,
            "is_default": false
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let id2 = p2["id"].as_i64().unwrap();

    // List verifies masking & secret redaction
    let (s, list_res) = send_json(&app, "GET", "/api/llm/profiles", Some(&token), None).await;
    assert_eq!(s, StatusCode::OK);
    let raw_list = serde_json::to_string(&list_res).unwrap();
    assert!(!raw_list.contains("sk-deepseek-secret1234"));
    assert!(!raw_list.contains("sk-ant-secret5678"));
    assert_eq!(list_res["active_profile_id"], id1);

    // Switch default model to Claude
    let (s, act_res) = send_json(
        &app,
        "POST",
        &format!("/api/llm/profiles/{id2}/activate"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(act_res["active_profile_id"], id2);

    // Update profile 2 without sending api_key -> preserves existing key
    let (s, _) = send_json(
        &app,
        "PUT",
        &format!("/api/llm/profiles/{id2}"),
        Some(&token),
        Some(json!({
            "name": "Claude Sonnet 4",
            "provider": "anthropic",
            "base_url": "https://api.anthropic.com/v1",
            "model_name": "claude-sonnet-4-20250514",
            "temperature": 0.15
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (_, after_list) = send_json(&app, "GET", "/api/llm/profiles", Some(&token), None).await;
    let claude_item = after_list["items"].as_array().unwrap().iter().find(|x| x["id"] == id2).unwrap();
    assert_eq!(claude_item["api_key_configured"], true);
    assert_eq!(claude_item["api_key_hint"], "sk-a****5678");

    // Immutable history logged LLM changes cleanly with redacted secrets and valid SHA-256 chain
    let (_, hist_res) = send_json(&app, "GET", "/api/history?entity_type=llm_profile", Some(&token), None).await;
    let raw_hist = serde_json::to_string(&hist_res).unwrap();
    assert!(!raw_hist.contains("sk-deepseek-secret1234"));
    assert!(!raw_hist.contains("sk-ant-secret5678"));
    assert_eq!(hist_res["items"].as_array().unwrap().len(), 4);

    let (_, verify) = send_json(&app, "GET", "/api/history/verify", Some(&token), None).await;
    assert_eq!(verify["valid"], true);
}

#[tokio::test]
async fn test_user_gender_and_avatar_profiles() {
    let (_dir, app) = test_app();

    // Unauthenticated PUT /api/auth/profile -> 401
    let (s, _) = send_json(&app, "PUT", "/api/auth/profile", None, Some(json!({ "gender": "male" }))).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    // Setup admin with gender & avatar preset
    let (s, setup) = send_json(
        &app,
        "POST",
        "/api/auth/setup",
        None,
        Some(json!({
            "username": "husband",
            "display_name": "先生",
            "gender": "male",
            "avatar": "preset:m_tech",
            "password": "Password123"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(setup["gender"], "male");
    assert_eq!(setup["avatar"], "preset:m_tech");
    let token_a = setup["token"].as_str().unwrap().to_string();
    let invite = setup["invite_code"].as_str().unwrap().to_string();

    // Partner joins with female gender and default avatar auto-selected
    let (s, join) = send_json(
        &app,
        "POST",
        "/api/auth/join",
        None,
        Some(json!({
            "invite_code": invite,
            "username": "wife",
            "display_name": "太太",
            "gender": "female",
            "party_side": "side_b",
            "password": "Password456"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(join["gender"], "female");
    assert_eq!(join["avatar"], "preset:f_elegant");
    let token_b = join["token"].as_str().unwrap().to_string();

    // Verify /api/auth/status and /api/family/members return gender & avatar
    let (s, st) = send_json(&app, "GET", "/api/auth/status", Some(&token_b), None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(st["gender"], "female");
    assert_eq!(st["avatar"], "preset:f_elegant");

    let (s, fam) = send_json(&app, "GET", "/api/family/members", Some(&token_a), None).await;
    assert_eq!(s, StatusCode::OK);
    let members = fam["members"].as_array().unwrap();
    let husband_id = members.iter().find(|m| m["username"] == "husband").unwrap()["id"].as_i64().unwrap();
    let wife_id = members.iter().find(|m| m["username"] == "wife").unwrap()["id"].as_i64().unwrap();

    // Reject invalid gender & unsafe SVG data URI
    let (s, _) = send_json(&app, "PUT", "/api/auth/profile", Some(&token_b), Some(json!({ "gender": "alien" }))).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, _) = send_json(
        &app,
        "PUT",
        "/api/auth/profile",
        Some(&token_b),
        Some(json!({ "avatar": "data:image/svg+xml;base64,PHN2Zz4=" })),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    // Wife updates own profile with valid JPEG data URI photo
    let photo_uri = "data:image/jpeg;base64,/9j/4AAQSkZJRgABAQAAAQABAAD/";
    let (s, upd) = send_json(
        &app,
        "PUT",
        "/api/auth/profile",
        Some(&token_b),
        Some(json!({ "display_name": "亲爱的太太", "gender": "female", "avatar": photo_uri })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(upd["user"]["display_name"], "亲爱的太太");
    assert_eq!(upd["user"]["avatar"], photo_uri);

    // Non-admin wife cannot edit husband's member profile -> 403
    let (s, _) = send_json(
        &app,
        "PUT",
        &format!("/api/family/members/{husband_id}"),
        Some(&token_b),
        Some(json!({ "display_name": "篡改" })),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Admin husband can update wife's preset avatar back
    let (s, _) = send_json(
        &app,
        "PUT",
        &format!("/api/family/members/{wife_id}"),
        Some(&token_a),
        Some(json!({ "avatar": "preset:f_bloom" })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    // Immutable history logged user_profile updates without raw base64 and keeps SHA-256 chain valid
    let (_, hist) = send_json(&app, "GET", "/api/history?entity_type=user_profile", Some(&token_a), None).await;
    let raw_hist = serde_json::to_string(&hist).unwrap();
    assert!(!raw_hist.contains("/9j/4AAQSkZJRg"));
    assert!(raw_hist.contains("[custom_photo]"));

    let (_, verify) = send_json(&app, "GET", "/api/history/verify", Some(&token_a), None).await;
    assert_eq!(verify["valid"], true);
}


#[tokio::test]
async fn test_dispute_blind_mode_refs_fact_ack_and_anti_old_grudge_closure() {
    let (_dir, app) = test_app();

    let (s, setup_a) = send_json(
        &app,
        "POST",
        "/api/auth/setup",
        None,
        Some(json!({
            "family_name": "冷静调解之家",
            "username": "hubby",
            "display_name": "先生",
            "password": "password123"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let token_a = setup_a["token"].as_str().unwrap().to_string();
    let invite_code = setup_a["invite_code"].as_str().unwrap().to_string();

    let (s, join_b) = send_json(
        &app,
        "POST",
        "/api/auth/join",
        None,
        Some(json!({
            "invite_code": invite_code,
            "username": "wifey",
            "display_name": "太太",
            "party_side": "side_b",
            "password": "password456"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let token_b = join_b["token"].as_str().unwrap().to_string();

    // Create an account and transaction to cite as in-app evidence
    let (s, acc) = send_json(
        &app,
        "POST",
        "/api/finance/accounts",
        Some(&token_a),
        Some(json!({
            "name": "家庭公共卡",
            "account_type": "bank",
            "currency": "CNY",
            "balance_cents": 500000,
            "owner_label": "家庭共有"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let acc_id = acc["id"].as_i64().unwrap();

    let (s, tx) = send_json(
        &app,
        "POST",
        "/api/finance/transactions",
        Some(&token_a),
        Some(json!({
            "account_id": acc_id,
            "tx_type": "expense",
            "category": "家电数码",
            "amount_cents": 280000,
            "occurred_on": "2026-12-10",
            "merchant": "某东商城",
            "note": "未提前沟通的大额支出"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let tx_id = tx["id"].as_i64().unwrap();

    // Create blind-mode dispute
    let (s, disp) = send_json(
        &app,
        "POST",
        "/api/disputes",
        Some(&token_a),
        Some(json!({
            "title": "大额非刚需支出沟通边界",
            "category": "财务规则",
            "side_a_label": "先生",
            "side_b_label": "太太",
            "blind_mode": true,
            "summary": "讨论超过1000元支出的事前同步机制",
            "boundary_rules": "单笔超过1000元非刚需支出需提前沟通"
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let dispute_id = disp["id"].as_i64().unwrap();

    // Fetch ref candidates
    let (s, cands) = send_json(
        &app,
        "GET",
        &format!("/api/disputes/ref-candidates?dispute_id={dispute_id}"),
        Some(&token_a),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(!cands["transactions"].as_array().unwrap().is_empty());
    let tx_ref = cands["transactions"][0].clone();
    assert_eq!(tx_ref["ref_id"], tx_id);

    // Side A submits argument with ref
    let (s, arg_a_res) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/arguments"),
        Some(&token_a),
        Some(json!({
            "arg_type": "fact",
            "title": "该笔2800元支出未提前同步",
            "content": "【客观事实】12月10日发生2800元支出，事前未沟通。",
            "weight_claim": 5,
            "refs": [tx_ref]
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let arg_a_id = arg_a_res["id"].as_i64().unwrap();

    // Side B cannot see Side A's argument while blind_mode is locked
    let (s, b_view) = send_json(
        &app,
        "GET",
        &format!("/api/disputes/{dispute_id}"),
        Some(&token_b),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(b_view["dispute"]["blind_unlocked"], false);
    assert_eq!(b_view["dispute"]["hidden_opponent_count"], 1);
    assert_eq!(b_view["arguments"].as_array().unwrap().len(), 1);
    assert_eq!(b_view["arguments"][0]["arg_type"], "masked");
    assert_eq!(b_view["arguments"][0]["content"], "");

    // Side B submits own argument
    let (s, arg_b_res) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/arguments"),
        Some(&token_b),
        Some(json!({
            "arg_type": "emotion_need",
            "title": "当时赶上双十二限时满减",
            "content": "【感受与底线】并非刻意隐瞒，只是担心错过优惠。",
            "weight_claim": 3
        })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let arg_b_id = arg_b_res["id"].as_i64().unwrap();

    // Cannot adjudicate before both sides mark ready
    let (s, _) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/adjudicate"),
        Some(&token_a),
        Some(json!({ "engine": "rules" })),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    // Both sides click ready -> unlocks blind mode
    let (s, r_a) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/ready"),
        Some(&token_a),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(r_a["blind_unlocked"], false);

    let (s, r_b) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/ready"),
        Some(&token_b),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(r_b["blind_unlocked"], true);

    // Now both arguments and refs are visible
    let (s, unlocked_view) = send_json(
        &app,
        "GET",
        &format!("/api/disputes/{dispute_id}"),
        Some(&token_b),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(unlocked_view["arguments"].as_array().unwrap().len(), 2);
    assert_eq!(unlocked_view["arguments"][0]["refs"].as_array().unwrap().len(), 1);

    // Fact ack validation: self-ack -> 403, disputed without note -> 400, opponent agreed -> 200
    let (s, _) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/arguments/{arg_b_id}/ack"),
        Some(&token_b),
        Some(json!({ "status": "agreed", "note": "" })),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    let (s, _) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/arguments/{arg_a_id}/ack"),
        Some(&token_b),
        Some(json!({ "status": "disputed", "note": "" })),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    let (s, ack_ok) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/arguments/{arg_a_id}/ack"),
        Some(&token_b),
        Some(json!({ "status": "agreed", "note": "确实未提前说" })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(ack_ok["fact_ack_status"], "agreed");

    // Now adjudicate succeeds
    let (s, _) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/adjudicate"),
        Some(&token_a),
        Some(json!({ "engine": "rules" })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    // Both sides sign closure & create If-Then family contract
    let close_body = json!({
        "contract_title": "1000元大额消费事前同步契约",
        "if_trigger": "单笔家庭非刚需支出超过 1000 元时",
        "then_rule": "提前发消息说明用途并经对方确认后下单"
    });
    let (s, c1) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/close"),
        Some(&token_a),
        Some(close_body.clone()),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(c1["is_sealed"], false);

    let (s, c2) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/close"),
        Some(&token_b),
        Some(close_body),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(c2["is_sealed"], true);

    // Contract appears in /api/contracts
    let (s, contracts) = send_json(&app, "GET", "/api/contracts", Some(&token_a), None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(contracts["items"].as_array().unwrap().len(), 1);
    assert_eq!(contracts["items"][0]["status"], "active");

    // Sealed dispute rejects new/edited arguments with 409 Conflict (anti-old-grudge)
    let (s, _) = send_json(
        &app,
        "POST",
        &format!("/api/disputes/{dispute_id}/arguments"),
        Some(&token_a),
        Some(json!({
            "arg_type": "fact",
            "title": "再翻旧账",
            "content": "试图补充旧账",
            "weight_claim": 3
        })),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    let (s, _) = send_json(
        &app,
        "PUT",
        &format!("/api/disputes/{dispute_id}/arguments/{arg_a_id}"),
        Some(&token_a),
        Some(json!({
            "arg_type": "fact",
            "title": "篡改已封存论点",
            "content": "试图修改",
            "weight_claim": 3
        })),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    // Immutable history hash chain remains valid
    let (_, verify) = send_json(&app, "GET", "/api/history/verify", Some(&token_a), None).await;
    assert_eq!(verify["valid"], true);
}
