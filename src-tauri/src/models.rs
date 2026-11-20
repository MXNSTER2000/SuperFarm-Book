use serde::{Deserialize, Serialize};
use surrealdb::RecordId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: Option<RecordId>,
    pub name: String,
    pub notes: Option<String>,
    #[serde(default = "default_category")]
    pub category: Option<String>,
    pub active: bool,
    pub created_at: String,
    pub updated_at: String,
}

fn default_category() -> Option<String> {
    Some("active".to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAccountInput {
    pub name: String,
    pub notes: Option<String>,
    pub category: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAccountCategoryInput {
    pub id: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Income {
    pub id: Option<RecordId>,
    pub date: String,                      // YYYY-MM-DD
    pub session_label: Option<String>,     // e.g. "Morning grind"
    pub bits: f64,                         // Absolute count (e.g. 50,000,000)
    pub rate_per_million: Option<f64>,     // Optional: e.g. 15,000 IDR per 1M (if sold)
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateIncomeInput {
    pub date: String,
    pub session_label: Option<String>,
    pub bits: f64,
    pub rate_per_million: Option<f64>,     // Optional: e.g. 15,000 IDR per 1M (if sold)
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateIncomeInput {
    pub id: String,
    pub date: String,
    pub session_label: Option<String>,
    pub bits: f64,
    pub rate_per_million: Option<f64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Expense {
    pub id: Option<RecordId>,
    pub date: String,                      // YYYY-MM-DD
    pub label: String,                     // e.g. "Electricity", "Proxy / VPN"
    pub amount_idr: f64,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateExpenseInput {
    pub date: String,
    pub label: String,
    pub amount_idr: f64,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateExpenseInput {
    pub id: String,
    pub date: String,
    pub label: String,
    pub amount_idr: f64,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Buff {
    pub id: Option<RecordId>,
    pub account_id: String,
    pub name: String,
    pub period: String,                    // "weekly" | "monthly" | "custom"
    pub started_at: String,
    pub expires_at: String,
    pub cost_idr: Option<f64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBuffInput {
    pub account_id: String,
    pub name: String,
    pub period: String,
    pub started_at: String,
    pub expires_at: String,
    pub cost_idr: Option<f64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateBuffInput {
    pub id: String,
    pub name: String,
    pub period: String,
    pub expires_at: String,
    pub cost_idr: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subscription {
    pub id: Option<RecordId>,
    pub account_id: String,
    pub name: String,
    pub start_date: String,                // YYYY-MM-DD
    pub end_date: String,                  // YYYY-MM-DD
    pub cost_idr: Option<f64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSubscriptionInput {
    pub account_id: String,
    pub name: String,
    pub start_date: String,
    pub end_date: String,
    pub cost_idr: Option<f64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub farm_name: String,
    pub last_used_rate: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BitFarmSummary {
    pub total_bits: f64,
    pub total_income_idr: f64,
    pub total_expenses_idr: f64,
    pub net_profit_idr: f64,
    pub active_account: Option<Account>,
    pub expiring_buffs_count: usize,
    pub active_subscriptions_count: usize,
    pub last_used_rate: f64,
}
