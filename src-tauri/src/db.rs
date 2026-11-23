use std::path::{Path, PathBuf};

use surrealdb::Surreal;
use surrealdb::engine::local::{Db, SurrealKv};

use crate::models::{Account, Settings};

pub type AppDb = Surreal<Db>;

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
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

pub async fn init_db(app_data_dir: PathBuf) -> Result<AppDb, String> {
    std::fs::create_dir_all(&app_data_dir)
        .map_err(|e| format!("Failed to create app data directory: {}", e))?;

    let db_path = app_data_dir.join("superfarmledger_surreal.db");

    // Seamless migration: If new DB does not exist, check for legacy DB and copy it
    if !db_path.exists() {
        let local_old = app_data_dir.join("digimon_farm_surreal.db");
        if local_old.exists() {
            let _ = copy_dir_all(&local_old, &db_path);
        } else if let Some(parent) = app_data_dir.parent() {
            let prev_old = parent
                .join("com.gamefarm.ledger")
                .join("digimon_farm_surreal.db");
            if prev_old.exists() {
                let _ = copy_dir_all(&prev_old, &db_path);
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

    seed_default_data(&db)
        .await
        .map_err(|e| format!("Failed to seed initial data: {}", e))?;

    Ok(db)
}

async fn init_schema(db: &AppDb) -> Result<(), Box<surrealdb::Error>> {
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
        DEFINE FIELD IF NOT EXISTS active ON TABLE account TYPE bool;
        DEFINE FIELD IF NOT EXISTS created_at ON TABLE account TYPE string;
        DEFINE FIELD IF NOT EXISTS updated_at ON TABLE account TYPE string;

        DEFINE TABLE IF NOT EXISTS income SCHEMAFULL;
        DEFINE FIELD IF NOT EXISTS date ON TABLE income TYPE string;
        DEFINE FIELD OVERWRITE session_label ON TABLE income TYPE option<string | null>;
        DEFINE FIELD IF NOT EXISTS bits ON TABLE income TYPE number;
        DEFINE FIELD OVERWRITE rate_per_million ON TABLE income TYPE option<number | null>;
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

    // Migrate legacy accounts that predate the category field.
    db.query("UPDATE account SET category = 'active' WHERE category IS NONE OR category = NULL;")
        .await?;

    Ok(())
}

async fn seed_default_data(db: &AppDb) -> Result<(), Box<surrealdb::Error>> {
    // Seed default settings if empty.
    let settings: Vec<Settings> = db.select("settings").await?;
    if settings.is_empty() {
        let _: Option<Settings> = db
            .create("settings")
            .content(serde_json::json!({
                "farm_name": "Digimon Super Rumble Bit Farm",
                "last_used_rate": 15000.0,
            }))
            .await?;
    }

    // Seed a default account if the ledger is empty.
    let accounts: Vec<Account> = db.select("account").await?;
    if accounts.is_empty() {
        let now = chrono::Utc::now().to_rfc3339();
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

    Ok(())
}
