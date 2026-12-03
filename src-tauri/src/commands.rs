use chrono::{DateTime, Local, NaiveDate, Utc};
use tauri::State;

use crate::db::{AppDataDir, AppDb, backup_db_dir, init_schema, seed_default_data};
use crate::models::{
    Account, BackupAccount, BackupBuff, BackupExpense, BackupIncome, BackupSubscription,
    BitFarmSummary, Buff, CreateAccountInput, CreateBuffInput, CreateExpenseInput,
    CreateIncomeInput, CreateSubscriptionInput, DatabaseBackup, Expense, ImportBackupResult,
    Income, RepairDatabaseResult, Settings, Subscription, UpdateAccountCategoryInput,
    UpdateAccountInput, UpdateBuffInput, UpdateExpenseInput, UpdateIncomeInput,
};

// ----------------- HELPERS -----------------

fn extract_key(raw: &str, table: &str) -> String {
    // 1. JSON payloads such as {"id":"..."} or {"id":{"String":"..."}}
    let parsed = serde_json::from_str::<serde_json::Value>(raw).ok();
    let inner = parsed
        .as_ref()
        .and_then(|val| val.get("id"))
        .and_then(|id_field| {
            id_field
                .as_str()
                .or_else(|| id_field.get("String").and_then(|v| v.as_str()))
        });
    if let Some(inner) = inner {
        return clean_key(inner, table);
    }
    clean_key(raw, table)
}

fn clean_key(raw: &str, table: &str) -> String {
    let prefix = format!("{}:", table);
    raw.trim()
        .trim_start_matches(prefix.as_str())
        .trim_matches(|c: char| c == '⟨' || c == '⟩' || c == '"' || c == '\'' || c.is_whitespace())
        .to_string()
}

fn validate_non_empty(value: &str, field: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        Err(format!("{field} is required"))
    } else {
        Ok(())
    }
}

fn validate_date(value: &str, field: &str) -> Result<(), String> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map(|_| ())
        .map_err(|_| format!("{field} must use YYYY-MM-DD format"))
}

fn validate_timestamp(value: &str, field: &str) -> Result<(), String> {
    DateTime::parse_from_rfc3339(value)
        .map(|_| ())
        .map_err(|_| format!("{field} must be a valid RFC3339 timestamp"))
}

fn validate_non_negative(value: f64, field: &str) -> Result<(), String> {
    if !value.is_finite() || value < 0.0 {
        Err(format!("{field} must be zero or greater"))
    } else {
        Ok(())
    }
}

fn validate_positive(value: f64, field: &str) -> Result<(), String> {
    if !value.is_finite() || value <= 0.0 {
        Err(format!("{field} must be greater than zero"))
    } else {
        Ok(())
    }
}

fn validate_period(value: &str) -> Result<(), String> {
    match value {
        "weekly" | "monthly" | "custom" => Ok(()),
        _ => Err("period must be weekly, monthly, or custom".to_string()),
    }
}

fn validate_category(value: &str) -> Result<(), String> {
    match value {
        "active" | "stock" | "banned" => Ok(()),
        _ => Err("category must be active, stock, or banned".to_string()),
    }
}

fn account_id_variants(key: &str) -> (String, String) {
    (format!("account:{}", key), format!("account:⟨{}⟩", key))
}

// ----------------- SUMMARY -----------------

#[tauri::command]
pub async fn get_summary(db: State<'_, AppDb>) -> Result<BitFarmSummary, String> {
    let income_list: Vec<Income> = db
        .select("income")
        .await
        .map_err(|e| format!("Failed to fetch income: {}", e))?;

    let expense_list: Vec<Expense> = db
        .select("expense")
        .await
        .map_err(|e| format!("Failed to fetch expenses: {}", e))?;

    let accounts: Vec<Account> = db
        .select("account")
        .await
        .map_err(|e| format!("Failed to fetch accounts: {}", e))?;

    let buffs: Vec<Buff> = db
        .select("buff")
        .await
        .map_err(|e| format!("Failed to fetch buffs: {}", e))?;

    let subs: Vec<Subscription> = db
        .select("subscription")
        .await
        .map_err(|e| format!("Failed to fetch subscriptions: {}", e))?;

    let settings: Vec<Settings> = db.select("settings").await.unwrap_or_default();

    let last_used_rate = settings
        .first()
        .and_then(|s| s.last_used_rate)
        .unwrap_or(15000.0);

    let mut total_bits = 0.0;
    let mut total_bits_sold = 0.0;
    let mut total_bits_unsold = 0.0;
    let mut total_income_idr = 0.0;
    for inc in income_list {
        total_bits += inc.bits;
        if let Some(rate) = inc.rate_per_million.filter(|r| *r > 0.0) {
            total_bits_sold += inc.bits;
            total_income_idr += (inc.bits / 1_000_000.0) * rate;
        } else {
            total_bits_unsold += inc.bits;
        }
    }

    let mut total_expenses_idr = 0.0;
    for exp in expense_list {
        total_expenses_idr += exp.amount_idr;
    }

    let net_profit_idr = total_income_idr - total_expenses_idr;
    let active_account = accounts.into_iter().find(|a| a.active);

    // Buffs expiring within 7 days (absolute instants, independent of timezone).
    let now = Utc::now();
    let seven_days_later = now + chrono::Duration::days(7);
    let mut expiring_buffs_count = 0;
    for b in buffs {
        if let Ok(exp_dt) = DateTime::parse_from_rfc3339(&b.expires_at) {
            let exp_utc = exp_dt.with_timezone(&Utc);
            if exp_utc > now && exp_utc <= seven_days_later {
                expiring_buffs_count += 1;
            }
        }
    }

    // Active subscriptions use the machine's local calendar date.
    let today_str = Local::now().format("%Y-%m-%d").to_string();
    let mut active_subscriptions_count = 0;
    for s in subs {
        if today_str >= s.start_date && today_str <= s.end_date {
            active_subscriptions_count += 1;
        }
    }

    Ok(BitFarmSummary {
        total_bits,
        total_bits_sold,
        total_bits_unsold,
        total_income_idr,
        total_expenses_idr,
        net_profit_idr,
        active_account,
        expiring_buffs_count,
        active_subscriptions_count,
        last_used_rate,
    })
}

// ----------------- ACCOUNTS -----------------

#[tauri::command]
pub async fn get_accounts(db: State<'_, AppDb>) -> Result<Vec<Account>, String> {
    let mut accounts: Vec<Account> = db
        .select("account")
        .await
        .map_err(|e| format!("Failed to fetch accounts: {}", e))?;

    accounts.sort_by(|a, b| b.active.cmp(&a.active).then(a.name.cmp(&b.name)));
    Ok(accounts)
}

#[tauri::command]
pub async fn create_account(
    db: State<'_, AppDb>,
    input: CreateAccountInput,
) -> Result<Account, String> {
    validate_non_empty(&input.name, "name")?;

    let now = Utc::now().to_rfc3339();
    let existing: Vec<Account> = db
        .select("account")
        .await
        .map_err(|e| format!("Failed to fetch accounts: {}", e))?;
    let is_first = existing.is_empty();
    let category = input.category.unwrap_or_else(|| "active".to_string());
    validate_category(&category)?;

    let mut content = serde_json::Map::new();
    content.insert("name".into(), serde_json::json!(input.name.trim()));
    if let Some(notes) = input.notes {
        content.insert("notes".into(), serde_json::json!(notes));
    }
    content.insert("category".into(), serde_json::json!(category));
    content.insert("active".into(), serde_json::json!(is_first));
    content.insert("created_at".into(), serde_json::json!(now));
    content.insert("updated_at".into(), serde_json::json!(now));

    let created: Option<Account> = db
        .create("account")
        .content(serde_json::Value::Object(content))
        .await
        .map_err(|e| format!("Failed to create account: {}", e))?;

    created.ok_or_else(|| "Failed to retrieve created account".to_string())
}

#[tauri::command]
pub async fn update_account(
    db: State<'_, AppDb>,
    input: UpdateAccountInput,
) -> Result<Account, String> {
    let key = extract_key(&input.id, "account");
    validate_non_empty(&key, "account id")?;
    validate_non_empty(&input.name, "name")?;
    validate_category(&input.category)?;

    let now = Utc::now().to_rfc3339();
    let trimmed_notes = input
        .notes
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty());

    let query = "UPDATE type::thing('account', $id) MERGE {
        name: $name,
        notes: $notes,
        category: $category,
        updated_at: $updated_at
    } RETURN AFTER";

    let mut response = db
        .query(query)
        .bind(("id", key))
        .bind(("name", input.name.trim().to_string()))
        .bind(("notes", trimmed_notes))
        .bind(("category", input.category))
        .bind(("updated_at", now))
        .await
        .map_err(|e| format!("Failed to update account: {}", e))?;

    let updated: Option<Account> = response.take(0).map_err(|e| e.to_string())?;
    updated.ok_or_else(|| "Failed to retrieve updated account".to_string())
}

#[tauri::command]
pub async fn update_account_category(
    db: State<'_, AppDb>,
    input: UpdateAccountCategoryInput,
) -> Result<Account, String> {
    let key = extract_key(&input.id, "account");
    validate_non_empty(&key, "account id")?;
    validate_category(&input.category)?;

    let now = Utc::now().to_rfc3339();
    let query = "UPDATE type::thing('account', $id) MERGE {
        category: $category,
        updated_at: $updated_at
    } RETURN AFTER";

    let mut response = db
        .query(query)
        .bind(("id", key))
        .bind(("category", input.category))
        .bind(("updated_at", now))
        .await
        .map_err(|e| format!("Failed to update account category: {}", e))?;

    let updated: Option<Account> = response.take(0).map_err(|e| e.to_string())?;
    updated.ok_or_else(|| "Failed to retrieve updated account".to_string())
}

#[tauri::command]
pub async fn delete_account(db: State<'_, AppDb>, id: String) -> Result<bool, String> {
    let key = extract_key(&id, "account");
    validate_non_empty(&key, "account id")?;
    let (prefixed, bracketed) = account_id_variants(&key);

    // Cascading delete to buffs and subscriptions.
    db.query("DELETE buff WHERE account_id IN [$id, $prefixed, $bracketed]")
        .bind(("id", key.clone()))
        .bind(("prefixed", prefixed.clone()))
        .bind(("bracketed", bracketed.clone()))
        .await
        .map_err(|e| format!("Failed to delete account buffs: {}", e))?;

    db.query("DELETE subscription WHERE account_id IN [$id, $prefixed, $bracketed]")
        .bind(("id", key.clone()))
        .bind(("prefixed", prefixed))
        .bind(("bracketed", bracketed))
        .await
        .map_err(|e| format!("Failed to delete account subscriptions: {}", e))?;

    db.query("DELETE type::thing('account', $id)")
        .bind(("id", key))
        .await
        .map_err(|e| format!("Failed to delete account: {}", e))?;

    Ok(true)
}

// ----------------- INCOME -----------------

#[tauri::command]
pub async fn get_income_list(db: State<'_, AppDb>) -> Result<Vec<Income>, String> {
    let mut response = db
        .query("SELECT * FROM income ORDER BY date DESC, created_at DESC")
        .await
        .map_err(|e| e.to_string())?;

    let list: Vec<Income> = response.take(0).map_err(|e| e.to_string())?;
    Ok(list)
}

#[tauri::command]
pub async fn create_income(
    db: State<'_, AppDb>,
    input: CreateIncomeInput,
) -> Result<Income, String> {
    validate_date(&input.date, "date")?;
    validate_positive(input.bits, "bits")?;
    if let Some(rate) = input.rate_per_million {
        validate_non_negative(rate, "rate_per_million")?;
    }

    let now = Utc::now().to_rfc3339();

    let mut content = serde_json::Map::new();
    content.insert("date".into(), serde_json::json!(input.date));
    if let Some(session) = input.session_label {
        content.insert("session_label".into(), serde_json::json!(session));
    }
    content.insert("bits".into(), serde_json::json!(input.bits));
    if let Some(rate) = input.rate_per_million {
        content.insert("rate_per_million".into(), serde_json::json!(rate));
    }
    if let Some(notes) = input.notes {
        content.insert("notes".into(), serde_json::json!(notes));
    }
    content.insert("created_at".into(), serde_json::json!(now));

    let created: Option<Income> = db
        .create("income")
        .content(serde_json::Value::Object(content))
        .await
        .map_err(|e| format!("Failed to log income: {}", e))?;

    if let Some(rate) = input.rate_per_million.filter(|rate| *rate > 0.0) {
        db.query("UPDATE settings SET last_used_rate = $rate")
            .bind(("rate", rate))
            .await
            .map_err(|e| format!("Failed to update last used rate: {}", e))?;
    }

    created.ok_or_else(|| "Failed to retrieve logged income".to_string())
}

#[tauri::command]
pub async fn update_income(
    db: State<'_, AppDb>,
    input: UpdateIncomeInput,
) -> Result<Income, String> {
    let key = extract_key(&input.id, "income");
    validate_non_empty(&key, "income id")?;
    validate_date(&input.date, "date")?;
    validate_positive(input.bits, "bits")?;
    if let Some(rate) = input.rate_per_million {
        validate_non_negative(rate, "rate_per_million")?;
    }

    let query = "UPDATE type::thing('income', $id) MERGE {
        date: $date,
        session_label: $session_label,
        bits: $bits,
        rate_per_million: $rate_per_million,
        notes: $notes
    } RETURN AFTER";

    let mut response = db
        .query(query)
        .bind(("id", key))
        .bind(("date", input.date))
        .bind(("session_label", input.session_label))
        .bind(("bits", input.bits))
        .bind(("rate_per_million", input.rate_per_million))
        .bind(("notes", input.notes))
        .await
        .map_err(|e| format!("Failed to update income: {}", e))?;

    let updated: Option<Income> = response.take(0).map_err(|e| e.to_string())?;

    if let Some(rate) = input.rate_per_million.filter(|rate| *rate > 0.0) {
        db.query("UPDATE settings SET last_used_rate = $rate")
            .bind(("rate", rate))
            .await
            .map_err(|e| format!("Failed to update last used rate: {}", e))?;
    }

    updated.ok_or_else(|| "Failed to retrieve updated income".to_string())
}

#[tauri::command]
pub async fn delete_income(db: State<'_, AppDb>, id: String) -> Result<bool, String> {
    let key = extract_key(&id, "income");
    validate_non_empty(&key, "income id")?;
    db.query("DELETE type::thing('income', $id)")
        .bind(("id", key))
        .await
        .map_err(|e| format!("Failed to delete income: {}", e))?;

    Ok(true)
}

// ----------------- EXPENSES -----------------

#[tauri::command]
pub async fn get_expenses_list(db: State<'_, AppDb>) -> Result<Vec<Expense>, String> {
    let mut response = db
        .query("SELECT * FROM expense ORDER BY date DESC, created_at DESC")
        .await
        .map_err(|e| e.to_string())?;

    let list: Vec<Expense> = response.take(0).map_err(|e| e.to_string())?;
    Ok(list)
}

#[tauri::command]
pub async fn create_expense(
    db: State<'_, AppDb>,
    input: CreateExpenseInput,
) -> Result<Expense, String> {
    validate_date(&input.date, "date")?;
    validate_non_empty(&input.label, "label")?;
    validate_non_negative(input.amount_idr, "amount_idr")?;

    let now = Utc::now().to_rfc3339();

    let mut content = serde_json::Map::new();
    content.insert("date".into(), serde_json::json!(input.date));
    content.insert("label".into(), serde_json::json!(input.label.trim()));
    content.insert("amount_idr".into(), serde_json::json!(input.amount_idr));
    if let Some(notes) = input.notes {
        content.insert("notes".into(), serde_json::json!(notes));
    }
    content.insert("created_at".into(), serde_json::json!(now));

    let created: Option<Expense> = db
        .create("expense")
        .content(serde_json::Value::Object(content))
        .await
        .map_err(|e| format!("Failed to log expense: {}", e))?;

    created.ok_or_else(|| "Failed to retrieve logged expense".to_string())
}

#[tauri::command]
pub async fn update_expense(
    db: State<'_, AppDb>,
    input: UpdateExpenseInput,
) -> Result<Expense, String> {
    let key = extract_key(&input.id, "expense");
    validate_non_empty(&key, "expense id")?;
    validate_date(&input.date, "date")?;
    validate_non_empty(&input.label, "label")?;
    validate_non_negative(input.amount_idr, "amount_idr")?;

    let query = "UPDATE type::thing('expense', $id) MERGE {
        date: $date,
        label: $label,
        amount_idr: $amount_idr,
        notes: $notes
    } RETURN AFTER";

    let mut response = db
        .query(query)
        .bind(("id", key))
        .bind(("date", input.date))
        .bind(("label", input.label.trim().to_string()))
        .bind(("amount_idr", input.amount_idr))
        .bind(("notes", input.notes))
        .await
        .map_err(|e| format!("Failed to update expense: {}", e))?;

    let updated: Option<Expense> = response.take(0).map_err(|e| e.to_string())?;
    updated.ok_or_else(|| "Failed to retrieve updated expense".to_string())
}

#[tauri::command]
pub async fn delete_expense(db: State<'_, AppDb>, id: String) -> Result<bool, String> {
    let key = extract_key(&id, "expense");
    validate_non_empty(&key, "expense id")?;
    db.query("DELETE type::thing('expense', $id)")
        .bind(("id", key))
        .await
        .map_err(|e| format!("Failed to delete expense: {}", e))?;

    Ok(true)
}

// ----------------- BUFFS -----------------

#[tauri::command]
pub async fn get_buffs(
    db: State<'_, AppDb>,
    account_id: Option<String>,
) -> Result<Vec<Buff>, String> {
    let mut response = if let Some(ref aid) = account_id {
        let key = extract_key(aid, "account");
        validate_non_empty(&key, "account id")?;
        let (prefixed, bracketed) = account_id_variants(&key);
        db.query(
            "SELECT * FROM buff WHERE account_id IN [$id, $prefixed, $bracketed] ORDER BY expires_at ASC",
        )
        .bind(("id", key))
        .bind(("prefixed", prefixed))
        .bind(("bracketed", bracketed))
        .await
        .map_err(|e| e.to_string())?
    } else {
        db.query("SELECT * FROM buff ORDER BY expires_at ASC")
            .await
            .map_err(|e| e.to_string())?
    };

    let buffs: Vec<Buff> = response.take(0).map_err(|e| e.to_string())?;
    Ok(buffs)
}

pub async fn create_buff_impl(db: &AppDb, input: CreateBuffInput) -> Result<Buff, String> {
    let clean_aid = extract_key(&input.account_id, "account");
    validate_non_empty(&clean_aid, "account id")?;
    validate_non_empty(&input.name, "name")?;
    validate_period(&input.period)?;
    validate_timestamp(&input.started_at, "started_at")?;
    validate_timestamp(&input.expires_at, "expires_at")?;
    if let Some(cost) = input.cost_idr {
        validate_non_negative(cost, "cost_idr")?;
    }

    let mut content = serde_json::Map::new();
    content.insert("account_id".into(), serde_json::json!(clean_aid));
    content.insert("name".into(), serde_json::json!(input.name.trim()));
    content.insert("period".into(), serde_json::json!(input.period));
    content.insert("started_at".into(), serde_json::json!(input.started_at));
    content.insert("expires_at".into(), serde_json::json!(input.expires_at));
    if let Some(cost) = input.cost_idr {
        content.insert("cost_idr".into(), serde_json::json!(cost));
    }
    if let Some(notes) = input.notes {
        content.insert("notes".into(), serde_json::json!(notes));
    }

    let created: Option<Buff> = db
        .create("buff")
        .content(serde_json::Value::Object(content))
        .await
        .map_err(|e| format!("Failed to create buff: {}", e))?;

    created.ok_or_else(|| "Failed to retrieve created buff".to_string())
}

#[tauri::command]
pub async fn create_buff(db: State<'_, AppDb>, input: CreateBuffInput) -> Result<Buff, String> {
    create_buff_impl(&db, input).await
}

#[tauri::command]
pub async fn update_buff(db: State<'_, AppDb>, input: UpdateBuffInput) -> Result<Buff, String> {
    let key = extract_key(&input.id, "buff");
    validate_non_empty(&key, "buff id")?;
    validate_non_empty(&input.name, "name")?;
    validate_period(&input.period)?;
    validate_timestamp(&input.expires_at, "expires_at")?;
    if let Some(cost) = input.cost_idr {
        validate_non_negative(cost, "cost_idr")?;
    }

    let query = "UPDATE type::thing('buff', $id) SET name = $name, period = $period, expires_at = $expires_at, cost_idr = $cost_idr RETURN AFTER";
    let mut resp = db
        .query(query)
        .bind(("id", key))
        .bind(("name", input.name.trim().to_string()))
        .bind(("period", input.period))
        .bind(("expires_at", input.expires_at))
        .bind(("cost_idr", input.cost_idr))
        .await
        .map_err(|e| e.to_string())?;

    let updated: Option<Buff> = resp.take(0).map_err(|e| e.to_string())?;
    updated.ok_or_else(|| "Failed to update buff".to_string())
}

#[tauri::command]
pub async fn delete_buff(db: State<'_, AppDb>, id: String) -> Result<bool, String> {
    let key = extract_key(&id, "buff");
    validate_non_empty(&key, "buff id")?;
    db.query("DELETE type::thing('buff', $id)")
        .bind(("id", key))
        .await
        .map_err(|e| format!("Failed to delete buff: {}", e))?;

    Ok(true)
}

// ----------------- SUBSCRIPTIONS -----------------

#[tauri::command]
pub async fn get_subscriptions(
    db: State<'_, AppDb>,
    account_id: Option<String>,
) -> Result<Vec<Subscription>, String> {
    let mut response = if let Some(ref aid) = account_id {
        let key = extract_key(aid, "account");
        validate_non_empty(&key, "account id")?;
        let (prefixed, bracketed) = account_id_variants(&key);
        db.query(
            "SELECT * FROM subscription WHERE account_id IN [$id, $prefixed, $bracketed] ORDER BY end_date ASC",
        )
        .bind(("id", key))
        .bind(("prefixed", prefixed))
        .bind(("bracketed", bracketed))
        .await
        .map_err(|e| e.to_string())?
    } else {
        db.query("SELECT * FROM subscription ORDER BY end_date ASC")
            .await
            .map_err(|e| e.to_string())?
    };

    let subs: Vec<Subscription> = response.take(0).map_err(|e| e.to_string())?;
    Ok(subs)
}

#[tauri::command]
pub async fn create_subscription(
    db: State<'_, AppDb>,
    input: CreateSubscriptionInput,
) -> Result<Subscription, String> {
    let clean_aid = extract_key(&input.account_id, "account");
    validate_non_empty(&clean_aid, "account id")?;
    validate_non_empty(&input.name, "name")?;
    validate_date(&input.start_date, "start_date")?;
    validate_date(&input.end_date, "end_date")?;
    if input.start_date > input.end_date {
        return Err("start_date must be before or equal to end_date".to_string());
    }
    if let Some(cost) = input.cost_idr {
        validate_non_negative(cost, "cost_idr")?;
    }

    // Upsert: one subscription record per account.
    let (prefixed, bracketed) = account_id_variants(&clean_aid);
    let mut check_resp = db
        .query(
            "SELECT * FROM subscription WHERE account_id IN [$id, $prefixed, $bracketed] LIMIT 1",
        )
        .bind(("id", clean_aid.clone()))
        .bind(("prefixed", prefixed))
        .bind(("bracketed", bracketed))
        .await
        .map_err(|e| e.to_string())?;
    let existing: Vec<Subscription> = check_resp.take(0).map_err(|e| e.to_string())?;

    if let Some(sub_id) = existing.first().and_then(|sub| sub.id.as_ref()) {
        let sub_key = extract_key(&sub_id.to_string(), "subscription");
        let mut resp = db
            .query(
                "UPDATE type::thing('subscription', $id) SET name = $name, start_date = $start_date, end_date = $end_date, cost_idr = $cost_idr, notes = $notes RETURN AFTER",
            )
            .bind(("id", sub_key))
            .bind(("name", input.name.trim().to_string()))
            .bind(("start_date", input.start_date.clone()))
            .bind(("end_date", input.end_date.clone()))
            .bind(("cost_idr", input.cost_idr))
            .bind(("notes", input.notes.clone()))
            .await
            .map_err(|e| e.to_string())?;

        let updated: Option<Subscription> = resp.take(0).map_err(|e| e.to_string())?;
        if let Some(u) = updated {
            return Ok(u);
        }
    }

    let mut content = serde_json::Map::new();
    content.insert("account_id".into(), serde_json::json!(clean_aid));
    content.insert("name".into(), serde_json::json!(input.name.trim()));
    content.insert("start_date".into(), serde_json::json!(input.start_date));
    content.insert("end_date".into(), serde_json::json!(input.end_date));
    if let Some(cost) = input.cost_idr {
        content.insert("cost_idr".into(), serde_json::json!(cost));
    }
    if let Some(notes) = input.notes {
        content.insert("notes".into(), serde_json::json!(notes));
    }

    let created: Option<Subscription> = db
        .create("subscription")
        .content(serde_json::Value::Object(content))
        .await
        .map_err(|e| format!("Failed to create subscription: {}", e))?;

    created.ok_or_else(|| "Failed to retrieve created subscription".to_string())
}

#[tauri::command]
pub async fn delete_subscription(db: State<'_, AppDb>, id: String) -> Result<bool, String> {
    let key = extract_key(&id, "subscription");
    validate_non_empty(&key, "subscription id")?;
    db.query("DELETE type::thing('subscription', $id)")
        .bind(("id", key))
        .await
        .map_err(|e| format!("Failed to delete subscription: {}", e))?;

    Ok(true)
}

// ----------------- DATABASE RECOVERY & JSON BACKUP -----------------

fn record_id_key(rid: &Option<surrealdb::RecordId>) -> String {
    match rid {
        Some(r) => r.key().to_string(),
        None => String::new(),
    }
}

#[tauri::command]
pub async fn repair_corrupted_accounts(
    db: State<'_, AppDb>,
    app_data_dir: State<'_, AppDataDir>,
) -> Result<RepairDatabaseResult, String> {
    let backup_folder = backup_db_dir(&app_data_dir.0)?;

    // Collect referenced account keys from buffs & subscriptions before resetting the corrupted account table.
    let buffs: Vec<Buff> = db.select("buff").await.unwrap_or_default();
    let subs: Vec<Subscription> = db.select("subscription").await.unwrap_or_default();

    let mut referenced_keys: Vec<String> = Vec::new();
    for b in buffs {
        let k = clean_key(&b.account_id, "account");
        if !k.is_empty() && !referenced_keys.contains(&k) {
            referenced_keys.push(k);
        }
    }
    for s in subs {
        let k = clean_key(&s.account_id, "account");
        if !k.is_empty() && !referenced_keys.contains(&k) {
            referenced_keys.push(k);
        }
    }

    // Drop the corrupted account table and its index, then re-initialize schema cleanly.
    db.query("REMOVE TABLE IF EXISTS account;")
        .await
        .map_err(|e| format!("Failed to reset corrupted account table: {}", e))?;

    init_schema(&db)
        .await
        .map_err(|e| format!("Failed to re-initialize schema: {}", e))?;

    let mut restored_accounts = 0usize;
    let now = Utc::now().to_rfc3339();
    for (idx, key) in referenced_keys.into_iter().enumerate() {
        let mut content = serde_json::Map::new();
        content.insert(
            "name".into(),
            serde_json::json!(format!("Recovered Bot-{:02}", idx + 1)),
        );
        content.insert(
            "notes".into(),
            serde_json::json!("Auto-recovered after storage repair"),
        );
        content.insert("category".into(), serde_json::json!("active"));
        content.insert("active".into(), serde_json::json!(idx == 0));
        content.insert("created_at".into(), serde_json::json!(now.clone()));
        content.insert("updated_at".into(), serde_json::json!(now.clone()));

        let res = db
            .query("CREATE type::thing('account', $id) CONTENT $content")
            .bind(("id", key))
            .bind(("content", serde_json::Value::Object(content)))
            .await;
        if res.is_ok() {
            restored_accounts += 1;
        }
    }

    if restored_accounts == 0 {
        seed_default_data(&db)
            .await
            .map_err(|e| format!("Failed to seed default account: {}", e))?;
        restored_accounts = 1;
    }

    Ok(RepairDatabaseResult {
        backup_folder,
        restored_accounts,
    })
}

#[tauri::command]
pub async fn export_backup_json(db: State<'_, AppDb>) -> Result<DatabaseBackup, String> {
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

#[tauri::command]
pub async fn import_backup_json(
    db: State<'_, AppDb>,
    app_data_dir: State<'_, AppDataDir>,
    backup: DatabaseBackup,
) -> Result<ImportBackupResult, String> {
    if backup.version == 0 {
        return Err("Invalid backup file format (version must be >= 1)".to_string());
    }

    // Always create a safety backup of the current DB before replacing data.
    let backup_folder = backup_db_dir(&app_data_dir.0)?;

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
        content.insert("active".into(), serde_json::json!(a.active));
        content.insert("created_at".into(), serde_json::json!(a.created_at));
        content.insert("updated_at".into(), serde_json::json!(a.updated_at));

        let key = clean_key(&a.id, "account");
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
        if let Some(notes) = i.notes {
            content.insert("notes".into(), serde_json::json!(notes));
        }
        content.insert("created_at".into(), serde_json::json!(i.created_at));

        let key = clean_key(&i.id, "income");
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

        let key = clean_key(&e.id, "expense");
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
            serde_json::json!(clean_key(&b.account_id, "account")),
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

        let key = clean_key(&b.id, "buff");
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
            serde_json::json!(clean_key(&s.account_id, "account")),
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

        let key = clean_key(&s.id, "subscription");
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
        backup_folder,
        accounts: accounts_count,
        income: income_count,
        expenses: expenses_count,
        buffs: buffs_count,
        subscriptions: subscriptions_count,
    })
}
