use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use surrealdb::RecordId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: Option<RecordId>,
    pub name: String,
    pub notes: Option<String>,
    #[serde(default = "default_category")]
    pub category: Option<String>,
    #[serde(default)]
    pub faction: Option<String>,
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
    #[serde(default)]
    pub faction: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAccountCategoryInput {
    pub id: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAccountInput {
    pub id: String,
    pub name: String,
    pub notes: Option<String>,
    pub category: String,
    #[serde(default)]
    pub faction: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Income {
    pub id: Option<RecordId>,
    pub date: String,                  // YYYY-MM-DD
    pub session_label: Option<String>, // e.g. "Morning grind"
    pub bits: f64,                     // Absolute count (e.g. 50,000,000)
    pub rate_per_million: Option<f64>, // Optional: e.g. 15,000 IDR per unit (if sold)
    #[serde(default)]
    pub currency: Option<String>,      // Optional: e.g. "Disena" | "Dalant" | "CP" | "Gold"
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateIncomeInput {
    pub date: String,
    pub session_label: Option<String>,
    pub bits: f64,
    pub rate_per_million: Option<f64>, // Optional: e.g. 15,000 IDR per unit (if sold)
    #[serde(default)]
    pub currency: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateIncomeInput {
    pub id: String,
    pub date: String,
    pub session_label: Option<String>,
    pub bits: f64,
    pub rate_per_million: Option<f64>,
    #[serde(default)]
    pub currency: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Expense {
    pub id: Option<RecordId>,
    pub date: String,  // YYYY-MM-DD
    pub label: String, // e.g. "Electricity", "Proxy / VPN"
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
    pub period: String, // "weekly" | "monthly" | "custom"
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
    pub start_date: String, // YYYY-MM-DD
    pub end_date: String,   // YYYY-MM-DD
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
pub struct CurrencySummaryItem {
    pub currency: String,
    pub total: f64,
    pub sold: f64,
    pub unsold: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BitFarmSummary {
    pub total_bits: f64,
    pub total_bits_sold: f64,
    pub total_bits_unsold: f64,
    pub total_income_idr: f64,
    pub total_expenses_idr: f64,
    pub net_profit_idr: f64,
    pub active_account: Option<Account>,
    pub expiring_buffs_count: usize,
    pub active_subscriptions_count: usize,
    pub last_used_rate: f64,
    #[serde(default)]
    pub currency_totals: Vec<CurrencySummaryItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupAccount {
    pub id: String,
    pub name: String,
    pub notes: Option<String>,
    pub category: Option<String>,
    #[serde(default)]
    pub faction: Option<String>,
    pub active: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupIncome {
    pub id: String,
    pub date: String,
    pub session_label: Option<String>,
    pub bits: f64,
    pub rate_per_million: Option<f64>,
    #[serde(default)]
    pub currency: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupExpense {
    pub id: String,
    pub date: String,
    pub label: String,
    pub amount_idr: f64,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupBuff {
    pub id: String,
    pub account_id: String,
    pub name: String,
    pub period: String,
    pub started_at: String,
    pub expires_at: String,
    pub cost_idr: Option<f64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupSubscription {
    pub id: String,
    pub account_id: String,
    pub name: String,
    pub start_date: String,
    pub end_date: String,
    pub cost_idr: Option<f64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseBackup {
    pub version: u32,
    pub app_version: String,
    pub exported_at: String,
    pub settings: Vec<Settings>,
    pub accounts: Vec<BackupAccount>,
    pub income: Vec<BackupIncome>,
    pub expenses: Vec<BackupExpense>,
    pub buffs: Vec<BackupBuff>,
    pub subscriptions: Vec<BackupSubscription>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportBackupResult {
    pub backup_folder: String,
    pub accounts: usize,
    pub income: usize,
    pub expenses: usize,
    pub buffs: usize,
    pub subscriptions: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepairDatabaseResult {
    pub backup_folder: String,
    pub restored_accounts: usize,
}

fn default_game_id() -> String {
    "dsr".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactionCurrency {
    pub name: String,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameEntry {
    pub id: String,
    pub name: String,
    pub code: String,
    pub initial: String,
    pub currency_name: String,
    pub available_currencies: Vec<String>,
    #[serde(default)]
    pub factions: Vec<FactionCurrency>,
    pub unit_label: String,
    pub unit_divisor: f64,
    pub rate_unit_label: String,
    pub default_rate: f64,
    pub is_builtin: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GamesRegistry {
    pub active_game_id: String,
    pub games: Vec<GameEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GamesStateResponse {
    pub active_game_id: String,
    pub games: Vec<GameEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateGameInput {
    pub name: String,
    pub code: String,
    pub currency_name: String,
    #[serde(default)]
    pub available_currencies: Vec<String>,
    #[serde(default)]
    pub factions: Vec<FactionCurrency>,
    pub unit_label: String,
    pub unit_divisor: f64,
    pub rate_unit_label: String,
    pub default_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateGameInput {
    pub id: String,
    pub name: String,
    pub code: String,
    pub currency_name: String,
    #[serde(default)]
    pub available_currencies: Vec<String>,
    #[serde(default)]
    pub factions: Vec<FactionCurrency>,
    pub unit_label: String,
    pub unit_divisor: f64,
    pub rate_unit_label: String,
    pub default_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileEntry {
    pub id: String,
    #[serde(default = "default_game_id")]
    pub game_id: String,
    pub name: String,
    pub notes: Option<String>,
    pub db_folder: String,
    pub created_at: String,
    pub last_used_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfilesRegistry {
    pub active_profile_id: String,
    pub profiles: Vec<ProfileEntry>,
    #[serde(default)]
    pub last_profile_by_game: HashMap<String, String>,
    #[serde(default)]
    pub pending_delete_folders: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfilesStateResponse {
    pub active_game_id: String,
    pub active_profile_id: String,
    pub profiles: Vec<ProfileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProfileInput {
    pub name: String,
    pub notes: Option<String>,
    pub mode: String, // "blank" | "clone_current"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProfileInput {
    pub id: String,
    pub name: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwitchGameResponse {
    pub games: GamesStateResponse,
    pub profiles: ProfilesStateResponse,
}
