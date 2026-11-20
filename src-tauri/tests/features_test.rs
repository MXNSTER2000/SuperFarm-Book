use tauri_app_lib::{commands, db, models};

fn clean_key(raw: &str, table: &str) -> String {
    let stripped = raw.trim_start_matches(&format!("{}:", table));
    stripped
        .trim_matches('⟨')
        .trim_matches('⟩')
        .trim_matches('"')
        .to_string()
}

fn extract_key(raw: &str, table: &str) -> String {
    let parsed = serde_json::from_str::<serde_json::Value>(raw).ok();
    let inner = parsed
        .as_ref()
        .and_then(|val| val.get("id"))
        .and_then(|id_field| {
            id_field.as_str().or_else(|| {
                id_field
                    .get("String")
                    .and_then(|string_field| string_field.as_str())
            })
        });

    if let Some(inner) = inner {
        return clean_key(inner, table);
    }

    clean_key(raw, table)
}

#[tokio::test]
async fn test_all_features_comprehensive() {
    let test_dir = std::env::temp_dir().join(format!("test_farm_{}", uuid::Uuid::new_v4()));
    let db = db::init_db(test_dir.clone())
        .await
        .expect("Failed to init DB");

    // ==========================================
    // 1. Account CRUD
    // ==========================================
    let created_acc: Option<models::Account> = db
        .create("account")
        .content(serde_json::json!({
            "name": "Bot-Omega",
            "notes": "Alpha grinding unit",
            "category": "stock",
            "active": true,
            "created_at": chrono::Utc::now().to_rfc3339(),
            "updated_at": chrono::Utc::now().to_rfc3339(),
        }))
        .await
        .unwrap();

    let acc = created_acc.expect("Account creation failed");
    assert_eq!(
        acc.category.as_deref(),
        Some("stock"),
        "Initial account category should be stock"
    );
    let acc_id_val = acc.id.clone().expect("Account missing id");
    let acc_key = extract_key(&serde_json::to_string(&acc_id_val).unwrap(), "account");
    println!(
        "1. Account created successfully with key: {} and category: stock",
        acc_key
    );

    // Update account category from stock -> active -> banned
    let mut up_cat_resp = db
        .query(format!(
            "UPDATE type::thing('account', '{}') SET category = 'active'",
            acc_key
        ))
        .await
        .unwrap();
    let updated_acc_active: Option<models::Account> = up_cat_resp.take(0).unwrap();
    assert_eq!(
        updated_acc_active.unwrap().category.as_deref(),
        Some("active")
    );

    let mut up_cat_banned_resp = db
        .query(format!(
            "UPDATE type::thing('account', '{}') SET category = 'banned'",
            acc_key
        ))
        .await
        .unwrap();
    let updated_acc_banned: Option<models::Account> = up_cat_banned_resp.take(0).unwrap();
    assert_eq!(
        updated_acc_banned.unwrap().category.as_deref(),
        Some("banned")
    );
    println!("1b. Account category updates (stock -> active -> banned) verified successfully.");

    let accounts: Vec<models::Account> = db.select("account").await.unwrap();
    assert!(!accounts.is_empty(), "Accounts list should not be empty");

    // ==========================================
    // 2. Buff CRUD: Create, Read, Update, Delete
    // ==========================================
    let created_buff = commands::create_buff_impl(
        &db,
        models::CreateBuffInput {
            account_id: acc_key.clone(),
            name: "EXP Drop Buff +100%".to_string(),
            period: "weekly".to_string(),
            started_at: chrono::Utc::now().to_rfc3339(),
            expires_at: (chrono::Utc::now() + chrono::Duration::days(7)).to_rfc3339(),
            cost_idr: Some(25000.0),
            notes: None,
        },
    )
    .await
    .expect("Buff creation through command impl failed");

    let buff = created_buff;
    let buff_id_val = buff.id.clone().expect("Buff missing id");
    let buff_key = extract_key(&serde_json::to_string(&buff_id_val).unwrap(), "buff");
    println!("2. Buff created with key: {}", buff_key);

    // Verify retrieval by account
    let mut resp = db
        .query(format!(
            "SELECT * FROM buff WHERE account_id = '{}' OR account_id = 'account:{}'",
            acc_key, acc_key
        ))
        .await
        .unwrap();
    let buffs_for_acc: Vec<models::Buff> = resp.take(0).unwrap();
    assert_eq!(buffs_for_acc.len(), 1, "Should find 1 buff for account");
    assert_eq!(buffs_for_acc[0].name, "EXP Drop Buff +100%");

    // Modify/Update Buff
    let new_buff_name = "EXP Drop Buff +200% (Upgraded)";
    let update_buff_query = format!(
        "UPDATE type::thing('buff', '{}') SET name = $name, cost_idr = $cost",
        buff_key
    );
    let mut update_resp = db
        .query(update_buff_query)
        .bind(("name", new_buff_name))
        .bind(("cost", 35000.0))
        .await
        .unwrap();
    let updated_buff: Option<models::Buff> = update_resp.take(0).unwrap();
    assert_eq!(
        updated_buff.unwrap().name,
        new_buff_name,
        "Buff name should be updated"
    );

    // Delete Buff
    let del_buff_query = format!("DELETE type::thing('buff', '{}')", buff_key);
    let _ = db.query(del_buff_query).await;

    let remaining_buffs: Vec<models::Buff> = db.select("buff").await.unwrap();
    assert_eq!(remaining_buffs.len(), 0, "Buff should be deleted");
    println!("2. Buff update and delete verified successfully.");

    // ==========================================
    // 3. Subscription CRUD: Create, Upsert/Modify, Delete
    // ==========================================
    let created_sub: Option<models::Subscription> = db
        .create("subscription")
        .content(serde_json::json!({
            "account_id": acc_key,
            "name": "VIP Bot License",
            "start_date": "2026-11-20",
            "end_date": "2026-12-20",
            "cost_idr": 150000.0,
            "notes": null,
        }))
        .await
        .unwrap();

    let sub = created_sub.expect("Subscription creation failed");
    let sub_id_val = sub.id.clone().expect("Subscription missing id");
    let sub_key = extract_key(&serde_json::to_string(&sub_id_val).unwrap(), "subscription");
    println!("3. Subscription created with key: {}", sub_key);

    // Modify/Upsert Subscription: Name change, extended date, new cost
    let updated_sub_name = "Super VIP Bot License v2";
    let update_sub_query = format!(
        "UPDATE type::thing('subscription', '{}') SET name = $name, end_date = $end_date, cost_idr = $cost",
        sub_key
    );
    let mut sub_up_resp = db
        .query(update_sub_query)
        .bind(("name", updated_sub_name))
        .bind(("end_date", "2027-01-20"))
        .bind(("cost", 200000.0))
        .await
        .unwrap();
    let updated_sub: Option<models::Subscription> = sub_up_resp.take(0).unwrap();
    let sub_res = updated_sub.expect("Failed to update subscription");
    assert_eq!(
        sub_res.name, updated_sub_name,
        "Subscription name must match updated value"
    );
    assert_eq!(
        sub_res.cost_idr,
        Some(200000.0),
        "Subscription cost must match updated value"
    );

    // Delete Subscription
    let del_sub_query = format!("DELETE type::thing('subscription', '{}')", sub_key);
    let _ = db.query(del_sub_query).await;

    let remaining_subs: Vec<models::Subscription> = db.select("subscription").await.unwrap();
    assert_eq!(remaining_subs.len(), 0, "Subscription should be deleted");
    println!("3. Subscription upsert and delete verified successfully.");

    // ==========================================
    // 4. Income CRUD (With & Without Optional Rate)
    // ==========================================
    // Sold income (with rate)
    let inc_sold: Option<models::Income> = db
        .create("income")
        .content(serde_json::json!({
            "date": "2026-11-20",
            "session_label": "Morning Grind",
            "bits": 50_000_000.0,
            "rate_per_million": 15000.0,
            "notes": "Sold right away",
            "created_at": chrono::Utc::now().to_rfc3339(),
        }))
        .await
        .unwrap();
    assert!(inc_sold.is_some());

    // Unsold income (optional rate null)
    let inc_unsold: Option<models::Income> = db
        .create("income")
        .content(serde_json::json!({
            "date": "2026-11-20",
            "session_label": "Afternoon Farming",
            "bits": 30_000_000.0,
            "rate_per_million": null,
            "notes": "Holding in stock",
            "created_at": chrono::Utc::now().to_rfc3339(),
        }))
        .await
        .unwrap();
    assert!(inc_unsold.is_some());

    let all_income: Vec<models::Income> = db.select("income").await.unwrap();
    assert_eq!(all_income.len(), 2, "Should have 2 income entries");
    println!("4. Income with optional rate verified successfully.");

    // Update income: mark unsold as sold with rate and updated notes
    let unsold_item = inc_unsold.unwrap();
    let unsold_key = extract_key(
        &serde_json::to_string(&unsold_item.id.unwrap()).unwrap(),
        "income",
    );
    let update_inc_query = format!(
        "UPDATE type::thing('income', '{}') SET rate_per_million = $rate, notes = $notes",
        unsold_key
    );
    let mut inc_up_resp = db
        .query(update_inc_query)
        .bind(("rate", 16000.0))
        .bind(("notes", "Sold next day at Rp 16,000"))
        .await
        .unwrap();
    let updated_inc: Option<models::Income> = inc_up_resp.take(0).unwrap();
    let inc_val = updated_inc.expect("Failed to update income");
    assert_eq!(
        inc_val.rate_per_million,
        Some(16000.0),
        "Income rate should now be updated"
    );
    println!("4b. Income update verified successfully.");

    // ==========================================
    // 5. Expense CRUD & Update
    // ==========================================
    let created_exp: Option<models::Expense> = db
        .create("expense")
        .content(serde_json::json!({
            "date": "2026-11-20",
            "label": "Proxy Server",
            "amount_idr": 75000.0,
            "notes": "Month 1",
            "created_at": chrono::Utc::now().to_rfc3339(),
        }))
        .await
        .unwrap();
    let exp = created_exp.expect("Expense creation failed");
    let exp_key = extract_key(&serde_json::to_string(&exp.id.unwrap()).unwrap(), "expense");

    let update_exp_query = format!(
        "UPDATE type::thing('expense', '{}') SET amount_idr = $amount, label = $label",
        exp_key
    );
    let mut exp_up_resp = db
        .query(update_exp_query)
        .bind(("amount", 90000.0))
        .bind(("label", "Proxy Server Premium"))
        .await
        .unwrap();
    let updated_exp: Option<models::Expense> = exp_up_resp.take(0).unwrap();
    let exp_val = updated_exp.expect("Failed to update expense");
    assert_eq!(
        exp_val.amount_idr, 90000.0,
        "Expense amount should be updated"
    );
    assert_eq!(
        exp_val.label, "Proxy Server Premium",
        "Expense label should be updated"
    );
    println!("5. Expense create and update verified successfully.");

    // ==========================================
    // 6. Clean up test database
    // ==========================================
    let _ = std::fs::remove_dir_all(&test_dir);
    println!("All feature tests passed!");
}
