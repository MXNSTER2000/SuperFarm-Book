use std::path::{Path, PathBuf};

use chrono::Utc;
use surrealdb::Surreal;
use surrealdb::engine::local::{Db, SurrealKv};

use crate::models::{
    Account, BackupAccount, BackupBuff, BackupExpense, BackupIncome, BackupSubscription, Buff,
    DatabaseBackup, Expense, ImportBackupResult, Income, Settings, Subscription,
};

pub type AppDb = Surreal<Db>;

pub struct AppDataDir(pub PathBuf);

pub(crate) fn clean_record_key(raw: &str, table: &str) -> String {
    let prefix = format!("{}:", table);
    raw.trim()
        .trim_start_matches(prefix.as_str())
        .trim_matches(|c: char| c == '⟨' || c == '⟩' || c == '"' || c == '\'' || c.is_whitespace())
        .to_string()
}

fn record_id_key(rid: &Option<surrealdb::RecordId>) -> String {
    match rid {
        Some(r) => r.key().to_string(),
        None => String::new(),
    }
}

pub fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            copy_dir_all(&entry.path(), &dst.join(entry.file_name()))?;
        } else {
            std::fs::copy(entry.path(), dst.join(entry.file_name()))?;
        }
    }
    Ok(())
}

/// Creates a timestamped backup copy of `db_path` inside its parent directory.
pub fn backup_db_dir(db_path: &Path) -> Result<String, String> {
    if !db_path.exists() {
        return Err("Database directory does not exist".to_string());
    }
    let parent = db_path
        .parent()
        .ok_or_else(|| "Invalid database path".to_string())?;
    let base_name = db_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("superfarmledger_surreal.db");
    let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    let backup_name = format!("{}.bak-{}", base_name, timestamp);
    let backup_path = parent.join(&backup_name);
    copy_dir_all(db_path, &backup_path)
        .map_err(|e| format!("Failed to create database backup: {}", e))?;
    Ok(backup_name)
}

/// Opens a SurrealKV profile database at `db_path`, running optional legacy migration and schema/seed setup.
pub async fn open_profile_db(
    db_path: &Path,
    legacy_app_data_dir: Option<&Path>,
    seed_starter_account: bool,
) -> Result<AppDb, String> {
    open_profile_db_with_defaults(
        db_path,
        legacy_app_data_dir,
        seed_starter_account,
        "Digimon Super Rumble Bit Farm",
        15000.0,
    )
    .await
}

pub async fn open_profile_db_with_defaults(
    db_path: &Path,
    legacy_app_data_dir: Option<&Path>,
    seed_starter_account: bool,
    default_farm_name: &str,
    default_rate: f64,
) -> Result<AppDb, String> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create profile directory: {}", e))?;
    }

    // Seamless migration for legacy single-DB installs when opening the default profile
    if !db_path.exists() {
        if let Some(app_data_dir) = legacy_app_data_dir {
            let local_old = app_data_dir.join("digimon_farm_surreal.db");
            if local_old.exists() {
                let _ = copy_dir_all(&local_old, db_path);
            } else if let Some(parent) = app_data_dir.parent() {
                let prev_old = parent
                    .join("com.gamefarm.ledger")
                    .join("digimon_farm_surreal.db");
                if prev_old.exists() {
                    let _ = copy_dir_all(&prev_old, db_path);
                }
            }
        }
    }

    let path_str = db_path
        .to_str()
        .ok_or_else(|| "Database path is not valid UTF-8".to_string())?;

    let db = Surreal::new::<SurrealKv>(path_str)
        .await
        .map_err(|e| format!("Failed to create SurrealDB instance: {}", e))?;

    db.use_ns("digimon")
        .use_db("bitfarm")
        .await
        .map_err(|e| format!("Failed to select namespace/db: {}", e))?;

    init_schema(&db)
        .await
        .map_err(|e| format!("Failed to initialize schema: {}", e))?;

    seed_default_data_with_defaults(&db, seed_starter_account, default_farm_name, default_rate)
        .await
        .map_err(|e| format!("Failed to seed initial data: {}", e))?;

    Ok(db)
}

pub async fn init_db(app_data_dir: PathBuf) -> Result<AppDb, String> {
    std::fs::create_dir_all(&app_data_dir)
        .map_err(|e| format!("Failed to create app data directory: {}", e))?;

    let db_path = app_data_dir.join("superfarmledger_surreal.db");
    open_profile_db(&db_path, Some(&app_data_dir), true).await
}

pub async fn init_schema(db: &AppDb) -> Result<(), Box<surrealdb::Error>> {
    // One-time migration: the old duration column is not part of the buff schema.
    db.query("REMOVE FIELD IF EXISTS duration_minutes ON TABLE buff;")
        .await?;

    let schema_query = r#"
        DEFINE TABLE IF NOT EXISTS settings SCHEMAFULL;
        DEFINE FIELD IF NOT EXISTS farm_name ON TABLE settings TYPE string;
        DEFINE FIELD OVERWRITE last_used_rate ON TABLE settings TYPE option<number | null>;

        DEFINE TABLE IF NOT EXISTS account SCHEMAFULL;
        DEFINE FIELD IF NOT EXISTS name ON TABLE account TYPE string;
        DEFINE FIELD OVERWRITE notes ON TABLE account TYPE option<string | null>;
        DEFINE FIELD OVERWRITE category ON TABLE account TYPE option<string | null>;
        DEFINE FIELD OVERWRITE faction ON TABLE account TYPE option<string | null>;
        DEFINE FIELD IF NOT EXISTS active ON TABLE account TYPE bool;
        DEFINE FIELD IF NOT EXISTS created_at ON TABLE account TYPE string;
        DEFINE FIELD IF NOT EXISTS updated_at ON TABLE account TYPE string;

        DEFINE TABLE IF NOT EXISTS income SCHEMAFULL;
        DEFINE FIELD IF NOT EXISTS date ON TABLE income TYPE string;
        DEFINE FIELD OVERWRITE session_label ON TABLE income TYPE option<string | null>;
        DEFINE FIELD IF NOT EXISTS bits ON TABLE income TYPE number;
        DEFINE FIELD OVERWRITE rate_per_million ON TABLE income TYPE option<number | null>;
        DEFINE FIELD OVERWRITE currency ON TABLE income TYPE option<string | null>;
        DEFINE FIELD OVERWRITE notes ON TABLE income TYPE option<string | null>;
        DEFINE FIELD IF NOT EXISTS created_at ON TABLE income TYPE string;

        DEFINE TABLE IF NOT EXISTS expense SCHEMAFULL;
        DEFINE FIELD IF NOT EXISTS date ON TABLE expense TYPE string;
        DEFINE FIELD IF NOT EXISTS label ON TABLE expense TYPE string;
        DEFINE FIELD IF NOT EXISTS amount_idr ON TABLE expense TYPE number;
        DEFINE FIELD OVERWRITE notes ON TABLE expense TYPE option<string | null>;
        DEFINE FIELD IF NOT EXISTS created_at ON TABLE expense TYPE string;

        DEFINE TABLE IF NOT EXISTS buff SCHEMAFULL;
        DEFINE FIELD IF NOT EXISTS account_id ON TABLE buff TYPE string;
        DEFINE FIELD IF NOT EXISTS name ON TABLE buff TYPE string;
        DEFINE FIELD IF NOT EXISTS period ON TABLE buff TYPE string;
        DEFINE FIELD IF NOT EXISTS started_at ON TABLE buff TYPE string;
        DEFINE FIELD IF NOT EXISTS expires_at ON TABLE buff TYPE string;
        DEFINE FIELD OVERWRITE cost_idr ON TABLE buff TYPE option<number | null>;
        DEFINE FIELD OVERWRITE notes ON TABLE buff TYPE option<string | null>;

        DEFINE TABLE IF NOT EXISTS subscription SCHEMAFULL;
        DEFINE FIELD IF NOT EXISTS account_id ON TABLE subscription TYPE string;
        DEFINE FIELD IF NOT EXISTS name ON TABLE subscription TYPE string;
        DEFINE FIELD IF NOT EXISTS start_date ON TABLE subscription TYPE string;
        DEFINE FIELD IF NOT EXISTS end_date ON TABLE subscription TYPE string;
        DEFINE FIELD OVERWRITE cost_idr ON TABLE subscription TYPE option<number | null>;
        DEFINE FIELD OVERWRITE notes ON TABLE subscription TYPE option<string | null>;

        DEFINE INDEX IF NOT EXISTS account_category_idx ON TABLE account FIELDS category;
        DEFINE INDEX IF NOT EXISTS income_date_idx ON TABLE income FIELDS date;
        DEFINE INDEX IF NOT EXISTS expense_date_idx ON TABLE expense FIELDS date;
        DEFINE INDEX IF NOT EXISTS buff_account_idx ON TABLE buff FIELDS account_id;
        DEFINE INDEX IF NOT EXISTS buff_expires_idx ON TABLE buff FIELDS expires_at;
        DEFINE INDEX IF NOT EXISTS subscription_account_idx ON TABLE subscription FIELDS account_id;
    "#;

    db.query(schema_query).await?;

    // Migrate legacy accounts only if any actually lack a category, avoiding unnecessary writes on startup.
    if let Ok(mut resp) = db
        .query("SELECT id FROM account WHERE category IS NONE OR category = NULL LIMIT 1;")
        .await
    {
        let missing: Vec<serde_json::Value> = resp.take(0).unwrap_or_default();
        if !missing.is_empty() {
            let _ = db
                .query("UPDATE account SET category = 'active' WHERE category IS NONE OR category = NULL;")
                .await;
        }
    }

    Ok(())
}

pub async fn seed_default_data(db: &AppDb) -> Result<(), Box<surrealdb::Error>> {
    seed_default_data_with_options(db, true).await
}

pub async fn seed_default_data_with_options(
    db: &AppDb,
    seed_starter_account: bool,
) -> Result<(), Box<surrealdb::Error>> {
    seed_default_data_with_defaults(
        db,
        seed_starter_account,
        "Digimon Super Rumble Bit Farm",
        15000.0,
    )
    .await
}

pub async fn seed_default_data_with_defaults(
    db: &AppDb,
    seed_starter_account: bool,
    default_farm_name: &str,
    default_rate: f64,
) -> Result<(), Box<surrealdb::Error>> {
    // Seed default settings if empty.
    if let Ok(settings) = db.select::<Vec<Settings>>("settings").await {
        if settings.is_empty() {
            let _: Option<Settings> = db
                .create("settings")
                .content(serde_json::json!({
                    "farm_name": default_farm_name,
                    "last_used_rate": default_rate,
                }))
                .await?;
        }
    }

    // Seed a default account only when requested (initial default profile or tests).
    // Note: if `select("account")` fails due to storage corruption, let the UI open and surface the recovery banner.
    if seed_starter_account {
        if let Ok(accounts) = db.select::<Vec<Account>>("account").await {
            if accounts.is_empty() {
                let now = Utc::now().to_rfc3339();
                let _: Option<Account> = db
                    .create("account")
                    .content(serde_json::json!({
                        "name": "Bot-01 (Main)",
                        "notes": "Primary bit farmer",
                        "category": "active",
                        "active": true,
                        "created_at": now,
                        "updated_at": now,
                    }))
                    .await?;
            }
        }
    }

    Ok(())
}

/// Exports all ledger tables from `db` into a portable `DatabaseBackup` snapshot.
pub async fn export_db_snapshot(db: &AppDb) -> Result<DatabaseBackup, String> {
    let settings: Vec<Settings> = db.select("settings").await.unwrap_or_default();
    let accounts: Vec<Account> = db
        .select("account")
        .await
        .map_err(|e| format!("Failed to export accounts: {}", e))?;
    let income: Vec<Income> = db
        .select("income")
        .await
        .map_err(|e| format!("Failed to export income: {}", e))?;
    let expenses: Vec<Expense> = db
        .select("expense")
        .await
        .map_err(|e| format!("Failed to export expenses: {}", e))?;
    let buffs: Vec<Buff> = db
        .select("buff")
        .await
        .map_err(|e| format!("Failed to export buffs: {}", e))?;
    let subscriptions: Vec<Subscription> = db
        .select("subscription")
        .await
        .map_err(|e| format!("Failed to export subscriptions: {}", e))?;

    Ok(DatabaseBackup {
        version: 1,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        exported_at: Utc::now().to_rfc3339(),
        settings,
        accounts: accounts
            .into_iter()
            .map(|a| BackupAccount {
                id: record_id_key(&a.id),
                name: a.name,
                notes: a.notes,
                category: a.category,
                faction: a.faction,
                active: a.active,
                created_at: a.created_at,
                updated_at: a.updated_at,
            })
            .collect(),
        income: income
            .into_iter()
            .map(|i| BackupIncome {
                id: record_id_key(&i.id),
                date: i.date,
                session_label: i.session_label,
                bits: i.bits,
                rate_per_million: i.rate_per_million,
                currency: i.currency,
                notes: i.notes,
                created_at: i.created_at,
            })
            .collect(),
        expenses: expenses
            .into_iter()
            .map(|e| BackupExpense {
                id: record_id_key(&e.id),
                date: e.date,
                label: e.label,
                amount_idr: e.amount_idr,
                notes: e.notes,
                created_at: e.created_at,
            })
            .collect(),
        buffs: buffs
            .into_iter()
            .map(|b| BackupBuff {
                id: record_id_key(&b.id),
                account_id: b.account_id,
                name: b.name,
                period: b.period,
                started_at: b.started_at,
                expires_at: b.expires_at,
                cost_idr: b.cost_idr,
                notes: b.notes,
            })
            .collect(),
        subscriptions: subscriptions
            .into_iter()
            .map(|s| BackupSubscription {
                id: record_id_key(&s.id),
                account_id: s.account_id,
                name: s.name,
                start_date: s.start_date,
                end_date: s.end_date,
                cost_idr: s.cost_idr,
                notes: s.notes,
            })
            .collect(),
    })
}

/// Clears all tables in `db` and restores the given `DatabaseBackup` snapshot.
pub async fn restore_db_snapshot(
    db: &AppDb,
    backup: DatabaseBackup,
) -> Result<ImportBackupResult, String> {
    if backup.version == 0 {
        return Err("Invalid backup file format (version must be >= 1)".to_string());
    }

    db.query("DELETE settings; DELETE account; DELETE income; DELETE expense; DELETE buff; DELETE subscription;")
        .await
        .map_err(|e| format!("Failed to clear existing tables: {}", e))?;

    for s in backup.settings {
        let mut content = serde_json::Map::new();
        content.insert("farm_name".into(), serde_json::json!(s.farm_name));
        if let Some(rate) = s.last_used_rate {
            content.insert("last_used_rate".into(), serde_json::json!(rate));
        }
        let _: Option<Settings> = db
            .create("settings")
            .content(serde_json::Value::Object(content))
            .await
            .map_err(|e| format!("Failed to restore settings: {}", e))?;
    }

    let mut accounts_count = 0usize;
    for a in backup.accounts {
        let mut content = serde_json::Map::new();
        content.insert("name".into(), serde_json::json!(a.name));
        if let Some(notes) = a.notes {
            content.insert("notes".into(), serde_json::json!(notes));
        }
        if let Some(category) = a.category {
            content.insert("category".into(), serde_json::json!(category));
        }
        if let Some(faction) = a.faction {
            content.insert("faction".into(), serde_json::json!(faction));
        }
        content.insert("active".into(), serde_json::json!(a.active));
        content.insert("created_at".into(), serde_json::json!(a.created_at));
        content.insert("updated_at".into(), serde_json::json!(a.updated_at));

        let key = clean_record_key(&a.id, "account");
        if !key.is_empty() {
            db.query("CREATE type::thing('account', $id) CONTENT $content")
                .bind(("id", key))
                .bind(("content", serde_json::Value::Object(content)))
                .await
                .map_err(|e| format!("Failed to restore account: {}", e))?;
        } else {
            let _: Option<Account> = db
                .create("account")
                .content(serde_json::Value::Object(content))
                .await
                .map_err(|e| format!("Failed to restore account: {}", e))?;
        }
        accounts_count += 1;
    }

    let mut income_count = 0usize;
    for i in backup.income {
        let mut content = serde_json::Map::new();
        content.insert("date".into(), serde_json::json!(i.date));
        if let Some(session) = i.session_label {
            content.insert("session_label".into(), serde_json::json!(session));
        }
        content.insert("bits".into(), serde_json::json!(i.bits));
        if let Some(rate) = i.rate_per_million {
            content.insert("rate_per_million".into(), serde_json::json!(rate));
        }
        if let Some(currency) = i.currency {
            content.insert("currency".into(), serde_json::json!(currency));
        }
        if let Some(notes) = i.notes {
            content.insert("notes".into(), serde_json::json!(notes));
        }
        content.insert("created_at".into(), serde_json::json!(i.created_at));

        let key = clean_record_key(&i.id, "income");
        if !key.is_empty() {
            db.query("CREATE type::thing('income', $id) CONTENT $content")
                .bind(("id", key))
                .bind(("content", serde_json::Value::Object(content)))
                .await
                .map_err(|e| format!("Failed to restore income: {}", e))?;
        } else {
            let _: Option<Income> = db
                .create("income")
                .content(serde_json::Value::Object(content))
                .await
                .map_err(|e| format!("Failed to restore income: {}", e))?;
        }
        income_count += 1;
    }

    let mut expenses_count = 0usize;
    for e in backup.expenses {
        let mut content = serde_json::Map::new();
        content.insert("date".into(), serde_json::json!(e.date));
        content.insert("label".into(), serde_json::json!(e.label));
        content.insert("amount_idr".into(), serde_json::json!(e.amount_idr));
        if let Some(notes) = e.notes {
            content.insert("notes".into(), serde_json::json!(notes));
        }
        content.insert("created_at".into(), serde_json::json!(e.created_at));

        let key = clean_record_key(&e.id, "expense");
        if !key.is_empty() {
            db.query("CREATE type::thing('expense', $id) CONTENT $content")
                .bind(("id", key))
                .bind(("content", serde_json::Value::Object(content)))
                .await
                .map_err(|err| format!("Failed to restore expense: {}", err))?;
        } else {
            let _: Option<Expense> = db
                .create("expense")
                .content(serde_json::Value::Object(content))
                .await
                .map_err(|err| format!("Failed to restore expense: {}", err))?;
        }
        expenses_count += 1;
    }

    let mut buffs_count = 0usize;
    for b in backup.buffs {
        let mut content = serde_json::Map::new();
        content.insert(
            "account_id".into(),
            serde_json::json!(clean_record_key(&b.account_id, "account")),
        );
        content.insert("name".into(), serde_json::json!(b.name));
        content.insert("period".into(), serde_json::json!(b.period));
        content.insert("started_at".into(), serde_json::json!(b.started_at));
        content.insert("expires_at".into(), serde_json::json!(b.expires_at));
        if let Some(cost) = b.cost_idr {
            content.insert("cost_idr".into(), serde_json::json!(cost));
        }
        if let Some(notes) = b.notes {
            content.insert("notes".into(), serde_json::json!(notes));
        }

        let key = clean_record_key(&b.id, "buff");
        if !key.is_empty() {
            db.query("CREATE type::thing('buff', $id) CONTENT $content")
                .bind(("id", key))
                .bind(("content", serde_json::Value::Object(content)))
                .await
                .map_err(|e| format!("Failed to restore buff: {}", e))?;
        } else {
            let _: Option<Buff> = db
                .create("buff")
                .content(serde_json::Value::Object(content))
                .await
                .map_err(|e| format!("Failed to restore buff: {}", e))?;
        }
        buffs_count += 1;
    }

    let mut subscriptions_count = 0usize;
    for s in backup.subscriptions {
        let mut content = serde_json::Map::new();
        content.insert(
            "account_id".into(),
            serde_json::json!(clean_record_key(&s.account_id, "account")),
        );
        content.insert("name".into(), serde_json::json!(s.name));
        content.insert("start_date".into(), serde_json::json!(s.start_date));
        content.insert("end_date".into(), serde_json::json!(s.end_date));
        if let Some(cost) = s.cost_idr {
            content.insert("cost_idr".into(), serde_json::json!(cost));
        }
        if let Some(notes) = s.notes {
            content.insert("notes".into(), serde_json::json!(notes));
        }

        let key = clean_record_key(&s.id, "subscription");
        if !key.is_empty() {
            db.query("CREATE type::thing('subscription', $id) CONTENT $content")
                .bind(("id", key))
                .bind(("content", serde_json::Value::Object(content)))
                .await
                .map_err(|e| format!("Failed to restore subscription: {}", e))?;
        } else {
            let _: Option<Subscription> = db
                .create("subscription")
                .content(serde_json::Value::Object(content))
                .await
                .map_err(|e| format!("Failed to restore subscription: {}", e))?;
        }
        subscriptions_count += 1;
    }

    Ok(ImportBackupResult {
        backup_folder: String::new(),
        accounts: accounts_count,
        income: income_count,
        expenses: expenses_count,
        buffs: buffs_count,
        subscriptions: subscriptions_count,
    })
}
