<script lang="ts">
  /**
   * Super Farm - Main Dashboard Page Coordinator
   *
   * Orchestrates reactive state (Svelte 5 runes), invokes Tauri backend commands,
   * and renders modular dashboard views (TopBar, KpiGrid, AccountsTable, IncomeTable,
   * ExpensesTable, AccountOperations, AddEntryDialog, ConfirmDialog).
   */
  import { onMount } from "svelte";
  import { api } from "$lib/api.js";
  import {
    toIdString,
    toRecordKey,
    getFormattedHeaderDate,
    getTodayDateStr,
  } from "$lib/formatters.js";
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
  } from "$lib/types.js";

  // Section Components
  import TopBar from "$lib/components/dashboard/TopBar.svelte";
  import KpiGrid from "$lib/components/dashboard/KpiGrid.svelte";
  import AccountsTable from "$lib/components/dashboard/AccountsTable.svelte";
  import IncomeTable from "$lib/components/dashboard/IncomeTable.svelte";
  import ExpensesTable from "$lib/components/dashboard/ExpensesTable.svelte";
  import AccountOperations from "$lib/components/dashboard/AccountOperations.svelte";
  import AddEntryDialog from "$lib/components/dashboard/AddEntryDialog.svelte";
  import ConfirmDialog from "$lib/components/dashboard/ConfirmDialog.svelte";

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

  // Game Selector active state
  let selectedGame = $state<GameOption>({
    id: "dsr",
    name: "Digimon Super Rumble",
    sub: "DSR · 4 Bots · Bits Currency",
    code: "DSR · Bits",
    initial: "D",
    active: true,
  });

  // Modal Dialog states
  let addEntryDialogOpen = $state(false);
  let dialogEntryType = $state<"income" | "expense" | "account">("income");
  let editingItem = $state<Income | Expense | null>(null);

  // Excel Export State & Handler
  let exporting = $state(false);

  async function handleExportToExcel() {
    if (exporting) return;
    exporting = true;
    try {
      const savedFileName = await exportDashboardToExcel({
        game: selectedGame,
        summary,
        income: incomeList,
        expenses: expenseList,
        accounts,
        buffs: buffsList,
        subscriptions: subsList,
      });
      if (savedFileName) {
        showAlert(
          "Export Complete",
          `Spreadsheet exported successfully:\n\n${savedFileName}`,
        );
      }
    } catch (err: any) {
      console.error("Export to Excel failed:", err);
      showAlert("Export Failed", err?.message || String(err));
    } finally {
      exporting = false;
    }
  }

  // Reusable Confirmation & Alert Modal Dialog State
  let confirmDialog = $state({
    open: false,
    title: "Confirm Action",
    description: "Are you sure you want to proceed?",
    confirmText: "Delete",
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
      confirmText: options.confirmText ?? "Delete",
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
      confirmText: "OK",
      confirmVariant: "default",
      isAlert: true,
      onConfirm: () => {},
    };
  }

  // Domain state collections
  let summary = $state<BitFarmSummary>({
    total_bits: 0,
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
  // Filtered Derived Lists for Search
  // ==========================================
  let filteredAccounts = $derived(
    accounts.filter((a) =>
      searchQuery
        ? a.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
          (a.notes && a.notes.toLowerCase().includes(searchQuery.toLowerCase()))
        : true,
    ),
  );

  let filteredIncome = $derived(
    incomeList.filter((inc) =>
      searchQuery
        ? (inc.session_label &&
            inc.session_label
              .toLowerCase()
              .includes(searchQuery.toLowerCase())) ||
          inc.date.includes(searchQuery) ||
          (inc.notes &&
            inc.notes.toLowerCase().includes(searchQuery.toLowerCase()))
        : true,
    ),
  );

  let filteredExpenses = $derived(
    expenseList.filter((exp) =>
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
        (inc.rate_per_million
          ? (inc.bits / 1_000_000) * inc.rate_per_million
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
  // Backend Data Synchronization
  // ==========================================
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
    date: string;
    session?: string;
    notes?: string;
  }) {
    if (data.bitsM <= 0) return;
    try {
      await api.createIncome({
        date: data.date,
        session_label: data.session || null,
        bits: data.bitsM * 1_000_000,
        rate_per_million: data.rate && data.rate > 0 ? Number(data.rate) : null,
        notes: data.notes || null,
      });
      addEntryDialogOpen = false;
      editingItem = null;
      await loadData();
    } catch (err) {
      showAlert("Error Recording Income", String(err));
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
        bits: data.bitsM * 1_000_000,
        rate_per_million: data.rate && data.rate > 0 ? Number(data.rate) : null,
        notes: data.notes || null,
      });
      addEntryDialogOpen = false;
      editingItem = null;
      await loadData();
    } catch (err) {
      showAlert("Error Updating Income", String(err));
    }
  }

  function handleDeleteIncome(id: RecordIdLike) {
    requestConfirm({
      title: "Delete Income Record",
      description:
        "Are you sure you want to delete this bits sales entry? This action cannot be undone.",
      confirmText: "Delete Record",
      confirmVariant: "destructive",
      onConfirm: async () => {
        try {
          await api.deleteIncome(id);
          await loadData();
        } catch (err) {
          showAlert("Error Deleting Income", String(err));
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
      showAlert("Error Logging Expense", String(err));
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
      showAlert("Error Updating Expense", String(err));
    }
  }

  function handleDeleteExpense(id: RecordIdLike) {
    requestConfirm({
      title: "Delete Expense Record",
      description:
        "Are you sure you want to delete this expense record? This action cannot be undone.",
      confirmText: "Delete Expense",
      confirmVariant: "destructive",
      onConfirm: async () => {
        try {
          await api.deleteExpense(id);
          await loadData();
        } catch (err) {
          showAlert("Error Deleting Expense", String(err));
        }
      },
    });
  }

  async function handleCreateAccount(data: { name: string; notes?: string; category?: AccountCategory }) {
    if (!data.name) return;
    try {
      await api.createAccount({
        name: data.name,
        notes: data.notes || null,
        category: data.category || "active",
      });
      addEntryDialogOpen = false;
      await loadData();
    } catch (err) {
      showAlert("Error Creating Account", String(err));
    }
  }

  async function handleUpdateAccountCategory(id: RecordIdLike, category: AccountCategory) {
    try {
      await api.updateAccountCategory(id, category);
      await loadData();
    } catch (err) {
      showAlert("Error Updating Account Category", String(err));
    }
  }

  function handleDeleteAccount(id: RecordIdLike) {
    requestConfirm({
      title: "Delete Bot Account",
      description:
        "Deleting this bot account will also permanently remove all of its associated buff timers and subscriptions. Continue?",
      confirmText: "Delete Account",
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
          showAlert("Error Deleting Account", String(err));
        }
      },
    });
  }

  async function handleCreateBuff(data: {
    name: string;
    period: string;
    customExpiry: string;
    cost: number;
  }) {
    if (!data.name || !managingAccount?.id) return;
    try {
      const now = new Date();
      const started_at = now.toISOString();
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
        if (!data.customExpiry) {
          showAlert(
            "Expiry Date Required",
            "Please choose an expiry date for a custom-period buff.",
          );
          return;
        }
        expires_at = new Date(data.customExpiry + "T23:59:59").toISOString();
      }

      await api.createBuff({
        account_id: toIdString(managingAccount.id),
        name: data.name,
        period: data.period,
        started_at,
        expires_at,
        cost_idr: data.cost > 0 ? Number(data.cost) : null,
      });
      await loadData();
    } catch (err) {
      showAlert("Error Provisioning Buff", String(err));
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
      showAlert("Error Updating Buff", String(err));
    }
  }

  function handleDeleteBuff(id: RecordIdLike) {
    requestConfirm({
      title: "Delete Buff Timer",
      description:
        "Are you sure you want to remove this buff timer? This action cannot be undone.",
      confirmText: "Delete Buff",
      confirmVariant: "destructive",
      onConfirm: async () => {
        try {
          await api.deleteBuff(id);
          await loadData();
        } catch (err) {
          showAlert("Error Deleting Buff", String(err));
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
      showAlert("Error Updating Subscription", String(err));
    }
  }

  function handleDeleteSubscription(id: RecordIdLike) {
    requestConfirm({
      title: "Remove Subscription",
      description:
        "Are you sure you want to remove this subscription record? This action cannot be undone.",
      confirmText: "Remove Subscription",
      confirmVariant: "destructive",
      onConfirm: async () => {
        try {
          await api.deleteSubscription(id);
          await loadData();
        } catch (err) {
          showAlert("Error Removing Subscription", String(err));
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
    loadData();
    const timer = window.setInterval(() => {
      nowTick = new Date();
    }, 30_000);
    return () => window.clearInterval(timer);
  });
</script>

<div
  class="min-h-screen bg-background text-foreground flex flex-col font-sans select-none"
>
  <!-- 1. TOP WINDOW BAR (Traffic lights, Brand, Game Selector Dropdown on Right) -->
  <TopBar
    {loading}
    bind:selectedGame
    onRefresh={loadData}
    onAddGame={() =>
      showAlert(
        "Game Integrations",
        "More games can be added and configured via game settings.",
      )}
  />

  <!-- 2. MAIN VIEWPORT -->
  <main
    class="flex-1 max-w-[1600px] w-full mx-auto p-4 sm:p-6 lg:p-8 space-y-6"
  >
    {#if loadError}
      <div
        class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 rounded-lg border border-destructive/40 bg-destructive/10 px-4 py-3 text-sm text-destructive"
      >
        <span>Failed to load dashboard data: {loadError}</span>
        <Button
          size="sm"
          variant="outline"
          class="h-8 text-xs cursor-pointer self-start sm:self-auto"
          onclick={loadData}
        >
          Retry
        </Button>
      </div>
    {/if}

    <!-- DASHBOARD OVERVIEW (Screens 1, 2 & 3) -->
    <div class="space-y-6">
      <!-- Page Title & Timezone context -->
      <div>
        <h2
          class="text-2xl sm:text-3xl font-bold tracking-tight text-foreground"
        >
          Dashboard
        </h2>
        <p class="text-xs sm:text-sm text-muted-foreground">
          {getFormattedHeaderDate()} ({selectedGame.name})
        </p>
      </div>

      <!-- 4-Card Overview KPI Grid -->
      <KpiGrid
        {summary}
        incomeCount={incomeList.length}
        expensesCount={expenseList.length}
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
            class="p-4 sm:p-5 flex flex-col sm:flex-row items-stretch sm:items-center justify-between gap-3 border-b border-border"
          >
            <!-- Segmented Tabs -->
            <Tabs.List
              class="h-9 p-1 bg-muted/60 border border-border rounded-lg inline-flex items-center gap-1"
            >
              <Tabs.Trigger value="income" class="text-xs px-3 py-1 gap-1.5 flex items-center">
                <Coins class="w-3.5 h-3.5" />
                <span>Income</span>
              </Tabs.Trigger>
              <Tabs.Trigger value="expenses" class="text-xs px-3 py-1 gap-1.5 flex items-center">
                <Receipt class="w-3.5 h-3.5" />
                <span>Expenses</span>
              </Tabs.Trigger>
              <Tabs.Trigger value="accounts" class="text-xs px-3 py-1 gap-1.5 flex items-center">
                <Bot class="w-3.5 h-3.5" />
                <span>Accounts</span>
                <Badge
                  variant="secondary"
                  class="ml-0.5 h-4 px-1.5 text-[10px] font-semibold rounded"
                >
                  {accounts.length}
                </Badge>
              </Tabs.Trigger>
            </Tabs.List>

            <!-- Search Bar & Add Entry Action -->
            <div class="flex items-center gap-2.5">
              <div class="relative w-full sm:w-60">
                <Search
                  class="w-3.5 h-3.5 absolute left-3 top-2.5 text-muted-foreground pointer-events-none"
                />
                <Input
                  placeholder="Search items..."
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
                      <FileXls class="w-4 h-4 text-emerald-600 dark:text-emerald-400" />
                      <span>{exporting ? "Exporting..." : "Export Excel"}</span>
                    </Button>
                  {/snippet}
                </Tooltip.Trigger>
                <Tooltip.Content side="top">
                  Export complete financial report and bot records to Excel (.xlsx)
                </Tooltip.Content>
              </Tooltip.Root>

              <Button
                size="sm"
                class="h-8.5 px-3.5 text-xs rounded-lg gap-1.5 font-medium whitespace-nowrap cursor-pointer"
                onclick={openAddEntryModal}
              >
                <Plus class="w-3.5 h-3.5" />
                <span>+ Add Entry</span>
              </Button>
            </div>
          </div>

          <!-- Tab 1: Accounts (Screen 1 - No Status Column & No Bot Duration!) -->
          <Tabs.Content value="accounts" class="m-0 focus-visible:outline-none">
            <AccountsTable
              accounts={filteredAccounts}
              buffs={buffsList}
              subscriptions={subsList}
              now={nowTick}
              onManageAccount={(acc) => (managingAccount = acc)}
              onUpdateCategory={handleUpdateAccountCategory}
              onDeleteAccount={handleDeleteAccount}
            />
          </Tabs.Content>

          <!-- Tab 2: Income Ledger (Screen 2) -->
          <Tabs.Content value="income" class="m-0 focus-visible:outline-none">
            <IncomeTable
              incomeList={filteredIncome}
              totalIncomeIdr={filteredIncomeTotalIdr}
              onEditIncome={handleEditIncome}
              onDeleteIncome={handleDeleteIncome}
            />
          </Tabs.Content>

          <!-- Tab 3: Expenses Ledger (Screen 3) -->
          <Tabs.Content value="expenses" class="m-0 focus-visible:outline-none">
            <ExpensesTable
              expenseList={filteredExpenses}
              totalExpensesIdr={filteredExpenseTotalIdr}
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
    {editingItem}
    onCreateIncome={handleCreateIncome}
    onUpdateIncome={handleUpdateIncome}
    onCreateExpense={handleCreateExpense}
    onUpdateExpense={handleUpdateExpense}
    onCreateAccount={handleCreateAccount}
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
    />
  {/if}

  <!-- 5. CONFIRMATION & ALERT MODAL DIALOG (Replacing browser alert() and confirm()) -->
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
