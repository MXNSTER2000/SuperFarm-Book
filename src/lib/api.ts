/**
 * Typed Tauri Backend API Bridge for Super Farm
 */
import { invoke } from "@tauri-apps/api/core";
import type { Account, AccountCategory, Income, Expense, Buff, Subscription, BitFarmSummary, UpdateIncomeInput, UpdateExpenseInput } from "./types.js";
import { toIdString } from "./formatters.js";

export const api = {
  // Summary
  getSummary: (): Promise<BitFarmSummary> => invoke("get_summary"),

  // Accounts
  getAccounts: (): Promise<Account[]> => invoke("get_accounts"),
  createAccount: (input: {
    name: string;
    notes?: string | null;
    category?: AccountCategory;
  }): Promise<Account> => invoke("create_account", { input }),
  updateAccountCategory: (id: any, category: AccountCategory): Promise<Account> =>
    invoke("update_account_category", { input: { id: toIdString(id), category } }),
  deleteAccount: (id: any): Promise<boolean> =>
    invoke("delete_account", { id: toIdString(id) }),
  setActiveAccount: (id: any): Promise<boolean> =>
    invoke("set_active_account", { id: toIdString(id) }),

  // Income
  getIncomeList: (): Promise<Income[]> => invoke("get_income_list"),
  createIncome: (input: {
    date: string;
    session_label?: string | null;
    bits: number;
    rate_per_million?: number | null;
    notes?: string | null;
  }): Promise<Income> => invoke("create_income", { input }),
  updateIncome: (input: UpdateIncomeInput): Promise<Income> =>
    invoke("update_income", { input: { ...input, id: toIdString(input.id) } }),
  deleteIncome: (id: any): Promise<boolean> =>
    invoke("delete_income", { id: toIdString(id) }),

  // Expenses
  getExpensesList: (): Promise<Expense[]> => invoke("get_expenses_list"),
  createExpense: (input: {
    date: string;
    label: string;
    amount_idr: number;
    notes?: string | null;
  }): Promise<Expense> => invoke("create_expense", { input }),
  updateExpense: (input: UpdateExpenseInput): Promise<Expense> =>
    invoke("update_expense", { input: { ...input, id: toIdString(input.id) } }),
  deleteExpense: (id: any): Promise<boolean> =>
    invoke("delete_expense", { id: toIdString(id) }),

  // Buffs
  getBuffs: (accountId?: string | null): Promise<Buff[]> =>
    invoke("get_buffs", { accountId: accountId ? toIdString(accountId) : null }),
  createBuff: (input: {
    account_id: string;
    name: string;
    period: string;
    started_at: string;
    expires_at: string;
    cost_idr?: number | null;
    notes?: string | null;
  }): Promise<Buff> => invoke("create_buff", { input }),
  updateBuff: (input: {
    id: any;
    name: string;
    period: string;
    expires_at: string;
    cost_idr?: number | null;
  }): Promise<Buff> =>
    invoke("update_buff", { input: { ...input, id: toIdString(input.id) } }),
  deleteBuff: (id: any): Promise<boolean> =>
    invoke("delete_buff", { id: toIdString(id) }),

  // Subscriptions
  getSubscriptions: (accountId?: string | null): Promise<Subscription[]> =>
    invoke("get_subscriptions", { accountId: accountId ? toIdString(accountId) : null }),
  createSubscription: (input: {
    account_id: string;
    name: string;
    start_date: string;
    end_date: string;
    cost_idr?: number | null;
    notes?: string | null;
  }): Promise<Subscription> => invoke("create_subscription", { input }),
  deleteSubscription: (id: any): Promise<boolean> =>
    invoke("delete_subscription", { id: toIdString(id) }),
};
