/**
 * Domain Models & TypeScript Interfaces for Super Farm
 */

export interface Account {
  id: any;
  name: string;
  notes?: string;
  active: boolean;
  created_at: string;
}

export interface Income {
  id: any;
  date: string;
  session_label?: string;
  bits: number;
  rate_per_million?: number | null;
  notes?: string;
  created_at: string;
}

export interface UpdateIncomeInput {
  id: any;
  date: string;
  session_label?: string | null;
  bits: number;
  rate_per_million?: number | null;
  notes?: string | null;
}

export interface Expense {
  id: any;
  date: string;
  label: string;
  amount_idr: number;
  notes?: string;
  created_at: string;
}

export interface UpdateExpenseInput {
  id: any;
  date: string;
  label: string;
  amount_idr: number;
  notes?: string | null;
}

export interface Buff {
  id: any;
  account_id: string;
  name: string;
  period: string;
  started_at: string;
  expires_at: string;
  cost_idr?: number;
  notes?: string;
}

export interface UpdateBuffInput {
  id: any;
  name: string;
  period: string;
  expires_at: string;
  cost_idr?: number | null;
}

export interface Subscription {
  id: any;
  account_id: string;
  name: string;
  start_date: string;
  end_date: string;
  cost_idr?: number;
  notes?: string;
}

export interface BitFarmSummary {
  total_bits: number;
  total_income_idr: number;
  total_expenses_idr: number;
  net_profit_idr: number;
  active_account?: Account;
  expiring_buffs_count: number;
  active_subscriptions_count: number;
  last_used_rate: number;
}

export interface GameOption {
  id: string;
  name: string;
  sub: string;
  code: string;
  initial: string;
  active: boolean;
}
