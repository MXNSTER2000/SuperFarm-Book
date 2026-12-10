<script lang="ts">
  /**
   * Super Farm - Main Dashboard Page Coordinator
   *
   * Orchestrates reactive state (Svelte 5 runes), invokes Tauri backend commands,
   * and renders modular dashboard views (TopBar, KpiGrid, AccountsTable, IncomeTable,
   * ExpensesTable, AccountOperations, AddEntryDialog, ConfirmDialog) with reactive i18n.
   */
  import { onMount } from "svelte";
  import { api } from "$lib/api.js";
  import {
    toIdString,
    toRecordKey,
    getFormattedHeaderDate,
    getTodayDateStr,
  } from "$lib/formatters.js";
  import { i18n, t } from "$lib/i18n/index.svelte.js";
  import type {
    Account,
    AccountCategory,
    Income,
    Expense,
    Buff,
    Subscription,
    BitFarmSummary,
    GameOption,
    RecordIdLike,
    ProfilesState,
    ProfileEntry,
    CreateProfileInput,
    UpdateProfileInput,
    GamesState,
    CreateGameInput,
    UpdateGameInput,
    CurrencySummaryItem,
  } from "$lib/types.js";

  // Section Components
  import TopBar from "$lib/components/dashboard/TopBar.svelte";
  import PeriodFilter from "$lib/components/dashboard/PeriodFilter.svelte";
  import KpiGrid from "$lib/components/dashboard/KpiGrid.svelte";
  import AccountsTable from "$lib/components/dashboard/AccountsTable.svelte";
  import IncomeTable from "$lib/components/dashboard/IncomeTable.svelte";
  import ExpensesTable from "$lib/components/dashboard/ExpensesTable.svelte";
  import AccountOperations from "$lib/components/dashboard/AccountOperations.svelte";
  import AddEntryDialog from "$lib/components/dashboard/AddEntryDialog.svelte";
  import ConfirmDialog from "$lib/components/dashboard/ConfirmDialog.svelte";
  import BackupDialog from "$lib/components/dashboard/BackupDialog.svelte";
  import ProfileDialog from "$lib/components/dashboard/ProfileDialog.svelte";
  import GameDialog from "$lib/components/dashboard/GameDialog.svelte";
  import {
    type PeriodMode,
    type DateFilterRange,
    getAllRange,
    getDailyRange,
    getWeeklyRange,
    getMonthlyRange,
    getCustomRange,
    filterByDateRange,
  } from "$lib/dateFilter.js";

  // Stack UI Primitives
  import * as Card from "$lib/components/ui/card";
  import * as Tabs from "$lib/components/ui/tabs";
  import * as Tooltip from "$lib/components/ui/tooltip";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Badge } from "$lib/components/ui/badge";
  import {
    MagnifyingGlassIcon as Search,
    PlusIcon as Plus,
    CoinsIcon as Coins,
    ReceiptIcon as Receipt,
    RobotIcon as Bot,
    FileXlsIcon as FileXls,
  } from "phosphor-svelte";
  import { exportDashboardToExcel } from "$lib/exportExcel.js";

  // ==========================================
  // Reactive Page State (Svelte 5 Runes)
  // ==========================================
  let loading = $state(false);
  let activeTab = $state("accounts");
  let managingAccount = $state<Account | null>(null);
  let searchQuery = $state("");
  let nowTick = $state(new Date());
  let loadError = $state<string | null>(null);

  // Period Filter reactive state
  let periodMode = $state<PeriodMode>("all");
  let filterRefDate = $state<Date>(new Date());
  let customStartDate = $state<string>("");
  let customEndDate = $state<string>("");

  // Games & Profiles active state
  let gamesState = $state<GamesState>({
    active_game_id: "dsr",
    games: [
      {
        id: "dsr",
        name: "Digimon Super Rumble",
        code: "DSR · Bits",
        initial: "D",
        currency_name: "Bits",
        available_currencies: ["Bits"],
        factions: [],
        unit_label: "M",
        unit_divisor: 1_000_000,
        rate_unit_label: "1M",
        default_rate: 15_000,
        is_builtin: true,
      },
    ],
  });
  let selectedGame = $derived<GameOption>(
    gamesState.games.find((g) => g.id === gamesState.active_game_id) ??
      gamesState.games[0],
  );
  let activeUnitDivisor = $derived(
    selectedGame.unit_divisor && selectedGame.unit_divisor > 0
      ? selectedGame.unit_divisor
      : 1_000_000,
  );
  let activeDefaultCurrency = $derived(selectedGame.currency_name || "Bits");

  // Modal Dialog states
  let addEntryDialogOpen = $state(false);
  let backupDialogOpen = $state(false);
  let profileDialogOpen = $state(false);
  let gameDialogOpen = $state(false);
  let profileBusy = $state(false);
  let gameBusy = $state(false);
  let profilesState = $state<ProfilesState>({
    active_game_id: "dsr",
    active_profile_id: "default",
    profiles: [
      {
        id: "default",
        game_id: "dsr",
        name: "Default",
        notes: null,
        db_folder: "superfarmledger_surreal.db",
        created_at: "",
        last_used_at: "",
      },
    ],
  });
  let activeGameProfiles = $derived(
    profilesState.profiles.filter(
      (p) => (p.game_id || "dsr") === gamesState.active_game_id,
    ),
  );
  let activeProfile = $derived(
    activeGameProfiles.find((p) => p.id === profilesState.active_profile_id) ??
      activeGameProfiles[0] ??
      profilesState.profiles[0],
  );
  let activeProfileName = $derived(activeProfile?.name ?? "Default");
  let dialogEntryType = $state<"income" | "expense" | "account">("income");
  let editingItem = $state<Income | Expense | Account | null>(null);
  let jsonFileInput = $state<HTMLInputElement | null>(null);

  // Excel Export State & Handler
  let exporting = $state(false);

  async function handleExportToExcel() {
    if (exporting) return;
    exporting = true;
    try {
      const savedFileName = await exportDashboardToExcel({
        game: selectedGame,
        profileName: activeProfileName,
        summary: periodSummary,
        income: isPeriodFiltered ? dateFilteredIncome : incomeList,
        expenses: isPeriodFiltered ? dateFilteredExpenses : expenseList,
        accounts,
        buffs: buffsList,
        subscriptions: subsList,
      });
      if (savedFileName) {
        showAlert(
          t("alert.exportCompleteTitle"),
          t("alert.exportCompleteDesc", { fileName: savedFileName }),
        );
      }
    } catch (err: any) {
      console.error("Export to Excel failed:", err);
      showAlert(t("alert.exportFailedTitle"), err?.message || String(err));
    } finally {
      exporting = false;
    }
  }

  // Reusable Confirmation & Alert Modal Dialog State
  let confirmDialog = $state({
    open: false,
    title: "",
    description: "",
    confirmText: "",
    confirmVariant: "destructive" as
      | "default"
      | "destructive"
      | "outline"
      | "secondary",
    isAlert: false,
    onConfirm: () => {},
  });

  function requestConfirm(options: {
    title: string;
    description: string;
    confirmText?: string;
    confirmVariant?: "default" | "destructive" | "outline" | "secondary";
    onConfirm: () => void;
  }) {
    confirmDialog = {
      open: true,
      title: options.title,
      description: options.description,
      confirmText: options.confirmText ?? t("common.delete"),
      confirmVariant: options.confirmVariant ?? "destructive",
      isAlert: false,
      onConfirm: options.onConfirm,
    };
  }

  function showAlert(title: string, description: string) {
    confirmDialog = {
      open: true,
      title,
      description,
      confirmText: t("common.ok"),
      confirmVariant: "default",
      isAlert: true,
      onConfirm: () => {},
    };
  }

  // Domain state collections
  let summary = $state<BitFarmSummary>({
    total_bits: 0,
    total_bits_sold: 0,
    total_bits_unsold: 0,
    total_income_idr: 0,
    total_expenses_idr: 0,
    net_profit_idr: 0,
    expiring_buffs_count: 0,
    active_subscriptions_count: 0,
    last_used_rate: 15000,
  });

  let accounts = $state<Account[]>([]);
  let incomeList = $state<Income[]>([]);
  let expenseList = $state<Expense[]>([]);
  let buffsList = $state<Buff[]>([]);
  let subsList = $state<Subscription[]>([]);

  // ==========================================
  // Filtered Derived Lists (Date Range + Search)
  // ==========================================
  let activeDateRange = $derived.by<DateFilterRange>(() => {
    if (periodMode === "daily") {
      return getDailyRange(filterRefDate, i18n.current);
    }
    if (periodMode === "weekly") {
      return getWeeklyRange(filterRefDate, i18n.current);
    }
    if (periodMode === "monthly") {
      return getMonthlyRange(filterRefDate, i18n.current);
    }
    if (periodMode === "custom") {
      return getCustomRange(customStartDate, customEndDate, i18n.current);
    }
    return getAllRange(i18n.current);
  });

  let isPeriodFiltered = $derived(
    periodMode !== "all" &&
      (activeDateRange.startDate !== null || activeDateRange.endDate !== null),
  );

  let dateFilteredIncome = $derived(
    filterByDateRange(incomeList, activeDateRange),
  );

  let dateFilteredExpenses = $derived(
    filterByDateRange(expenseList, activeDateRange),
  );

  // Period Summary Recalculations for KPI Grid
  let periodTotalBits = $derived(
    dateFilteredIncome.reduce((acc, cur) => acc + cur.bits, 0),
  );

  let periodBitsSold = $derived(
    dateFilteredIncome
      .filter((inc) => inc.rate_per_million && inc.rate_per_million > 0)
      .reduce((acc, cur) => acc + cur.bits, 0),
  );

  let periodBitsUnsold = $derived(
    dateFilteredIncome
      .filter((inc) => !inc.rate_per_million || inc.rate_per_million <= 0)
      .reduce((acc, cur) => acc + cur.bits, 0),
  );

  let periodIncomeTotalIdr = $derived(
    dateFilteredIncome.reduce(
      (sum, inc) =>
        sum +
        (inc.rate_per_million && inc.rate_per_million > 0
          ? (inc.bits / activeUnitDivisor) * inc.rate_per_million
          : 0),
      0,
    ),
  );

  let periodCurrencyTotals = $derived.by<CurrencySummaryItem[]>(() => {
    const map = new Map<string, CurrencySummaryItem>();
    for (const inc of dateFilteredIncome) {
      const cur = (inc.currency || "").trim() || activeDefaultCurrency;
      let item = map.get(cur);
      if (!item) {
        item = { currency: cur, total: 0, sold: 0, unsold: 0 };
        map.set(cur, item);
      }
      item.total += inc.bits;
      if (inc.rate_per_million && inc.rate_per_million > 0) {
        item.sold += inc.bits;
      } else {
        item.unsold += inc.bits;
      }
    }
    return Array.from(map.values()).sort((a, b) =>
      a.currency.localeCompare(b.currency),
    );
  });

  let periodExpenseTotalIdr = $derived(
    dateFilteredExpenses.reduce((sum, exp) => sum + exp.amount_idr, 0),
  );

  let periodSummary = $derived<BitFarmSummary>({
    total_bits: isPeriodFiltered ? periodTotalBits : summary.total_bits,
    total_bits_sold: isPeriodFiltered
      ? periodBitsSold
      : summary.total_bits_sold,
    total_bits_unsold: isPeriodFiltered
      ? periodBitsUnsold
      : summary.total_bits_unsold,
    total_income_idr: isPeriodFiltered
      ? periodIncomeTotalIdr
      : summary.total_income_idr,
    total_expenses_idr: isPeriodFiltered
      ? periodExpenseTotalIdr
      : summary.total_expenses_idr,
    net_profit_idr: isPeriodFiltered
      ? periodIncomeTotalIdr - periodExpenseTotalIdr
      : summary.net_profit_idr,
    expiring_buffs_count: summary.expiring_buffs_count,
    active_subscriptions_count: summary.active_subscriptions_count,
    last_used_rate: summary.last_used_rate,
    currency_totals: isPeriodFiltered
      ? periodCurrencyTotals
      : summary.currency_totals,
  });

  let filteredAccounts = $derived(
    accounts.filter((a) =>
      searchQuery
        ? a.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
          (a.faction && a.faction.toLowerCase().includes(searchQuery.toLowerCase())) ||
          (a.notes && a.notes.toLowerCase().includes(searchQuery.toLowerCase()))
        : true,
    ),
  );

  let filteredIncome = $derived(
    dateFilteredIncome.filter((inc) =>
      searchQuery
        ? (inc.session_label &&
            inc.session_label
              .toLowerCase()
              .includes(searchQuery.toLowerCase())) ||
          (inc.currency &&
            inc.currency.toLowerCase().includes(searchQuery.toLowerCase())) ||
          inc.date.includes(searchQuery) ||
          (inc.notes &&
            inc.notes.toLowerCase().includes(searchQuery.toLowerCase()))
        : true,
    ),
  );

  let filteredExpenses = $derived(
    dateFilteredExpenses.filter((exp) =>
      searchQuery
        ? exp.label.toLowerCase().includes(searchQuery.toLowerCase()) ||
          exp.date.includes(searchQuery) ||
          (exp.notes &&
            exp.notes.toLowerCase().includes(searchQuery.toLowerCase()))
        : true,
    ),
  );

  let filteredIncomeTotalIdr = $derived(
    filteredIncome.reduce(
      (sum, inc) =>
        sum +
        (inc.rate_per_million && inc.rate_per_million > 0
          ? (inc.bits / activeUnitDivisor) * inc.rate_per_million
          : 0),
      0,
    ),
  );

  let filteredExpenseTotalIdr = $derived(
    filteredExpenses.reduce((sum, exp) => sum + exp.amount_idr, 0),
  );

  // Active buffs & subscription for the account currently being managed
  let managingAccountBuffs = $derived(
    managingAccount
      ? buffsList.filter((b) => {
          const aid = toRecordKey(managingAccount?.id, "account");
          const bAid = toRecordKey(b.account_id, "account");
          return bAid === aid;
        })
      : [],
  );

  let managingAccountSub = $derived(
    managingAccount
      ? subsList.find((s) => {
          const aid = toRecordKey(managingAccount?.id, "account");
          const sAid = toRecordKey(s.account_id, "account");
          return sAid === aid;
        })
      : undefined,
  );

  // ==========================================
  // Backend Data, Games & Profile Synchronization
  // ==========================================
  async function loadGamesAndProfiles() {
    try {
      const [gState, pState] = await Promise.all([
        api.getGames(),
        api.getProfiles(),
      ]);
      gamesState = gState;
      profilesState = pState;
    } catch (err) {
      console.error("Failed to load games/profiles:", err);
    }
  }

  async function handleSwitchGame(gameId: string) {
    if (gameBusy || gameId === gamesState.active_game_id) return;
    gameBusy = true;
    try {
      const res = await api.switchGame(gameId);
      gamesState = res.games;
      profilesState = res.profiles;
      resetTransientPageState();
      await loadData();
    } catch (err) {
      showAlert(t("game.switchErrorTitle"), String(err));
    } finally {
      gameBusy = false;
    }
  }

  async function handleCreateGame(input: CreateGameInput): Promise<boolean> {
    if (gameBusy) return false;
    gameBusy = true;
    try {
      const res = await api.createGame(input);
      gamesState = res.games;
      profilesState = res.profiles;
      resetTransientPageState();
      await loadData();
      gameDialogOpen = false;
      return true;
    } catch (err) {
      showAlert(t("game.createErrorTitle"), String(err));
      return false;
    } finally {
      gameBusy = false;
    }
  }

  async function handleUpdateGame(input: UpdateGameInput): Promise<boolean> {
    if (gameBusy) return false;
    gameBusy = true;
    try {
      gamesState = await api.updateGame(input);
      await loadData();
      return true;
    } catch (err) {
      showAlert(t("game.updateErrorTitle"), String(err));
      return false;
    } finally {
      gameBusy = false;
    }
  }

  function handleRequestDeleteGame(game: GameOption) {
    requestConfirm({
      title: t("game.deleteConfirmTitle", { name: game.name }),
      description: t("game.deleteConfirmDesc", { name: game.name }),
      confirmText: t("game.deleteConfirmBtn"),
      confirmVariant: "destructive",
      onConfirm: async () => {
        if (gameBusy) return;
        gameBusy = true;
        try {
          gamesState = await api.deleteGame(game.id);
          profilesState = await api.getProfiles();
        } catch (err) {
          showAlert(t("game.deleteErrorTitle"), String(err));
        } finally {
          gameBusy = false;
        }
      },
    });
  }

  function resetTransientPageState() {
    managingAccount = null;
    editingItem = null;
    addEntryDialogOpen = false;
    searchQuery = "";
    loadError = null;
  }

  async function handleSwitchProfile(profileId: string) {
    if (profileBusy || profileId === profilesState.active_profile_id) return;
    profileBusy = true;
    try {
      profilesState = await api.switchProfile(profileId);
      resetTransientPageState();
      await loadData();
    } catch (err) {
      showAlert(t("profile.switchErrorTitle"), String(err));
    } finally {
      profileBusy = false;
    }
  }

  async function handleCreateProfile(input: CreateProfileInput): Promise<boolean> {
    if (profileBusy) return false;
    profileBusy = true;
    try {
      profilesState = await api.createProfile(input);
      resetTransientPageState();
      await loadData();
      profileDialogOpen = false;
      return true;
    } catch (err) {
      showAlert(t("profile.createErrorTitle"), String(err));
      return false;
    } finally {
      profileBusy = false;
    }
  }

  async function handleUpdateProfile(input: UpdateProfileInput): Promise<boolean> {
    if (profileBusy) return false;
    profileBusy = true;
    try {
      profilesState = await api.updateProfile(input);
      return true;
    } catch (err) {
      showAlert(t("profile.updateErrorTitle"), String(err));
      return false;
    } finally {
      profileBusy = false;
    }
  }

  function handleRequestDeleteProfile(profile: ProfileEntry) {
    requestConfirm({
      title: t("profile.deleteConfirmTitle", { name: profile.name }),
      description: t("profile.deleteConfirmDesc", { name: profile.name }),
      confirmText: t("profile.deleteConfirmBtn"),
      confirmVariant: "destructive",
      onConfirm: async () => {
        if (profileBusy) return;
        profileBusy = true;
        try {
          profilesState = await api.deleteProfile(profile.id);
        } catch (err) {
          showAlert(t("profile.deleteErrorTitle"), String(err));
        } finally {
          profileBusy = false;
        }
      },
    });
  }

  async function loadData() {
    loading = true;
    loadError = null;
    try {
      const [
        nextSummary,
        nextAccounts,
        nextIncome,
        nextExpenses,
        nextBuffs,
        nextSubs,
      ] = await Promise.all([
        api.getSummary(),
        api.getAccounts(),
        api.getIncomeList(),
        api.getExpensesList(),
        api.getBuffs(),
        api.getSubscriptions(),
      ]);

      summary = nextSummary;
      accounts = nextAccounts;
      incomeList = nextIncome;
      expenseList = nextExpenses;
      buffsList = nextBuffs;
      subsList = nextSubs;

      // Refresh managed account reference if active
      if (managingAccount) {
        const refreshed = accounts.find(
          (a) => toIdString(a.id) === toIdString(managingAccount?.id),
        );
        if (refreshed) {
          managingAccount = refreshed;
        } else {
          managingAccount = null;
        }
      }
    } catch (err) {
      const message = String(err);
      loadError = message;
      console.error("Failed to load data from SurrealDB:", err);
    } finally {
      loading = false;
    }
  }

  // ==========================================
  // User Actions (Handlers with Modal Dialogs)
  // ==========================================
  async function handleCreateIncome(data: {
    bitsM: number;
    rate?: number | null;
    currency?: string | null;
    date: string;
    session?: string;
    notes?: string;
  }) {
    if (data.bitsM <= 0) return;
    try {
      await api.createIncome({
        date: data.date,
        session_label: data.session || null,
        bits: data.bitsM * activeUnitDivisor,
        rate_per_million: data.rate && data.rate > 0 ? Number(data.rate) : null,
        currency: data.currency || null,
        notes: data.notes || null,
      });
      addEntryDialogOpen = false;
      editingItem = null;
      await loadData();
    } catch (err) {
      showAlert(t("alert.createIncomeError"), String(err));
    }
  }

  function handleEditIncome(inc: Income) {
    editingItem = inc;
    dialogEntryType = "income";
    addEntryDialogOpen = true;
  }

  async function handleUpdateIncome(
    id: RecordIdLike,
    data: {
      bitsM: number;
      rate?: number | null;
      currency?: string | null;
      date: string;
      session?: string;
      notes?: string;
    },
  ) {
    if (data.bitsM <= 0) return;
    try {
      await api.updateIncome({
        id,
        date: data.date,
        session_label: data.session || null,
        bits: data.bitsM * activeUnitDivisor,
        rate_per_million: data.rate && data.rate > 0 ? Number(data.rate) : null,
        currency: data.currency || null,
        notes: data.notes || null,
      });
      addEntryDialogOpen = false;
      editingItem = null;
      await loadData();
    } catch (err) {
      showAlert(t("alert.updateIncomeError"), String(err));
    }
  }

  function handleDeleteIncome(id: RecordIdLike) {
    requestConfirm({
      title: t("confirm.deleteIncomeTitle"),
      description: t("confirm.deleteIncomeDesc"),
      confirmText: t("confirm.deleteIncomeBtn"),
      confirmVariant: "destructive",
      onConfirm: async () => {
        try {
          await api.deleteIncome(id);
          await loadData();
        } catch (err) {
          showAlert(t("alert.deleteIncomeError"), String(err));
        }
      },
    });
  }

  async function handleCreateExpense(data: {
    label: string;
    amount: number;
    date: string;
    notes?: string;
  }) {
    if (!data.label || data.amount <= 0) return;
    try {
      await api.createExpense({
        date: data.date,
        label: data.label,
        amount_idr: Number(data.amount),
        notes: data.notes || null,
      });
      addEntryDialogOpen = false;
      editingItem = null;
      await loadData();
    } catch (err) {
      showAlert(t("alert.createExpenseError"), String(err));
    }
  }

  function handleEditExpense(exp: Expense) {
    editingItem = exp;
    dialogEntryType = "expense";
    addEntryDialogOpen = true;
  }

  async function handleUpdateExpense(
    id: RecordIdLike,
    data: {
      label: string;
      amount: number;
      date: string;
      notes?: string;
    },
  ) {
    if (!data.label || data.amount <= 0) return;
    try {
      await api.updateExpense({
        id,
        date: data.date,
        label: data.label,
        amount_idr: Number(data.amount),
        notes: data.notes || null,
      });
      addEntryDialogOpen = false;
      editingItem = null;
      await loadData();
    } catch (err) {
      showAlert(t("alert.updateExpenseError"), String(err));
    }
  }

  function handleDeleteExpense(id: RecordIdLike) {
    requestConfirm({
      title: t("confirm.deleteExpenseTitle"),
      description: t("confirm.deleteExpenseDesc"),
      confirmText: t("confirm.deleteExpenseBtn"),
      confirmVariant: "destructive",
      onConfirm: async () => {
        try {
          await api.deleteExpense(id);
          await loadData();
        } catch (err) {
          showAlert(t("alert.deleteExpenseError"), String(err));
        }
      },
    });
  }

  async function handleCreateAccount(data: {
    name: string;
    notes?: string;
    category?: AccountCategory;
    faction?: string | null;
  }) {
    if (!data.name) return;
    try {
      await api.createAccount({
        name: data.name,
        notes: data.notes || null,
        category: data.category || "active",
        faction: data.faction || null,
      });
      addEntryDialogOpen = false;
      editingItem = null;
      await loadData();
    } catch (err) {
      showAlert(t("alert.createAccountError"), String(err));
    }
  }

  function handleEditAccount(acc: Account) {
    editingItem = acc;
    dialogEntryType = "account";
    addEntryDialogOpen = true;
  }

  async function handleUpdateAccount(
    id: RecordIdLike,
    data: { name: string; notes?: string; category: AccountCategory; faction?: string | null },
  ) {
    if (!data.name) return;
    try {
      await api.updateAccount({
        id,
        name: data.name,
        notes: data.notes || null,
        category: data.category,
        faction: data.faction || null,
      });
      addEntryDialogOpen = false;
      editingItem = null;
      await loadData();
    } catch (err) {
      showAlert(t("alert.updateAccountError"), String(err));
    }
  }

  async function handleExportJson() {
    try {
      const backup = await api.exportBackupJson();
      const jsonStr = JSON.stringify(backup, null, 2);
      const blob = new Blob([jsonStr], { type: "application/json" });
      const profileSlug = activeProfileName
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, "-")
        .replace(/^-+|-+$/g, "");
      const defaultFileName = profileSlug
        ? `super-farm-backup-${profileSlug}-${getTodayDateStr()}.json`
        : `super-farm-backup-${getTodayDateStr()}.json`;
      let savedFileName: string | null = null;

      if ("showSaveFilePicker" in window) {
        try {
          const handle = await (window as any).showSaveFilePicker({
            suggestedName: defaultFileName,
            types: [
              {
                description: "JSON Backup (*.json)",
                accept: { "application/json": [".json"] },
              },
            ],
          });
          const writable = await handle.createWritable();
          await writable.write(blob);
          await writable.close();
          savedFileName = handle.name || defaultFileName;
        } catch (err: any) {
          if (err?.name === "AbortError") {
            return;
          }
          console.warn("showSaveFilePicker failed; falling back to direct download:", err);
        }
      }

      if (!savedFileName) {
        const url = URL.createObjectURL(blob);
        const a = document.createElement("a");
        a.href = url;
        a.download = defaultFileName;
        document.body.appendChild(a);
        a.click();
        document.body.removeChild(a);
        URL.revokeObjectURL(url);
        savedFileName = defaultFileName;
      }

      showAlert(
        t("backup.exportCompleteTitle"),
        t("backup.exportCompleteDesc", { fileName: savedFileName }),
      );
    } catch (err) {
      showAlert(t("backup.exportFailedTitle"), String(err));
    }
  }

  async function processImportJsonFile(file: File) {
    try {
      const text = await file.text();
      const parsed = JSON.parse(text);
      if (!parsed || typeof parsed !== "object" || !Array.isArray(parsed.accounts)) {
        throw new Error("Invalid JSON backup structure");
      }
      requestConfirm({
        title: t("backup.importConfirmTitle"),
        description: t("backup.importConfirmDesc", {
          fileName: file.name,
          accounts: parsed.accounts?.length ?? 0,
          income: parsed.income?.length ?? 0,
          expenses: parsed.expenses?.length ?? 0,
        }),
        confirmText: t("backup.importConfirmBtn"),
        confirmVariant: "default",
        onConfirm: async () => {
          try {
            const res = await api.importBackupJson(parsed);
            await loadData();
            showAlert(
              t("backup.importCompleteTitle"),
              t("backup.importCompleteDesc", {
                accounts: res.accounts,
                income: res.income,
                expenses: res.expenses,
                backupFolder: res.backup_folder,
              }),
            );
          } catch (err) {
            showAlert(t("backup.importFailedTitle"), String(err));
          }
        },
      });
    } catch (err) {
      showAlert(t("backup.importFailedTitle"), String(err));
    }
  }

  async function handleImportJsonTrigger() {
    if ("showOpenFilePicker" in window) {
      try {
        const [handle] = await (window as any).showOpenFilePicker({
          multiple: false,
          types: [
            {
              description: "JSON Backup (*.json)",
              accept: { "application/json": [".json"] },
            },
          ],
        });
        if (handle) {
          const file = await handle.getFile();
          await processImportJsonFile(file);
        }
        return;
      } catch (err: any) {
        if (err?.name === "AbortError") {
          return;
        }
        console.warn("showOpenFilePicker failed; falling back to file input:", err);
      }
    }

    if (jsonFileInput) {
      jsonFileInput.value = "";
      jsonFileInput.click();
    }
  }

  async function handleImportJsonFile(e: Event) {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    await processImportJsonFile(file);
  }

  function handleRepairDatabase() {
    requestConfirm({
      title: t("backup.repairConfirmTitle"),
      description: t("backup.repairConfirmDesc"),
      confirmText: t("backup.repairConfirmBtn"),
      confirmVariant: "destructive",
      onConfirm: async () => {
        try {
          const res = await api.repairCorruptedAccounts();
          await loadData();
          showAlert(
            t("backup.repairCompleteTitle"),
            t("backup.repairCompleteDesc", {
              backupFolder: res.backup_folder,
              accounts: res.restored_accounts,
            }),
          );
        } catch (err) {
          showAlert(t("backup.repairFailedTitle"), String(err));
        }
      },
    });
  }

  async function handleUpdateAccountCategory(
    id: RecordIdLike,
    category: AccountCategory,
  ) {
    try {
      await api.updateAccountCategory(id, category);
      await loadData();
    } catch (err) {
      showAlert(t("alert.updateCategoryError"), String(err));
    }
  }

  function handleDeleteAccount(id: RecordIdLike) {
    requestConfirm({
      title: t("confirm.deleteAccountTitle"),
      description: t("confirm.deleteAccountDesc"),
      confirmText: t("confirm.deleteAccountBtn"),
      confirmVariant: "destructive",
      onConfirm: async () => {
        try {
          const idStr = toIdString(id);
          await api.deleteAccount(id);
          if (managingAccount && toIdString(managingAccount.id) === idStr) {
            managingAccount = null;
          }
          await loadData();
        } catch (err) {
          showAlert(t("alert.deleteAccountError"), String(err));
        }
      },
    });
  }

  async function handleCreateBuff(data: {
    name: string;
    period: string;
    startDate?: string;
    endDate?: string;
    customExpiry?: string;
    cost?: number;
  }) {
    if (!data.name || !managingAccount?.id) return;
    try {
      const now = new Date();
      let started_at = now.toISOString();
      let expires_at = "";
      if (data.period === "weekly") {
        expires_at = new Date(
          now.getTime() + 7 * 24 * 60 * 60 * 1000,
        ).toISOString();
      } else if (data.period === "monthly") {
        expires_at = new Date(
          now.getTime() + 30 * 24 * 60 * 60 * 1000,
        ).toISOString();
      } else {
        const endDateStr = data.endDate || data.customExpiry;
        if (!endDateStr) {
          showAlert(
            t("alert.expiryRequiredTitle"),
            t("alert.expiryRequiredDesc"),
          );
          return;
        }
        if (data.startDate) {
          started_at = new Date(data.startDate + "T00:00:00").toISOString();
        }
        expires_at = new Date(endDateStr + "T23:59:59").toISOString();
      }

      await api.createBuff({
        account_id: toIdString(managingAccount.id),
        name: data.name,
        period: data.period,
        started_at,
        expires_at,
        cost_idr: data.cost && data.cost > 0 ? Number(data.cost) : null,
      });
      await loadData();
    } catch (err) {
      showAlert(t("alert.createBuffError"), String(err));
    }
  }

  async function handleUpdateBuff(data: {
    id: RecordIdLike;
    name: string;
    period: string;
    expires_at: string;
    cost_idr?: number | null;
  }) {
    try {
      await api.updateBuff(data);
      await loadData();
    } catch (err) {
      showAlert(t("alert.updateBuffError"), String(err));
    }
  }

  function handleDeleteBuff(id: RecordIdLike) {
    requestConfirm({
      title: t("confirm.deleteBuffTitle"),
      description: t("confirm.deleteBuffDesc"),
      confirmText: t("confirm.deleteBuffBtn"),
      confirmVariant: "destructive",
      onConfirm: async () => {
        try {
          await api.deleteBuff(id);
          await loadData();
        } catch (err) {
          showAlert(t("alert.deleteBuffError"), String(err));
        }
      },
    });
  }

  async function handleCreateSubscription(data: {
    name: string;
    startDate: string;
    endDate: string;
    cost: number;
  }) {
    if (!data.name || !managingAccount?.id) return;
    try {
      await api.createSubscription({
        account_id: toIdString(managingAccount.id),
        name: data.name,
        start_date: data.startDate,
        end_date: data.endDate,
        cost_idr: data.cost > 0 ? Number(data.cost) : null,
      });
      await loadData();
    } catch (err) {
      showAlert(t("alert.createSubError"), String(err));
    }
  }

  function handleDeleteSubscription(id: RecordIdLike) {
    requestConfirm({
      title: t("confirm.deleteSubTitle"),
      description: t("confirm.deleteSubDesc"),
      confirmText: t("confirm.deleteSubBtn"),
      confirmVariant: "destructive",
      onConfirm: async () => {
        try {
          await api.deleteSubscription(id);
          await loadData();
        } catch (err) {
          showAlert(t("alert.deleteSubError"), String(err));
        }
      },
    });
  }

  function openAddEntryModal() {
    editingItem = null;
    if (activeTab === "income") dialogEntryType = "income";
    else if (activeTab === "expenses") dialogEntryType = "expense";
    else dialogEntryType = "account";
    addEntryDialogOpen = true;
  }

  onMount(() => {
    loadGamesAndProfiles().then(() => loadData());
    const timer = window.setInterval(() => {
      nowTick = new Date();
    }, 30_000);
    return () => window.clearInterval(timer);
  });
</script>

<div
  class="min-h-screen bg-background text-foreground flex flex-col font-sans select-none"
>
  <!-- 1. TOP WINDOW BAR (Brand, Profile Switcher, Game Selector, DB Status, Scale, Language, Theme, Refresh, Backup) -->
  <TopBar
    {loading}
    games={gamesState.games}
    activeGameId={gamesState.active_game_id}
    profiles={activeGameProfiles}
    allProfiles={profilesState.profiles}
    activeProfileId={profilesState.active_profile_id}
    onSwitchGame={handleSwitchGame}
    onOpenGames={() => (gameDialogOpen = true)}
    onSwitchProfile={handleSwitchProfile}
    onOpenProfiles={() => (profileDialogOpen = true)}
    onRefresh={loadData}
    onOpenBackup={() => (backupDialogOpen = true)}
  />

  <!-- 2. MAIN VIEWPORT -->
  <main
    class="flex-1 max-w-[1600px] w-full mx-auto p-4 sm:p-5 lg:p-6 space-y-5 sm:space-y-6"
  >
    {#if loadError}
      <div
        class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 rounded-lg border border-destructive/40 bg-destructive/10 px-4 py-3 text-sm text-destructive"
      >
        <span>{t("toolbar.failedLoad", { error: loadError })}</span>
        <div class="flex items-center gap-2 self-start sm:self-auto shrink-0">
          {#if loadError.includes("Invalid revision") || loadError.includes("Versioned error")}
            <Button
              size="sm"
              variant="destructive"
              class="h-8 text-xs cursor-pointer"
              onclick={handleRepairDatabase}
            >
              {t("backup.repairBtn")}
            </Button>
          {/if}
          <Button
            size="sm"
            variant="outline"
            class="h-8 text-xs cursor-pointer"
            onclick={loadData}
          >
            {t("common.retry")}
          </Button>
        </div>
      </div>
    {/if}

    <!-- DASHBOARD OVERVIEW -->
    <div class="space-y-5 sm:space-y-6">
      <!-- Page Title & Localized Date context -->
      <div>
        <h2
          class="text-2xl sm:text-3xl font-bold tracking-tight text-foreground"
        >
          Dashboard
        </h2>
        <p class="text-xs sm:text-sm text-muted-foreground">
          {getFormattedHeaderDate(nowTick, i18n.current)} ({selectedGame.name} · {activeProfileName})
        </p>
      </div>

      <!-- 4-Card Overview KPI Grid -->
      <KpiGrid
        summary={periodSummary}
        activeGame={selectedGame}
        incomeCount={dateFilteredIncome.length}
        expensesCount={dateFilteredExpenses.length}
      />

      <!-- Period Filter Bar (Diatas Tabel) -->
      <PeriodFilter
        bind:mode={periodMode}
        bind:refDate={filterRefDate}
        bind:customStartDate
        bind:customEndDate
        activeRange={activeDateRange}
        incomeCount={dateFilteredIncome.length}
        expensesCount={dateFilteredExpenses.length}
        onReset={() => {
          periodMode = "all";
          filterRefDate = new Date();
          customStartDate = "";
          customEndDate = "";
        }}
      />

      <!-- Main Card with Segmented Controls Tabs -->
      <Card.Root class="shadow-xs border-border bg-card overflow-hidden">
        <Tabs.Root
          value={activeTab}
          onValueChange={(val) => (activeTab = val)}
          class="w-full space-y-0"
        >
          <!-- Card Header Toolbar -->
          <div
            class="p-3.5 sm:p-4 md:p-5 flex flex-col md:flex-row items-stretch md:items-center justify-between gap-3 border-b border-border"
          >
            <!-- Segmented Tabs -->
            <Tabs.List
              class="h-9 p-1 bg-muted/60 border border-border rounded-lg inline-flex items-center gap-1 shrink-0 overflow-x-auto max-w-full"
            >
              <Tabs.Trigger
                value="income"
                class="text-xs px-3 py-1 gap-1.5 flex items-center"
              >
                <Coins class="w-3.5 h-3.5" />
                <span>{t("tabs.income")}</span>
              </Tabs.Trigger>
              <Tabs.Trigger
                value="expenses"
                class="text-xs px-3 py-1 gap-1.5 flex items-center"
              >
                <Receipt class="w-3.5 h-3.5" />
                <span>{t("tabs.expenses")}</span>
              </Tabs.Trigger>
              <Tabs.Trigger
                value="accounts"
                class="text-xs px-3 py-1 gap-1.5 flex items-center"
              >
                <Bot class="w-3.5 h-3.5" />
                <span>{t("tabs.accounts")}</span>
                <Badge
                  variant="secondary"
                  class="ml-0.5 h-4 px-1.5 text-[10px] font-semibold rounded"
                >
                  {accounts.length}
                </Badge>
              </Tabs.Trigger>
            </Tabs.List>

            <!-- Search Bar & Add Entry Action -->
            <div
              class="flex items-center gap-2 sm:gap-2.5 flex-wrap sm:flex-nowrap justify-end"
            >
              <div class="relative w-full sm:w-56 md:w-60 min-w-[180px]">
                <Search
                  class="w-3.5 h-3.5 absolute left-3 top-2.5 text-muted-foreground pointer-events-none"
                />
                <Input
                  placeholder={t("common.searchPlaceholder")}
                  bind:value={searchQuery}
                  class="h-8.5 pl-8 text-xs bg-muted/40 rounded-lg border-border"
                />
              </div>

              <!-- Export Excel Button with Tooltip -->
              <Tooltip.Root>
                <Tooltip.Trigger>
                  {#snippet child({ props })}
                    <Button
                      {...props}
                      variant="outline"
                      size="sm"
                      class="h-8.5 px-3 text-xs rounded-lg gap-1.5 font-medium whitespace-nowrap cursor-pointer hover:bg-muted"
                      onclick={handleExportToExcel}
                      disabled={exporting}
                      aria-label="Export to Excel"
                    >
                      <FileXls
                        class="w-4 h-4 text-emerald-600 dark:text-emerald-400"
                      />
                      <span
                        >{exporting
                          ? t("toolbar.exporting")
                          : t("toolbar.exportExcel")}</span
                      >
                    </Button>
                  {/snippet}
                </Tooltip.Trigger>
                <Tooltip.Content side="top">
                  {t("toolbar.exportTooltip")}
                </Tooltip.Content>
              </Tooltip.Root>

              <Button
                size="sm"
                class="h-8.5 px-3.5 text-xs rounded-lg gap-1.5 font-medium whitespace-nowrap cursor-pointer"
                onclick={openAddEntryModal}
              >
                <Plus class="w-3.5 h-3.5" />
                <span>{t("toolbar.addEntry")}</span>
              </Button>
            </div>
          </div>

          <!-- Tab 1: Accounts -->
          <Tabs.Content value="accounts" class="m-0 focus-visible:outline-none">
            <AccountsTable
              accounts={filteredAccounts}
              buffs={buffsList}
              subscriptions={subsList}
              factions={selectedGame.factions ?? []}
              now={nowTick}
              onManageAccount={(acc) => (managingAccount = acc)}
              onEditAccount={handleEditAccount}
              onUpdateCategory={handleUpdateAccountCategory}
              onDeleteAccount={handleDeleteAccount}
            />
          </Tabs.Content>

          <!-- Tab 2: Income Ledger -->
          <Tabs.Content value="income" class="m-0 focus-visible:outline-none">
            <IncomeTable
              incomeList={filteredIncome}
              totalIncomeIdr={filteredIncomeTotalIdr}
              periodLabel={isPeriodFiltered ? activeDateRange.label : ""}
              activeGame={selectedGame}
              onEditIncome={handleEditIncome}
              onDeleteIncome={handleDeleteIncome}
            />
          </Tabs.Content>

          <!-- Tab 3: Expenses Ledger -->
          <Tabs.Content value="expenses" class="m-0 focus-visible:outline-none">
            <ExpensesTable
              expenseList={filteredExpenses}
              totalExpensesIdr={filteredExpenseTotalIdr}
              periodLabel={isPeriodFiltered ? activeDateRange.label : ""}
              onEditExpense={handleEditExpense}
              onDeleteExpense={handleDeleteExpense}
            />
          </Tabs.Content>
        </Tabs.Root>
      </Card.Root>
    </div>
  </main>

  <!-- 3. ADD / EDIT ENTRY MODAL DIALOG (Income / Expense / Account) -->
  <AddEntryDialog
    bind:open={addEntryDialogOpen}
    entryType={dialogEntryType}
    lastUsedRate={summary.last_used_rate}
    activeGame={selectedGame}
    {editingItem}
    onCreateIncome={handleCreateIncome}
    onUpdateIncome={handleUpdateIncome}
    onCreateExpense={handleCreateExpense}
    onUpdateExpense={handleUpdateExpense}
    onCreateAccount={handleCreateAccount}
    onUpdateAccount={handleUpdateAccount}
  />

  <!-- Hidden file input for JSON Backup Restore -->
  <input
    bind:this={jsonFileInput}
    type="file"
    accept=".json,application/json"
    class="hidden"
    onchange={handleImportJsonFile}
  />

  <!-- 4. ACCOUNT OPERATIONS & BUFF MODAL DIALOG -->
  {#if managingAccount}
    <AccountOperations
      open={!!managingAccount}
      account={managingAccount}
      buffs={managingAccountBuffs}
      subscription={managingAccountSub}
      now={nowTick}
      onClose={() => (managingAccount = null)}
      onUpdateCategory={handleUpdateAccountCategory}
      onCreateBuff={handleCreateBuff}
      onUpdateBuff={handleUpdateBuff}
      onDeleteBuff={handleDeleteBuff}
      onCreateSubscription={handleCreateSubscription}
      onDeleteSubscription={handleDeleteSubscription}
      onDeleteAccount={handleDeleteAccount}
    />
  {/if}

  <!-- 5. BACKUP & RESTORE JSON MODAL DIALOG -->
  <BackupDialog
    bind:open={backupDialogOpen}
    onExportJson={handleExportJson}
    onImportJson={handleImportJsonTrigger}
  />

  <!-- 6. SAVE PROFILE MANAGEMENT MODAL DIALOG -->
  <ProfileDialog
    bind:open={profileDialogOpen}
    profiles={activeGameProfiles}
    activeProfileId={profilesState.active_profile_id}
    busy={profileBusy}
    onSwitch={handleSwitchProfile}
    onCreate={handleCreateProfile}
    onUpdate={handleUpdateProfile}
    onRequestDelete={handleRequestDeleteProfile}
  />

  <!-- 7. GAME MANAGEMENT MODAL DIALOG -->
  <GameDialog
    bind:open={gameDialogOpen}
    games={gamesState.games}
    activeGameId={gamesState.active_game_id}
    busy={gameBusy}
    onSwitch={handleSwitchGame}
    onCreate={handleCreateGame}
    onUpdate={handleUpdateGame}
    onRequestDelete={handleRequestDeleteGame}
  />

  <!-- 8. CONFIRMATION & ALERT MODAL DIALOG -->
  <ConfirmDialog
    bind:open={confirmDialog.open}
    title={confirmDialog.title}
    description={confirmDialog.description}
    confirmText={confirmDialog.confirmText}
    confirmVariant={confirmDialog.confirmVariant}
    isAlert={confirmDialog.isAlert}
    onConfirm={confirmDialog.onConfirm}
  />
</div>
