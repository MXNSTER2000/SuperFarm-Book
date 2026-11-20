use std::path::PathBuf;
use surrealdb::engine::local::{Db, SurrealKv};
use surrealdb::Surreal;
use crate::models::{Account, Settings};

pub type AppDb = Surreal<Db>;

pub async fn init_db(app_data_dir: PathBuf) -> Result<AppDb, String> {
    let _ = std::fs::create_dir_all(&app_data_dir);
    let db_path = app_data_dir.join("digimon_farm_surreal.db");
    let path_str = db_path.to_str().unwrap_or("digimon_farm_surreal.db");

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

async fn init_schema(db: &AppDb) -> Result<(), surrealdb::Error> {
    // Drop obsolete schema fields that may cause constraint failures on existing databases
    let _ = db.query("REMOVE FIELD duration_minutes ON TABLE buff;").await;
    let _ = db.query("REMOVE FIELD IF EXISTS duration_minutes ON TABLE buff;").await;

    // Define category field on account and migrate existing records
    let _ = db.query("DEFINE FIELD IF NOT EXISTS category ON TABLE account TYPE option<string>;").await;
    let _ = db.query("UPDATE account SET category = 'active' WHERE category IS NONE OR category = NULL;").await;

    let schema_query = r#"
        DEFINE TABLE IF NOT EXISTS settings SCHEMAFULL;
        DEFINE FIELD IF NOT EXISTS farm_name ON TABLE settings TYPE string;
        DEFINE FIELD IF NOT EXISTS last_used_rate ON TABLE settings TYPE option<number>;

        DEFINE TABLE IF NOT EXISTS account SCHEMAFULL;
        DEFINE FIELD IF NOT EXISTS name ON TABLE account TYPE string;
        DEFINE FIELD IF NOT EXISTS notes ON TABLE account TYPE option<string>;
        DEFINE FIELD IF NOT EXISTS category ON TABLE account TYPE option<string>;
        DEFINE FIELD IF NOT EXISTS active ON TABLE account TYPE bool;
        DEFINE FIELD IF NOT EXISTS created_at ON TABLE account TYPE string;
        DEFINE FIELD IF NOT EXISTS updated_at ON TABLE account TYPE string;

        DEFINE TABLE IF NOT EXISTS income SCHEMAFULL;
        DEFINE FIELD IF NOT EXISTS date ON TABLE income TYPE string;
        DEFINE FIELD IF NOT EXISTS session_label ON TABLE income TYPE option<string>;
        DEFINE FIELD IF NOT EXISTS bits ON TABLE income TYPE number;
        DEFINE FIELD OVERWRITE rate_per_million ON TABLE income TYPE option<number>;
        DEFINE FIELD IF NOT EXISTS notes ON TABLE income TYPE option<string>;
        DEFINE FIELD IF NOT EXISTS created_at ON TABLE income TYPE string;

        DEFINE TABLE IF NOT EXISTS expense SCHEMAFULL;
        DEFINE FIELD IF NOT EXISTS date ON TABLE expense TYPE string;
        DEFINE FIELD IF NOT EXISTS label ON TABLE expense TYPE string;
        DEFINE FIELD IF NOT EXISTS amount_idr ON TABLE expense TYPE number;
        DEFINE FIELD IF NOT EXISTS notes ON TABLE expense TYPE option<string>;
        DEFINE FIELD IF NOT EXISTS created_at ON TABLE expense TYPE string;

        DEFINE TABLE IF NOT EXISTS buff SCHEMAFULL;
        DEFINE FIELD IF NOT EXISTS account_id ON TABLE buff TYPE string;
        DEFINE FIELD IF NOT EXISTS name ON TABLE buff TYPE string;
        DEFINE FIELD IF NOT EXISTS period ON TABLE buff TYPE string;
        DEFINE FIELD IF NOT EXISTS started_at ON TABLE buff TYPE string;
        DEFINE FIELD IF NOT EXISTS expires_at ON TABLE buff TYPE string;
        DEFINE FIELD IF NOT EXISTS cost_idr ON TABLE buff TYPE option<number>;
        DEFINE FIELD IF NOT EXISTS notes ON TABLE buff TYPE option<string>;

        DEFINE TABLE IF NOT EXISTS subscription SCHEMAFULL;
        DEFINE FIELD IF NOT EXISTS account_id ON TABLE subscription TYPE string;
        DEFINE FIELD IF NOT EXISTS name ON TABLE subscription TYPE string;
        DEFINE FIELD IF NOT EXISTS start_date ON TABLE subscription TYPE string;
        DEFINE FIELD IF NOT EXISTS end_date ON TABLE subscription TYPE string;
        DEFINE FIELD IF NOT EXISTS cost_idr ON TABLE subscription TYPE option<number>;
        DEFINE FIELD IF NOT EXISTS notes ON TABLE subscription TYPE option<string>;
    "#;

    db.query(schema_query).await?;
    Ok(())
}

async fn seed_default_data(db: &AppDb) -> Result<(), surrealdb::Error> {
    // Seed default settings if empty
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

    // Seed default active account if empty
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
