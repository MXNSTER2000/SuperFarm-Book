use chrono::{DateTime, Utc};
use tauri::State;
use crate::db::AppDb;
use crate::models::{
    Account, BitFarmSummary, Buff, CreateAccountInput, CreateBuffInput, CreateExpenseInput,
    CreateIncomeInput, CreateSubscriptionInput, Expense, Income, Settings, Subscription,
    UpdateAccountCategoryInput, UpdateBuffInput, UpdateExpenseInput, UpdateIncomeInput,
};

fn extract_key(raw: &str, table: &str) -> String {
    // 1. If it's a JSON string like {"id":"...", "tb":"..."} or {"id":{"String":"..."}}
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) {
        if let Some(id_field) = val.get("id") {
            if let Some(s) = id_field.as_str() {
                return s.trim_matches('⟨').trim_matches('⟩').to_string();
            } else if let Some(s) = id_field.get("String").and_then(|v| v.as_str()) {
                return s.trim_matches('⟨').trim_matches('⟩').to_string();
            }
        }
    }
    // 2. If it's a string like "account:xyz" or "⟨xyz⟩" or "xyz"
    let prefix = format!("{}:", table);
    let s = raw.trim_start_matches(&prefix);
    s.trim_matches('⟨').trim_matches('⟩').trim_matches('"').to_string()
}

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

    let settings: Vec<Settings> = db
        .select("settings")
        .await
        .unwrap_or_default();

    let last_used_rate = settings
        .first()
        .and_then(|s| s.last_used_rate)
        .unwrap_or(15000.0);

    let mut total_bits = 0.0;
    let mut total_income_idr = 0.0;
    for inc in income_list {
        total_bits += inc.bits;
        if let Some(rate) = inc.rate_per_million {
            total_income_idr += (inc.bits / 1_000_000.0) * rate;
        }
    }

    let mut total_expenses_idr = 0.0;
    for exp in expense_list {
        total_expenses_idr += exp.amount_idr;
    }

    let net_profit_idr = total_income_idr - total_expenses_idr;
    let active_account = accounts.into_iter().find(|a| a.active);

    // Buffs expiring within 7 days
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

    // Active subscriptions
    let today_str = now.format("%Y-%m-%d").to_string();
    let mut active_subscriptions_count = 0;
    for s in subs {
        if today_str >= s.start_date && today_str <= s.end_date {
            active_subscriptions_count += 1;
        }
    }

    Ok(BitFarmSummary {
        total_bits,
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
    let now = Utc::now().to_rfc3339();
    let existing: Vec<Account> = db.select("account").await.unwrap_or_default();
    let is_first = existing.is_empty();
    let category = input.category.unwrap_or_else(|| "active".to_string());

    let created: Option<Account> = db
        .create("account")
        .content(serde_json::json!({
            "name": input.name,
            "notes": input.notes,
            "category": category,
            "active": is_first,
            "created_at": now,
            "updated_at": now,
        }))
        .await
        .map_err(|e| format!("Failed to create account: {}", e))?;

    created.ok_or_else(|| "Failed to retrieve created account".to_string())
}

#[tauri::command]
pub async fn update_account_category(
    db: State<'_, AppDb>,
    input: UpdateAccountCategoryInput,
) -> Result<Account, String> {
    let key = extract_key(&input.id, "account");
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
pub async fn set_active_account(db: State<'_, AppDb>, id: String) -> Result<bool, String> {
    let key = extract_key(&id, "account");
    db.query("UPDATE account SET active = false")
        .await
        .map_err(|e| e.to_string())?;

    let update_query = format!("UPDATE type::thing('account', '{}') SET active = true", key);
    db.query(update_query).await.map_err(|e| e.to_string())?;

    Ok(true)
}

#[tauri::command]
pub async fn delete_account(db: State<'_, AppDb>, id: String) -> Result<bool, String> {
    let key = extract_key(&id, "account");

    // Cascading delete to buffs and subscriptions
    let del_buffs = format!(
        "DELETE buff WHERE account_id = '{}' OR account_id = 'account:{}'",
        key, key
    );
    let _ = db.query(del_buffs).await;

    let del_subs = format!(
        "DELETE subscription WHERE account_id = '{}' OR account_id = 'account:{}'",
        key, key
    );
    let _ = db.query(del_subs).await;

    let del_query = format!("DELETE type::thing('account', '{}')", key);
    db.query(del_query)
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
    let now = Utc::now().to_rfc3339();

    let created: Option<Income> = db
        .create("income")
        .content(serde_json::json!({
            "date": input.date,
            "session_label": input.session_label,
            "bits": input.bits,
            "rate_per_million": input.rate_per_million,
            "notes": input.notes,
            "created_at": now,
        }))
        .await
        .map_err(|e| format!("Failed to log income: {}", e))?;

    // Update last_used_rate in settings if provided
    if let Some(rate) = input.rate_per_million {
        if rate > 0.0 {
            let update_rate_query = format!(
                "UPDATE settings SET last_used_rate = {}",
                rate
            );
            let _ = db.query(update_rate_query).await;
        }
    }

    created.ok_or_else(|| "Failed to retrieve logged income".to_string())
}

#[tauri::command]
pub async fn update_income(
    db: State<'_, AppDb>,
    input: UpdateIncomeInput,
) -> Result<Income, String> {
    let key = extract_key(&input.id, "income");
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

    // Update last_used_rate in settings if provided
    if let Some(rate) = input.rate_per_million {
        if rate > 0.0 {
            let update_rate_query = format!("UPDATE settings SET last_used_rate = {}", rate);
            let _ = db.query(update_rate_query).await;
        }
    }

    updated.ok_or_else(|| "Failed to retrieve updated income".to_string())
}

#[tauri::command]
pub async fn delete_income(db: State<'_, AppDb>, id: String) -> Result<bool, String> {
    let key = extract_key(&id, "income");
    let del_query = format!("DELETE type::thing('income', '{}')", key);
    db.query(del_query)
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
    let now = Utc::now().to_rfc3339();

    let created: Option<Expense> = db
        .create("expense")
        .content(serde_json::json!({
            "date": input.date,
            "label": input.label,
            "amount_idr": input.amount_idr,
            "notes": input.notes,
            "created_at": now,
        }))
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
        .bind(("label", input.label))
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
    let del_query = format!("DELETE type::thing('expense', '{}')", key);
    db.query(del_query)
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
    let query = if let Some(ref aid) = account_id {
        let key = extract_key(aid, "account");
        format!("SELECT * FROM buff WHERE account_id = '{}' OR account_id = 'account:{}' ORDER BY expires_at ASC", key, key)
    } else {
        "SELECT * FROM buff ORDER BY expires_at ASC".to_string()
    };

    let mut response = db.query(query).await.map_err(|e| e.to_string())?;
    let buffs: Vec<Buff> = response.take(0).map_err(|e| e.to_string())?;
    Ok(buffs)
}

#[tauri::command]
pub async fn create_buff(db: State<'_, AppDb>, input: CreateBuffInput) -> Result<Buff, String> {
    let clean_aid = extract_key(&input.account_id, "account");
    let duration_mins: i64 = if input.period == "weekly" {
        7 * 24 * 60
    } else if input.period == "monthly" {
        30 * 24 * 60
    } else {
        0
    };

    let created: Option<Buff> = db
        .create("buff")
        .content(serde_json::json!({
            "account_id": clean_aid,
            "name": input.name,
            "period": input.period,
            "started_at": input.started_at,
            "expires_at": input.expires_at,
            "duration_minutes": duration_mins,
            "cost_idr": input.cost_idr,
            "notes": input.notes,
        }))
        .await
        .map_err(|e| format!("Failed to create buff: {}", e))?;

    created.ok_or_else(|| "Failed to retrieve created buff".to_string())
}

#[tauri::command]
pub async fn update_buff(db: State<'_, AppDb>, input: UpdateBuffInput) -> Result<Buff, String> {
    let key = extract_key(&input.id, "buff");
    let query = format!(
        "UPDATE type::thing('buff', '{}') SET name = $name, period = $period, expires_at = $expires_at, cost_idr = $cost_idr",
        key
    );
    let mut resp = db
        .query(query)
        .bind(("name", input.name))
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
    let del_query = format!("DELETE type::thing('buff', '{}')", key);
    let _ = db.query(del_query).await;
    let del_fallback = format!(
        "DELETE buff WHERE id = buff:⟨{}⟩ OR id = 'buff:{}' OR id = '{}'",
        key, key, key
    );
    let _ = db.query(del_fallback).await;
    Ok(true)
}

// ----------------- SUBSCRIPTIONS -----------------

#[tauri::command]
pub async fn get_subscriptions(
    db: State<'_, AppDb>,
    account_id: Option<String>,
) -> Result<Vec<Subscription>, String> {
    let query = if let Some(ref aid) = account_id {
        let key = extract_key(aid, "account");
        format!("SELECT * FROM subscription WHERE account_id = '{}' OR account_id = 'account:{}' ORDER BY end_date ASC", key, key)
    } else {
        "SELECT * FROM subscription ORDER BY end_date ASC".to_string()
    };

    let mut response = db.query(query).await.map_err(|e| e.to_string())?;
    let subs: Vec<Subscription> = response.take(0).map_err(|e| e.to_string())?;
    Ok(subs)
}

#[tauri::command]
pub async fn create_subscription(
    db: State<'_, AppDb>,
    input: CreateSubscriptionInput,
) -> Result<Subscription, String> {
    let clean_aid = extract_key(&input.account_id, "account");

    // Check if an existing subscription exists for this account
    let check_query = format!(
        "SELECT * FROM subscription WHERE account_id = '{}' OR account_id = 'account:{}' LIMIT 1",
        clean_aid, clean_aid
    );
    let mut check_resp = db.query(check_query).await.map_err(|e| e.to_string())?;
    let existing: Vec<Subscription> = check_resp.take(0).unwrap_or_default();

    if let Some(sub) = existing.first() {
        if let Some(ref sub_id) = sub.id {
            let sub_key = extract_key(&serde_json::to_string(sub_id).unwrap_or_default(), "subscription");
            let update_query = format!(
                "UPDATE type::thing('subscription', '{}') SET name = $name, start_date = $start_date, end_date = $end_date, cost_idr = $cost_idr, notes = $notes",
                sub_key
            );
            let mut resp = db
                .query(update_query)
                .bind(("name", input.name.clone()))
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
    }

    let created: Option<Subscription> = db
        .create("subscription")
        .content(serde_json::json!({
            "account_id": clean_aid,
            "name": input.name,
            "start_date": input.start_date,
            "end_date": input.end_date,
            "cost_idr": input.cost_idr,
            "notes": input.notes,
        }))
        .await
        .map_err(|e| format!("Failed to create subscription: {}", e))?;

    created.ok_or_else(|| "Failed to retrieve created subscription".to_string())
}

#[tauri::command]
pub async fn delete_subscription(db: State<'_, AppDb>, id: String) -> Result<bool, String> {
    let key = extract_key(&id, "subscription");
    let del_query = format!("DELETE type::thing('subscription', '{}')", key);
    let _ = db.query(del_query).await;
    let del_fallback = format!(
        "DELETE subscription WHERE id = subscription:⟨{}⟩ OR id = 'subscription:{}' OR id = '{}' OR account_id = '{}' OR account_id = 'account:{}'",
        key, key, key, key, key
    );
    let _ = db.query(del_fallback).await;
    Ok(true)
}
