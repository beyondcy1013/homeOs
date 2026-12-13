use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use std::path::Path;

pub fn open_and_init_db(db_path: &Path) -> Result<Connection> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create db parent dir {}", parent.display()))?;
    }
    let conn = Connection::open(db_path)
        .with_context(|| format!("failed to open sqlite db at {}", db_path.display()))?;
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA busy_timeout = 5000;
        PRAGMA foreign_keys = ON;
        ",
    )
    .context("failed to apply sqlite pragmas")?;

    init_schema(&conn)?;
    seed_defaults(&conn)?;
    Ok(conn)
}

pub fn init_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS families (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            invite_code TEXT NOT NULL UNIQUE,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            family_id INTEGER NOT NULL REFERENCES families(id) ON DELETE CASCADE,
            username TEXT NOT NULL UNIQUE,
            display_name TEXT NOT NULL,
            gender TEXT NOT NULL DEFAULT 'unspecified',
            avatar TEXT NOT NULL DEFAULT '',
            party_side TEXT NOT NULL DEFAULT 'side_a',
            is_admin INTEGER NOT NULL DEFAULT 0,
            password_hash TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_users_family ON users(family_id);

        CREATE TABLE IF NOT EXISTS sessions (
            token_hash TEXT PRIMARY KEY,
            user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            expires_at TEXT NOT NULL,
            created_at TEXT NOT NULL,
            user_agent TEXT NOT NULL DEFAULT ''
        );

        CREATE INDEX IF NOT EXISTS idx_sessions_user ON sessions(user_id);

        CREATE TABLE IF NOT EXISTS app_settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS accounts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            account_type TEXT NOT NULL,
            currency TEXT NOT NULL DEFAULT 'CNY',
            balance_cents INTEGER NOT NULL DEFAULT 0,
            initial_balance_cents INTEGER NOT NULL DEFAULT 0,
            institution TEXT NOT NULL DEFAULT '',
            is_liability INTEGER NOT NULL DEFAULT 0,
            archived INTEGER NOT NULL DEFAULT 0,
            note TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS transactions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT,
            transfer_to_account_id INTEGER REFERENCES accounts(id) ON DELETE RESTRICT,
            tx_type TEXT NOT NULL,
            category TEXT NOT NULL,
            amount_cents INTEGER NOT NULL,
            occurred_on TEXT NOT NULL,
            merchant TEXT NOT NULL DEFAULT '',
            note TEXT NOT NULL DEFAULT '',
            tags TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_tx_occurred ON transactions(occurred_on DESC);
        CREATE INDEX IF NOT EXISTS idx_tx_account ON transactions(account_id);

        CREATE TABLE IF NOT EXISTS budgets (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            month TEXT NOT NULL,
            category TEXT NOT NULL,
            limit_cents INTEGER NOT NULL,
            note TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            UNIQUE(month, category)
        );

        CREATE TABLE IF NOT EXISTS holdings (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            symbol TEXT NOT NULL,
            name TEXT NOT NULL,
            asset_class TEXT NOT NULL,
            market TEXT NOT NULL DEFAULT 'A-SHARE',
            currency TEXT NOT NULL DEFAULT 'CNY',
            quantity REAL NOT NULL DEFAULT 0,
            avg_cost REAL NOT NULL DEFAULT 0,
            current_price REAL NOT NULL DEFAULT 0,
            account_id INTEGER REFERENCES accounts(id) ON DELETE SET NULL,
            note TEXT NOT NULL DEFAULT '',
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS investment_trades (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            holding_id INTEGER NOT NULL REFERENCES holdings(id) ON DELETE CASCADE,
            side TEXT NOT NULL,
            quantity REAL NOT NULL,
            price REAL NOT NULL,
            fee REAL NOT NULL DEFAULT 0,
            total_amount REAL NOT NULL,
            traded_on TEXT NOT NULL,
            note TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_trades_holding ON investment_trades(holding_id);

        CREATE TABLE IF NOT EXISTS allocation_targets (
            asset_class TEXT PRIMARY KEY,
            target_pct REAL NOT NULL,
            tolerance_pct REAL NOT NULL DEFAULT 5.0,
            note TEXT NOT NULL DEFAULT '',
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS decisions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            category TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'pending',
            estimated_cost_cents INTEGER NOT NULL DEFAULT 0,
            pros TEXT NOT NULL DEFAULT '',
            cons TEXT NOT NULL DEFAULT '',
            score_impact INTEGER NOT NULL DEFAULT 5,
            score_risk INTEGER NOT NULL DEFAULT 5,
            score_urgency INTEGER NOT NULL DEFAULT 5,
            weighted_score REAL NOT NULL DEFAULT 5.0,
            conclusion TEXT NOT NULL DEFAULT '',
            review_date TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS resources (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            resource_type TEXT NOT NULL,
            owner_label TEXT NOT NULL DEFAULT '家庭共有',
            valuation_cents INTEGER NOT NULL DEFAULT 0,
            renewal_cost_cents INTEGER NOT NULL DEFAULT 0,
            expires_on TEXT NOT NULL DEFAULT '',
            location_hint TEXT NOT NULL DEFAULT '',
            note TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS disputes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            family_id INTEGER NOT NULL REFERENCES families(id) ON DELETE CASCADE,
            title TEXT NOT NULL,
            category TEXT NOT NULL DEFAULT '家庭分工',
            status TEXT NOT NULL DEFAULT 'open',
            summary TEXT NOT NULL DEFAULT '',
            boundary_rules TEXT NOT NULL DEFAULT '',
            side_a_label TEXT NOT NULL DEFAULT '甲方',
            side_b_label TEXT NOT NULL DEFAULT '乙方',
            blind_mode INTEGER NOT NULL DEFAULT 0,
            side_a_ready INTEGER NOT NULL DEFAULT 0,
            side_b_ready INTEGER NOT NULL DEFAULT 0,
            side_a_closed INTEGER NOT NULL DEFAULT 0,
            side_b_closed INTEGER NOT NULL DEFAULT 0,
            closed_at TEXT NOT NULL DEFAULT '',
            created_by_user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_disputes_family ON disputes(family_id);

        CREATE TABLE IF NOT EXISTS dispute_arguments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            dispute_id INTEGER NOT NULL REFERENCES disputes(id) ON DELETE CASCADE,
            author_user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            author_name TEXT NOT NULL,
            party_side TEXT NOT NULL,
            arg_type TEXT NOT NULL DEFAULT 'fact',
            title TEXT NOT NULL,
            content TEXT NOT NULL,
            weight_claim INTEGER NOT NULL DEFAULT 3,
            refs_json TEXT NOT NULL DEFAULT '[]',
            fact_ack_status TEXT NOT NULL DEFAULT 'pending',
            fact_ack_note TEXT NOT NULL DEFAULT '',
            fact_ack_by_user_id INTEGER,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_dispute_args_dispute ON dispute_arguments(dispute_id);

        CREATE TABLE IF NOT EXISTS family_contracts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            family_id INTEGER NOT NULL REFERENCES families(id) ON DELETE CASCADE,
            source_dispute_id INTEGER REFERENCES disputes(id) ON DELETE SET NULL,
            category TEXT NOT NULL DEFAULT '家庭规则',
            title TEXT NOT NULL,
            if_trigger TEXT NOT NULL DEFAULT '',
            then_rule TEXT NOT NULL,
            agreed_by_a INTEGER NOT NULL DEFAULT 0,
            agreed_by_b INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'active',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_family_contracts_family ON family_contracts(family_id);

        CREATE TABLE IF NOT EXISTS dispute_rulings (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            dispute_id INTEGER NOT NULL REFERENCES disputes(id) ON DELETE CASCADE,
            round_no INTEGER NOT NULL DEFAULT 1,
            engine TEXT NOT NULL,
            model_name TEXT NOT NULL DEFAULT '',
            step1_facts_emotions_json TEXT NOT NULL,
            step2_boundary_checks_json TEXT NOT NULL,
            step3_point_rulings_json TEXT NOT NULL,
            primary_supported_side TEXT NOT NULL,
            ratio_side_a INTEGER NOT NULL,
            ratio_side_b INTEGER NOT NULL,
            decisive_verdict TEXT NOT NULL,
            anti_fence_sitting_note TEXT NOT NULL,
            action_items_json TEXT NOT NULL,
            review_date TEXT NOT NULL DEFAULT '',
            created_by_user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_dispute_rulings_dispute ON dispute_rulings(dispute_id);

        CREATE TABLE IF NOT EXISTS dispute_reflections (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            dispute_id INTEGER NOT NULL REFERENCES disputes(id) ON DELETE CASCADE,
            author_user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            author_name TEXT NOT NULL,
            party_side TEXT NOT NULL,
            entry_type TEXT NOT NULL DEFAULT 'progress',
            content TEXT NOT NULL,
            outcome_rating INTEGER NOT NULL DEFAULT 3,
            happened_on TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_dispute_refs_dispute ON dispute_reflections(dispute_id);

        CREATE TABLE IF NOT EXISTS family_projects (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            family_id INTEGER NOT NULL REFERENCES families(id) ON DELETE CASCADE,
            title TEXT NOT NULL,
            category TEXT NOT NULL DEFAULT '家庭事务',
            status TEXT NOT NULL DEFAULT 'in_progress',
            progress_pct INTEGER NOT NULL DEFAULT 0,
            owner_user_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
            owner_name TEXT NOT NULL DEFAULT '家庭共有',
            reviewer_user_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
            reviewer_name TEXT NOT NULL DEFAULT '',
            target_date TEXT NOT NULL DEFAULT '',
            description TEXT NOT NULL DEFAULT '',
            created_by_user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_family_projects_family ON family_projects(family_id);

        CREATE TABLE IF NOT EXISTS project_reviews (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            project_id INTEGER NOT NULL REFERENCES family_projects(id) ON DELETE CASCADE,
            reviewer_user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            reviewer_name TEXT NOT NULL,
            reviewer_side TEXT NOT NULL,
            progress_pct_at_review INTEGER NOT NULL DEFAULT 0,
            satisfaction TEXT NOT NULL,
            stance TEXT NOT NULL,
            reservation_target TEXT NOT NULL DEFAULT '',
            evidence_basis TEXT NOT NULL,
            comment TEXT NOT NULL DEFAULT '',
            revision_no INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_project_reviews_proj ON project_reviews(project_id);

        CREATE TABLE IF NOT EXISTS llm_profiles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            family_id INTEGER NOT NULL REFERENCES families(id) ON DELETE CASCADE,
            name TEXT NOT NULL,
            provider TEXT NOT NULL DEFAULT 'openai_compatible',
            base_url TEXT NOT NULL,
            api_key TEXT NOT NULL DEFAULT '',
            model_name TEXT NOT NULL,
            temperature REAL NOT NULL DEFAULT 0.2,
            is_default INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_llm_profiles_family ON llm_profiles(family_id);

        CREATE TABLE IF NOT EXISTS project_updates (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            project_id INTEGER NOT NULL REFERENCES family_projects(id) ON DELETE CASCADE,
            author_user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            author_name TEXT NOT NULL,
            party_side TEXT NOT NULL,
            update_type TEXT NOT NULL DEFAULT 'progress',
            progress_pct_snapshot INTEGER NOT NULL DEFAULT 0,
            title TEXT NOT NULL,
            content TEXT NOT NULL,
            revision_no INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_project_updates_proj ON project_updates(project_id);

        CREATE TABLE IF NOT EXISTS immutable_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            family_id INTEGER NOT NULL REFERENCES families(id) ON DELETE CASCADE,
            entity_type TEXT NOT NULL,
            entity_id INTEGER NOT NULL,
            parent_entity_type TEXT NOT NULL DEFAULT '',
            parent_entity_id INTEGER NOT NULL DEFAULT 0,
            action TEXT NOT NULL,
            actor_user_id INTEGER NOT NULL,
            actor_name TEXT NOT NULL,
            actor_side TEXT NOT NULL,
            summary TEXT NOT NULL,
            before_json TEXT NOT NULL DEFAULT '',
            after_json TEXT NOT NULL DEFAULT '',
            prev_hash TEXT NOT NULL,
            entry_hash TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_immutable_history_family ON immutable_history(family_id, id DESC);
        CREATE INDEX IF NOT EXISTS idx_immutable_history_entity ON immutable_history(family_id, entity_type, entity_id);

        CREATE TRIGGER IF NOT EXISTS trg_immutable_history_no_update
        BEFORE UPDATE ON immutable_history
        BEGIN
            SELECT RAISE(ABORT, 'immutable_history cannot be updated');
        END;

        CREATE TRIGGER IF NOT EXISTS trg_immutable_history_no_delete
        BEFORE DELETE ON immutable_history
        BEGIN
            SELECT RAISE(ABORT, 'immutable_history cannot be deleted');
        END;
        ",
    )
    .context("failed to initialize database schema")?;
    ensure_column(
        conn,
        "family_projects",
        "owner_user_id",
        "INTEGER REFERENCES users(id) ON DELETE SET NULL",
    )?;
    ensure_column(
        conn,
        "family_projects",
        "reviewer_user_id",
        "INTEGER REFERENCES users(id) ON DELETE SET NULL",
    )?;
    ensure_column(
        conn,
        "family_projects",
        "reviewer_name",
        "TEXT NOT NULL DEFAULT ''",
    )?;
    ensure_column(
        conn,
        "users",
        "gender",
        "TEXT NOT NULL DEFAULT 'unspecified'",
    )?;
    ensure_column(
        conn,
        "users",
        "avatar",
        "TEXT NOT NULL DEFAULT ''",
    )?;
    for (col, def) in [
        ("blind_mode", "INTEGER NOT NULL DEFAULT 0"),
        ("side_a_ready", "INTEGER NOT NULL DEFAULT 0"),
        ("side_b_ready", "INTEGER NOT NULL DEFAULT 0"),
        ("side_a_closed", "INTEGER NOT NULL DEFAULT 0"),
        ("side_b_closed", "INTEGER NOT NULL DEFAULT 0"),
        ("closed_at", "TEXT NOT NULL DEFAULT ''"),
    ] {
        ensure_column(conn, "disputes", col, def)?;
    }
    for (col, def) in [
        ("refs_json", "TEXT NOT NULL DEFAULT '[]'"),
        ("fact_ack_status", "TEXT NOT NULL DEFAULT 'pending'"),
        ("fact_ack_note", "TEXT NOT NULL DEFAULT ''"),
        ("fact_ack_by_user_id", "INTEGER"),
    ] {
        ensure_column(conn, "dispute_arguments", col, def)?;
    }
    Ok(())
}

fn ensure_column(conn: &Connection, table: &str, column: &str, col_def: &str) -> Result<()> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let cols = stmt
        .query_map([], |r| r.get::<_, String>(1))?
        .collect::<Result<Vec<_>, _>>()?;
    if !cols.iter().any(|c| c == column) {
        conn.execute(
            &format!("ALTER TABLE {table} ADD COLUMN {column} {col_def}"),
            [],
        )
        .with_context(|| format!("failed to add column {column} to {table}"))?;
    }
    Ok(())
}

pub fn seed_defaults(conn: &Connection) -> Result<()> {
    let now = chrono::Utc::now().to_rfc3339();
    let settings = [
        ("family_name", "家庭财富与决策中心"),
        ("base_currency", "CNY"),
        ("fx_usd_cny", "7.20"),
        ("fx_hkd_cny", "0.92"),
        ("ai_base_url", ""),
        ("ai_api_key", ""),
        ("ai_model", "gpt-4o-mini"),
    ];
    for (k, v) in settings {
        conn.execute(
            "INSERT OR IGNORE INTO app_settings (key, value, updated_at) VALUES (?1, ?2, ?3)",
            params![k, v, now],
        )?;
    }

    let target_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM allocation_targets", [], |r| r.get(0))?;
    if target_count == 0 {
        let targets = [
            ("equity", 45.0, 5.0, "股票/指数权益类"),
            ("fund", 20.0, 5.0, "主动/ETF基金配置"),
            ("bond", 15.0, 5.0, "国债/固收稳健资产"),
            ("cash", 15.0, 5.0, "货币基金与活期备用金"),
            ("other", 5.0, 3.0, "黄金/REITs/另类资产"),
        ];
        for (cls, pct, tol, note) in targets {
            conn.execute(
                "INSERT INTO allocation_targets (asset_class, target_pct, tolerance_pct, note, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![cls, pct, tol, note, now],
            )?;
        }
    }
    Ok(())
}
