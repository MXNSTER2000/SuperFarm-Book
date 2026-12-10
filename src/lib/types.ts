/**
 * Domain Models & TypeScript Interfaces for Super Farm
 */

export type AccountCategory = "active" | "banned" | "stock";

export type RecordIdLike =
  | string
  | { id?: string | { String?: string } }
  | null;

export interface Account {
  id: RecordIdLike;
  name: string;
  notes?: string;
  category?: AccountCategory;
  faction?: string | null;
  active: boolean;
  created_at: string;
  updated_at?: string;
}

export interface CreateAccountInput {
  name: string;
  notes?: string | null;
  category?: AccountCategory;
  faction?: string | null;
}

export interface UpdateAccountCategoryInput {
  id: RecordIdLike;
  category: AccountCategory;
}

export interface UpdateAccountInput {
  id: RecordIdLike;
  name: string;
  notes?: string | null;
  category: AccountCategory;
  faction?: string | null;
}

export interface Income {
  id: RecordIdLike;
  date: string;
  session_label?: string;
  bits: number;
  rate_per_million?: number | null;
  currency?: string | null;
  notes?: string;
  created_at: string;
}

export interface UpdateIncomeInput {
  id: RecordIdLike;
  date: string;
  session_label?: string | null;
  bits: number;
  rate_per_million?: number | null;
  currency?: string | null;
  notes?: string | null;
}

export interface Expense {
  id: RecordIdLike;
  date: string;
  label: string;
  amount_idr: number;
  notes?: string;
  created_at: string;
}

export interface UpdateExpenseInput {
  id: RecordIdLike;
  date: string;
  label: string;
  amount_idr: number;
  notes?: string | null;
}

export interface Buff {
  id: RecordIdLike;
  account_id: string;
  name: string;
  period: string;
  started_at: string;
  expires_at: string;
  cost_idr?: number | null;
  notes?: string;
}

export interface UpdateBuffInput {
  id: RecordIdLike;
  name: string;
  period: string;
  expires_at: string;
  cost_idr?: number | null;
}

export interface Subscription {
  id: RecordIdLike;
  account_id: string;
  name: string;
  start_date: string;
  end_date: string;
  cost_idr?: number | null;
  notes?: string;
}

export interface CurrencySummaryItem {
  currency: string;
  total: number;
  sold: number;
  unsold: number;
}

export interface BitFarmSummary {
  total_bits: number;
  total_bits_sold: number;
  total_bits_unsold: number;
  total_income_idr: number;
  total_expenses_idr: number;
  net_profit_idr: number;
  active_account?: Account;
  expiring_buffs_count: number;
  active_subscriptions_count: number;
  last_used_rate: number;
  currency_totals?: CurrencySummaryItem[];
}

export interface FactionCurrency {
  name: string;
  currency: string;
}

export interface GameOption {
  id: string;
  name: string;
  sub?: string;
  code: string;
  initial: string;
  active?: boolean;
  currency_name?: string;
  available_currencies?: string[];
  factions?: FactionCurrency[];
  unit_label?: string;
  unit_divisor?: number;
  rate_unit_label?: string;
  default_rate?: number;
  is_builtin?: boolean;
  created_at?: string;
}

export interface GamesState {
  active_game_id: string;
  games: GameOption[];
}

export interface CreateGameInput {
  name: string;
  code: string;
  currency_name: string;
  available_currencies: string[];
  factions: FactionCurrency[];
  unit_label: string;
  unit_divisor: number;
  rate_unit_label: string;
  default_rate: number;
}

export interface UpdateGameInput {
  id: string;
  name: string;
  code: string;
  currency_name: string;
  available_currencies: string[];
  factions: FactionCurrency[];
  unit_label: string;
  unit_divisor: number;
  rate_unit_label: string;
  default_rate: number;
}

export interface DatabaseBackup {
  version: number;
  app_version: string;
  exported_at: string;
  settings: Array<{ farm_name: string; last_used_rate?: number | null }>;
  accounts: Array<{
    id: string;
    name: string;
    notes?: string | null;
    category?: string | null;
    active: boolean;
    created_at: string;
    updated_at: string;
  }>;
  income: Array<{
    id: string;
    date: string;
    session_label?: string | null;
    bits: number;
    rate_per_million?: number | null;
    notes?: string | null;
    created_at: string;
  }>;
  expenses: Array<{
    id: string;
    date: string;
    label: string;
    amount_idr: number;
    notes?: string | null;
    created_at: string;
  }>;
  buffs: Array<{
    id: string;
    account_id: string;
    name: string;
    period: string;
    started_at: string;
    expires_at: string;
    cost_idr?: number | null;
    notes?: string | null;
  }>;
  subscriptions: Array<{
    id: string;
    account_id: string;
    name: string;
    start_date: string;
    end_date: string;
    cost_idr?: number | null;
    notes?: string | null;
  }>;
}

export interface ImportBackupResult {
  backup_folder: string;
  accounts: number;
  income: number;
  expenses: number;
  buffs: number;
  subscriptions: number;
}

export interface RepairDatabaseResult {
  backup_folder: string;
  restored_accounts: number;
}

export interface ProfileEntry {
  id: string;
  game_id: string;
  name: string;
  notes?: string | null;
  db_folder: string;
  created_at: string;
  last_used_at: string;
}

export interface ProfilesState {
  active_game_id: string;
  active_profile_id: string;
  profiles: ProfileEntry[];
}

export interface SwitchGameResponse {
  games: GamesState;
  profiles: ProfilesState;
}

export interface CreateProfileInput {
  name: string;
  notes?: string | null;
  mode: "blank" | "clone_current";
}

export interface UpdateProfileInput {
  id: string;
  name: string;
  notes?: string | null;
}
