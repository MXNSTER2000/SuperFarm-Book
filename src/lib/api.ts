/**
 * Typed Tauri Backend API Bridge for Super Farm
 */
import { invoke } from "@tauri-apps/api/core";
import type {
  Account,
  AccountCategory,
  Income,
  Expense,
  Buff,
  Subscription,
  BitFarmSummary,
  RecordIdLike,
  UpdateAccountInput,
  UpdateIncomeInput,
  UpdateExpenseInput,
  DatabaseBackup,
  ImportBackupResult,
  RepairDatabaseResult,
  ProfilesState,
  CreateProfileInput,
  UpdateProfileInput,
  GamesState,
  CreateGameInput,
  UpdateGameInput,
  SwitchGameResponse,
} from "./types.js";
import { toIdString, toRecordKey } from "./formatters.js";

export const api = {
  // Summary
  getSummary: (): Promise<BitFarmSummary> => invoke("get_summary"),

  // Accounts
  getAccounts: (): Promise<Account[]> => invoke("get_accounts"),
  createAccount: (input: {
    name: string;
    notes?: string | null;
    category?: AccountCategory;
    faction?: string | null;
  }): Promise<Account> => invoke("create_account", { input }),
  updateAccount: (input: UpdateAccountInput): Promise<Account> =>
    invoke("update_account", { input: { ...input, id: toIdString(input.id) } }),
  updateAccountCategory: (
    id: RecordIdLike,
    category: AccountCategory,
  ): Promise<Account> =>
    invoke("update_account_category", {
      input: { id: toIdString(id), category },
    }),
  deleteAccount: (id: RecordIdLike): Promise<boolean> =>
    invoke("delete_account", { id: toIdString(id) }),

  // Income
  getIncomeList: (): Promise<Income[]> => invoke("get_income_list"),
  createIncome: (input: {
    date: string;
    session_label?: string | null;
    bits: number;
    rate_per_million?: number | null;
    currency?: string | null;
    notes?: string | null;
  }): Promise<Income> => invoke("create_income", { input }),
  updateIncome: (input: UpdateIncomeInput): Promise<Income> =>
    invoke("update_income", { input: { ...input, id: toIdString(input.id) } }),
  deleteIncome: (id: RecordIdLike): Promise<boolean> =>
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
  deleteExpense: (id: RecordIdLike): Promise<boolean> =>
    invoke("delete_expense", { id: toIdString(id) }),

  // Buffs
  getBuffs: (accountId?: RecordIdLike): Promise<Buff[]> =>
    invoke("get_buffs", {
      accountId: accountId ? toRecordKey(accountId, "account") : null,
    }),
  createBuff: (input: {
    account_id: string;
    name: string;
    period: string;
    started_at: string;
    expires_at: string;
    cost_idr?: number | null;
    notes?: string | null;
  }): Promise<Buff> =>
    invoke("create_buff", {
      input: {
        ...input,
        account_id: toRecordKey(input.account_id, "account"),
      },
    }),
  updateBuff: (input: {
    id: RecordIdLike;
    name: string;
    period: string;
    expires_at: string;
    cost_idr?: number | null;
  }): Promise<Buff> =>
    invoke("update_buff", { input: { ...input, id: toIdString(input.id) } }),
  deleteBuff: (id: RecordIdLike): Promise<boolean> =>
    invoke("delete_buff", { id: toIdString(id) }),

  // Subscriptions
  getSubscriptions: (accountId?: RecordIdLike): Promise<Subscription[]> =>
    invoke("get_subscriptions", {
      accountId: accountId ? toRecordKey(accountId, "account") : null,
    }),
  createSubscription: (input: {
    account_id: string;
    name: string;
    start_date: string;
    end_date: string;
    cost_idr?: number | null;
    notes?: string | null;
  }): Promise<Subscription> =>
    invoke("create_subscription", {
      input: {
        ...input,
        account_id: toRecordKey(input.account_id, "account"),
      },
    }),
  deleteSubscription: (id: RecordIdLike): Promise<boolean> =>
    invoke("delete_subscription", { id: toIdString(id) }),

  // Database Recovery & JSON Backup
  repairCorruptedAccounts: (): Promise<RepairDatabaseResult> =>
    invoke("repair_corrupted_accounts"),
  exportBackupJson: (): Promise<DatabaseBackup> => invoke("export_backup_json"),
  importBackupJson: (backup: DatabaseBackup): Promise<ImportBackupResult> =>
    invoke("import_backup_json", { backup }),

  // Games & Profiles (Isolated Per-Game Save Slots)
  getGames: (): Promise<GamesState> => invoke("get_games"),
  switchGame: (gameId: string): Promise<SwitchGameResponse> =>
    invoke("switch_game", { gameId }),
  createGame: (input: CreateGameInput): Promise<SwitchGameResponse> =>
    invoke("create_game", { input }),
  updateGame: (input: UpdateGameInput): Promise<GamesState> =>
    invoke("update_game", { input }),
  deleteGame: (gameId: string): Promise<GamesState> =>
    invoke("delete_game", { gameId }),

  getProfiles: (): Promise<ProfilesState> => invoke("get_profiles"),
  createProfile: (input: CreateProfileInput): Promise<ProfilesState> =>
    invoke("create_profile", { input }),
  switchProfile: (profileId: string): Promise<ProfilesState> =>
    invoke("switch_profile", { profileId }),
  updateProfile: (input: UpdateProfileInput): Promise<ProfilesState> =>
    invoke("update_profile", { input }),
  deleteProfile: (profileId: string): Promise<ProfilesState> =>
    invoke("delete_profile", { profileId }),
};
