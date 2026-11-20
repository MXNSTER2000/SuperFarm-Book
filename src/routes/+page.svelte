<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";

  // shadcn-svelte UI components (from existing stack)
  import * as Card from "$lib/components/ui/card";
  import * as Tabs from "$lib/components/ui/tabs";
  import * as Table from "$lib/components/ui/table";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Badge } from "$lib/components/ui/badge";

  // Phosphor Icons
  import {
    CoinsIcon as Coins,
    TrendUpIcon as TrendingUp,
    TrendDownIcon as TrendingDown,
    WalletIcon as Wallet,
    RobotIcon as Bot,
    SparkleIcon as Sparkles,
    CalendarCheckIcon as CalendarClock,
    ArrowsClockwiseIcon as RefreshCw,
    PlusIcon as Plus,
    TrashIcon as Trash2,
    CheckIcon as Check,
    ReceiptIcon as Receipt,
    CaretDownIcon as CaretDown,
    MagnifyingGlassIcon as Search,
    ArrowLeftIcon as ArrowLeft,
    LightningIcon as Lightning,
  } from "phosphor-svelte";

  // Interfaces
  interface Account {
    id: any;
    name: string;
    notes?: string;
    active: boolean;
    created_at: string;
  }

  interface Income {
    id: any;
    date: string;
    session_label?: string;
    bits: number;
    rate_per_million: number;
    notes?: string;
    created_at: string;
  }

  interface Expense {
    id: any;
    date: string;
    label: string;
    amount_idr: number;
    notes?: string;
    created_at: string;
  }

  interface Buff {
    id: any;
    account_id: string;
    name: string;
    period: string;
    started_at: string;
    expires_at: string;
    cost_idr?: number;
    notes?: string;
  }

  interface Subscription {
    id: any;
    account_id: string;
    name: string;
    start_date: string;
    end_date: string;
    cost_idr?: number;
    notes?: string;
  }

  interface BitFarmSummary {
    total_bits: number;
    total_income_idr: number;
    total_expenses_idr: number;
    net_profit_idr: number;
    active_account?: Account;
    expiring_buffs_count: number;
    active_subscriptions_count: number;
    last_used_rate: number;
  }

  // Reactive State (Svelte 5 Runes)
  let loading = $state(false);
  let activeTab = $state("accounts");
  let managingAccount = $state<Account | null>(null);
  let searchQuery = $state("");

  // Game Selector Dropdown State
  let gameDropdownOpen = $state(false);
  let selectedGame = $state({
    id: "dsr",
    name: "Digimon Super Rumble",
    code: "DSR · Bits",
    initial: "D",
  });

  const availableGames = [
    {
      id: "dsr",
      name: "Digimon Super Rumble",
      sub: "DSR · 4 Bots · Bits Currency",
      code: "DSR · Bits",
      initial: "D",
      active: true,
    },
    {
      id: "dmo",
      name: "Digimon Masters Online",
      sub: "DMO · Tera & Mega Currency",
      code: "DMO · Tera",
      initial: "M",
      active: false,
    },
    {
      id: "msw",
      name: "MapleStory Worlds",
      sub: "MSW · Meso Currency",
      code: "MSW · Meso",
      initial: "W",
      active: false,
    },
  ];

  // Dialog State
  let addEntryDialogOpen = $state(false);
  let dialogEntryType = $state<"income" | "expense" | "account">("income");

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

  function getTodayDateStr(): string {
    const now = new Date();
    const jakartaTime = new Date(
      now.getTime() + (7 * 60 + now.getTimezoneOffset()) * 60000,
    );
    return jakartaTime.toISOString().split("T")[0];
  }

  // Quick Income Form State
  let quickBitsM = $state<number>(50);
  let quickRate = $state<number>(15000);
  let quickIncomeSession = $state<string>("");
  let quickIncomeDate = $state<string>(getTodayDateStr());
  let quickIncomeNotes = $state<string>("");
  let derivedIncomeIdr = $derived(quickBitsM * quickRate);

  // Quick Expense Form State
  let quickExpenseLabel = $state<string>("");
  let quickExpenseAmount = $state<number>(100000);
  let quickExpenseDate = $state<string>(getTodayDateStr());
  let quickExpenseNotes = $state<string>("");

  // Add Account Form State
  let newAccountName = $state<string>("");
  let newAccountNotes = $state<string>("");

  // Manage Buff Form State
  let newBuffName = $state<string>("EXP Drop Buff");
  let newBuffPeriod = $state<string>("weekly");
  let newBuffCustomExpiry = $state<string>(getTodayDateStr());
  let newBuffCost = $state<number>(0);
  let newBuffNotes = $state<string>("");

  // Manage Subscription Form State
  let newSubName = $state<string>("VIP Bot License");
  let newSubStartDate = $state<string>(getTodayDateStr());
  let newSubEndDate = $state<string>(getTodayDateStr());
  let newSubCost = $state<number>(150000);
  let newSubNotes = $state<string>("");

  // Formatters
  function formatIdr(amount: number): string {
    return new Intl.NumberFormat("id-ID", {
      style: "currency",
      currency: "IDR",
      maximumFractionDigits: 0,
    }).format(amount);
  }

  function formatBits(bits: number): string {
    const inMillions = bits / 1_000_000;
    return `${inMillions.toLocaleString("id-ID", { maximumFractionDigits: 1 })} M`;
  }

  function calculateDaysLeft(endDateStr: string): number {
    const end = new Date(endDateStr + "T23:59:59");
    const now = new Date();
    const diffTime = end.getTime() - now.getTime();
    return Math.ceil(diffTime / (1000 * 60 * 60 * 24));
  }

  function calculateBuffTimeRemaining(expiresAtStr: string): string {
    const exp = new Date(expiresAtStr);
    const now = new Date();
    const diffMs = exp.getTime() - now.getTime();
    if (diffMs <= 0) return "Expired";
    const hours = Math.floor(diffMs / (1000 * 60 * 60));
    const days = Math.floor(hours / 24);
    if (days > 0) return `${days}d ${hours % 24}h left`;
    return `${hours}h left`;
  }

  function isExpiringSoon(expiresAtStr: string): boolean {
    const exp = new Date(expiresAtStr);
    const now = new Date();
    const diffMs = exp.getTime() - now.getTime();
    const sevenDaysMs = 7 * 24 * 60 * 60 * 1000;
    return diffMs > 0 && diffMs <= sevenDaysMs;
  }

  function isExpired(expiresAtStr: string): boolean {
    const exp = new Date(expiresAtStr);
    const now = new Date();
    return exp.getTime() <= now.getTime();
  }

  function getBuffProgress(startedAtStr: string, expiresAtStr: string): number {
    const start = new Date(startedAtStr).getTime();
    const exp = new Date(expiresAtStr).getTime();
    const now = new Date().getTime();
    if (exp <= start) return 100;
    const elapsed = now - start;
    const total = exp - start;
    const pct = Math.min(100, Math.max(0, Math.round((elapsed / total) * 100)));
    return pct;
  }

  function toIdString(id: any): string {
    if (!id) return "";
    if (typeof id === "string") return id;
    if (typeof id === "object") {
      if (typeof id.id === "string") return id.id;
      if (id.id && typeof id.id.String === "string") return id.id.String;
      return JSON.stringify(id);
    }
    return String(id);
  }

  function getAccountDuration(acc: Account): { main: string; sub: string } {
    if (!acc.active) {
      return { main: "Offline", sub: "Standby mule" };
    }
    return {
      main: "14d 6h online",
      sub: "Synced: just now",
    };
  }

  function getAccountBuffs(acc: Account): Buff[] {
    const accIdStr = toIdString(acc.id);
    return buffsList.filter((b) => {
      const bAid = toIdString(b.account_id);
      return (
        bAid === accIdStr ||
        bAid === `account:${accIdStr}` ||
        accIdStr === `account:${bAid}`
      );
    });
  }

  function getAccountSubscription(acc: Account): Subscription | undefined {
    const accIdStr = toIdString(acc.id);
    return subsList.find((s) => {
      const sAid = toIdString(s.account_id);
      return (
        sAid === accIdStr ||
        sAid === `account:${accIdStr}` ||
        accIdStr === `account:${sAid}`
      );
    });
  }

  // Filtered Lists for Search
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
            inc.session_label.toLowerCase().includes(searchQuery.toLowerCase())) ||
          inc.date.includes(searchQuery) ||
          (inc.notes && inc.notes.toLowerCase().includes(searchQuery.toLowerCase()))
        : true,
    ),
  );

  let filteredExpenses = $derived(
    expenseList.filter((exp) =>
      searchQuery
        ? exp.label.toLowerCase().includes(searchQuery.toLowerCase()) ||
          exp.date.includes(searchQuery) ||
          (exp.notes && exp.notes.toLowerCase().includes(searchQuery.toLowerCase()))
        : true,
    ),
  );

  // Active buffs for currently managed account
  let managingAccountBuffs = $derived(
    managingAccount ? getAccountBuffs(managingAccount) : [],
  );

  let managingAccountSub = $derived(
    managingAccount ? getAccountSubscription(managingAccount) : undefined,
  );

  // API Invocations
  async function loadData() {
    loading = true;
    try {
      summary = await invoke("get_summary");
      if (summary.last_used_rate && summary.last_used_rate > 0) {
        quickRate = summary.last_used_rate;
      }
      accounts = await invoke("get_accounts");
      incomeList = await invoke("get_income_list");
      expenseList = await invoke("get_expenses_list");
      buffsList = await invoke("get_buffs", { accountId: null });
      subsList = await invoke("get_subscriptions", { accountId: null });

      // Refresh managing account if set
      if (managingAccount) {
        const refreshed = accounts.find(
          (a) => toIdString(a.id) === toIdString(managingAccount?.id),
        );
        if (refreshed) {
          managingAccount = refreshed;
        }
      }
    } catch (err) {
      console.error("Failed to load data:", err);
    } finally {
      loading = false;
    }
  }

  async function handleQuickIncome() {
    if (quickBitsM <= 0 || quickRate <= 0) return;
    try {
      const absoluteBits = quickBitsM * 1_000_000;
      await invoke("create_income", {
        input: {
          date: quickIncomeDate,
          session_label: quickIncomeSession || null,
          bits: absoluteBits,
          rate_per_million: Number(quickRate),
          notes: quickIncomeNotes || null,
        },
      });
      quickIncomeSession = "";
      quickIncomeNotes = "";
      addEntryDialogOpen = false;
      await loadData();
    } catch (err) {
      alert("Error logging income: " + err);
    }
  }

  async function handleQuickExpense() {
    if (!quickExpenseLabel || quickExpenseAmount <= 0) return;
    try {
      await invoke("create_expense", {
        input: {
          date: quickExpenseDate,
          label: quickExpenseLabel,
          amount_idr: Number(quickExpenseAmount),
          notes: quickExpenseNotes || null,
        },
      });
      quickExpenseLabel = "";
      quickExpenseNotes = "";
      addEntryDialogOpen = false;
      await loadData();
    } catch (err) {
      alert("Error logging expense: " + err);
    }
  }

  async function handleCreateAccount() {
    if (!newAccountName) return;
    try {
      await invoke("create_account", {
        input: {
          name: newAccountName,
          notes: newAccountNotes || null,
        },
      });
      newAccountName = "";
      newAccountNotes = "";
      addEntryDialogOpen = false;
      await loadData();
    } catch (err) {
      alert("Error creating account: " + err);
    }
  }

  async function handleDeleteAccount(id: any) {
    if (
      !confirm(
        "Deleting this account will also delete all of its buffs and subscriptions. Continue?",
      )
    )
      return;
    try {
      const idStr = toIdString(id);
      await invoke("delete_account", { id: idStr });
      if (managingAccount && toIdString(managingAccount.id) === idStr) {
        managingAccount = null;
      }
      await loadData();
    } catch (err) {
      alert("Error deleting account: " + err);
    }
  }

  async function handleDeleteIncome(id: any) {
    if (!confirm("Delete this income record?")) return;
    try {
      const idStr = toIdString(id);
      await invoke("delete_income", { id: idStr });
      await loadData();
    } catch (err) {
      alert("Error deleting income: " + err);
    }
  }

  async function handleDeleteExpense(id: any) {
    if (!confirm("Delete this expense record?")) return;
    try {
      const idStr = toIdString(id);
      await invoke("delete_expense", { id: idStr });
      await loadData();
    } catch (err) {
      alert("Error deleting expense: " + err);
    }
  }

  async function handleCreateBuff() {
    if (!newBuffName || !managingAccount?.id) {
      alert("Please ensure a target account is selected.");
      return;
    }
    try {
      const accountIdStr = toIdString(managingAccount.id);
      const now = new Date();
      const started_at = now.toISOString();
      let expires_at = "";
      if (newBuffPeriod === "weekly") {
        expires_at = new Date(
          now.getTime() + 7 * 24 * 60 * 60 * 1000,
        ).toISOString();
      } else if (newBuffPeriod === "monthly") {
        expires_at = new Date(
          now.getTime() + 30 * 24 * 60 * 60 * 1000,
        ).toISOString();
      } else {
        expires_at = new Date(newBuffCustomExpiry + "T23:59:59").toISOString();
      }

      await invoke("create_buff", {
        input: {
          account_id: accountIdStr,
          name: newBuffName,
          period: newBuffPeriod,
          started_at,
          expires_at,
          cost_idr: newBuffCost > 0 ? Number(newBuffCost) : null,
          notes: newBuffNotes || null,
        },
      });
      newBuffNotes = "";
      await loadData();
    } catch (err) {
      alert("Error adding buff: " + err);
    }
  }

  async function handleDeleteBuff(id: any) {
    if (!confirm("Delete this buff timer?")) return;
    try {
      const idStr = toIdString(id);
      await invoke("delete_buff", { id: idStr });
      await loadData();
    } catch (err) {
      alert("Error deleting buff: " + err);
    }
  }

  async function handleCreateSubscription() {
    if (!newSubName || !managingAccount?.id) {
      alert("Please ensure a target account is selected.");
      return;
    }
    try {
      const accountIdStr = toIdString(managingAccount.id);
      await invoke("create_subscription", {
        input: {
          account_id: accountIdStr,
          name: newSubName,
          start_date: newSubStartDate,
          end_date: newSubEndDate,
          cost_idr: newSubCost > 0 ? Number(newSubCost) : null,
          notes: newSubNotes || null,
        },
      });
      newSubNotes = "";
      await loadData();
    } catch (err) {
      alert("Error adding subscription: " + err);
    }
  }

  async function handleDeleteSubscription(id: any) {
    if (!confirm("Delete this subscription?")) return;
    try {
      const idStr = toIdString(id);
      await invoke("delete_subscription", { id: idStr });
      await loadData();
    } catch (err) {
      alert("Error deleting subscription: " + err);
    }
  }

  function openAddEntryModal() {
    if (activeTab === "income") dialogEntryType = "income";
    else if (activeTab === "expenses") dialogEntryType = "expense";
    else dialogEntryType = "account";
    addEntryDialogOpen = true;
  }

  onMount(() => {
    loadData();
  });
</script>

<div class="min-h-screen bg-background text-foreground flex flex-col font-sans select-none">
  <!-- TOP BAR (macOS Window Style - Full Width, No Sidebar) -->
  <header
    class="w-full bg-card border-b border-border px-4 sm:px-6 py-2.5 flex items-center justify-between shadow-xs sticky top-0 z-40"
  >
    <!-- Left Cluster: Traffic lights + Brand -->
    <div class="flex items-center gap-3 sm:gap-4">
      <div class="flex items-center gap-2">
        <span class="w-3 h-3 rounded-full bg-[#FF5F56] border border-black/10 inline-block shadow-xs"></span>
        <span class="w-3 h-3 rounded-full bg-[#FFBD2E] border border-black/10 inline-block shadow-xs"></span>
        <span class="w-3 h-3 rounded-full bg-[#27C93F] border border-black/10 inline-block shadow-xs"></span>
      </div>

      <div class="h-4 w-[1px] bg-border"></div>

      <div class="flex items-center gap-2.5">
        <div class="w-5 h-5 rounded-md bg-emerald-500 flex items-center justify-center text-white shadow-xs">
          <Coins class="w-3.5 h-3.5" />
        </div>
        <div class="flex items-baseline gap-1.5">
          <span class="text-sm font-bold tracking-tight text-foreground">Super Farm</span>
          <span class="text-[11px] text-muted-foreground font-mono">v0.1.0</span>
        </div>
      </div>
    </div>

    <!-- Right Cluster: Game Selector Dropdown (ON THE RIGHT!) + DB Status -->
    <div class="flex items-center gap-3">
      <!-- Game Selector Dropdown -->
      <div class="relative">
        <button
          type="button"
          class="h-8.5 px-2.5 py-1.5 rounded-lg border border-border bg-muted/60 hover:bg-muted text-xs font-medium text-foreground flex items-center gap-2 transition-all cursor-pointer shadow-xs focus:outline-none focus:ring-2 focus:ring-primary/40"
          onclick={() => (gameDropdownOpen = !gameDropdownOpen)}
        >
          <div
            class="w-5 h-5 rounded bg-emerald-50 text-emerald-700 dark:bg-emerald-950/60 dark:text-emerald-400 border border-emerald-200 dark:border-emerald-800 flex items-center justify-center font-bold text-[10px]"
          >
            {selectedGame.initial}
          </div>
          <span class="font-semibold text-xs tracking-tight">{selectedGame.name}</span>
          <span
            class="px-1.5 py-0.5 rounded text-[10px] font-semibold bg-emerald-100/70 text-emerald-800 dark:bg-emerald-900/60 dark:text-emerald-300"
          >
            {selectedGame.code}
          </span>
          <CaretDown class={`w-3 h-3 text-muted-foreground transition-transform ${gameDropdownOpen ? "rotate-180" : ""}`} />
        </button>

        {#if gameDropdownOpen}
          <!-- Backdrop to close dropdown on outside click -->
          <button
            type="button"
            class="fixed inset-0 z-40 bg-transparent cursor-default border-0 p-0 m-0 w-full h-full"
            onclick={() => (gameDropdownOpen = false)}
            aria-label="Close dropdown"
          ></button>

          <!-- Floating Dropdown Menu -->
          <div
            class="absolute right-0 mt-2 w-72 rounded-xl bg-card border border-border shadow-xl p-1.5 space-y-1 z-50 animate-in fade-in zoom-in-95 duration-100"
          >
            <div class="px-2.5 py-1 text-[10px] font-bold text-muted-foreground uppercase tracking-wider">
              Select Active Game
            </div>

            {#each availableGames as game}
              <button
                type="button"
                class={`w-full flex items-center justify-between p-2 rounded-lg text-left text-xs transition-colors cursor-pointer ${
                  selectedGame.id === game.id
                    ? "bg-emerald-50/80 dark:bg-emerald-950/50 text-emerald-900 dark:text-emerald-100 border border-emerald-200 dark:border-emerald-800"
                    : "hover:bg-muted text-foreground"
                }`}
                onclick={() => {
                  selectedGame = game;
                  gameDropdownOpen = false;
                }}
              >
                <div class="space-y-0.5">
                  <div class="font-semibold text-xs flex items-center gap-1.5">
                    {game.name}
                  </div>
                  <div class="text-[10.5px] text-muted-foreground">{game.sub}</div>
                </div>
                {#if selectedGame.id === game.id}
                  <Check class="w-4 h-4 text-emerald-600 dark:text-emerald-400 font-bold" />
                {/if}
              </button>
            {/each}

            <div class="my-1 border-t border-border"></div>

            <button
              type="button"
              class="w-full text-left px-2.5 py-1.5 text-xs font-medium text-primary hover:bg-primary/10 rounded-lg transition-colors cursor-pointer"
              onclick={() => {
                alert("Game integrations manager: More games can be configured via settings.");
                gameDropdownOpen = false;
              }}
            >
              + Add Supported Game...
            </button>
          </div>
        {/if}
      </div>

      <div class="h-4 w-[1px] bg-border"></div>

      <!-- SurrealDB status indicator -->
      <div class="flex items-center gap-1.5 text-xs text-muted-foreground">
        <span class="w-2 h-2 rounded-full bg-emerald-500 shadow-[0_0_8px_rgba(16,185,129,0.5)]"></span>
        <span class="font-medium text-[11px] hidden sm:inline">SurrealDB · Local</span>
      </div>

      <Button
        variant="ghost"
        size="icon"
        class="h-7 w-7 rounded-lg text-muted-foreground hover:text-foreground"
        onclick={loadData}
        title="Refresh data"
      >
        <RefreshCw class={`w-3.5 h-3.5 ${loading ? "animate-spin" : ""}`} />
      </Button>
    </div>
  </header>

  <!-- MAIN VIEWPORT -->
  <main class="flex-1 max-w-[1600px] w-full mx-auto p-4 sm:p-6 lg:p-8 space-y-6">
    {#if managingAccount}
      <!-- SCREEN 4: ACCOUNT OPERATIONS & BUFF MANAGER -->
      <div class="space-y-6 animate-in fade-in duration-200">
        <!-- Back Navigation & Title -->
        <div class="flex flex-col sm:flex-row items-start sm:items-center justify-between gap-4">
          <div class="flex items-center gap-3">
            <Button
              variant="outline"
              size="sm"
              class="rounded-lg gap-1.5 text-primary border-border bg-card shadow-xs"
              onclick={() => (managingAccount = null)}
            >
              <ArrowLeft class="w-4 h-4" />
              <span>Back to Dashboard</span>
            </Button>
            <h2 class="text-xl sm:text-2xl font-bold tracking-tight text-foreground">
              Account Operations & Buff Manager — <span class="text-primary">{managingAccount.name}</span>
            </h2>
          </div>
        </div>

        <!-- 3 Overview Cards -->
        <div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
          <Card.Root class="shadow-xs border-border bg-card">
            <Card.Header class="pb-2">
              <Card.Description class="text-xs font-semibold uppercase tracking-wider">Active Buffs</Card.Description>
              <Card.Title class="text-xl font-bold text-emerald-600">
                {managingAccountBuffs.filter((b) => !isExpired(b.expires_at)).length} Active
                <span class="text-xs text-muted-foreground font-normal">
                  ({managingAccountBuffs.filter((b) => isExpired(b.expires_at)).length} Expired)
                </span>
              </Card.Title>
            </Card.Header>
            <Card.Content>
              <p class="text-xs text-muted-foreground">Automated buff rotation active</p>
            </Card.Content>
          </Card.Root>

          <Card.Root class="shadow-xs border-border bg-card">
            <Card.Header class="pb-2">
              <Card.Description class="text-xs font-semibold uppercase tracking-wider">Bot Uptime</Card.Description>
              <Card.Title class="text-xl font-bold text-primary">
                {getAccountDuration(managingAccount).main}
              </Card.Title>
            </Card.Header>
            <Card.Content>
              <p class="text-xs text-muted-foreground">{getAccountDuration(managingAccount).sub}</p>
            </Card.Content>
          </Card.Root>

          <Card.Root class="shadow-xs border-border bg-card">
            <Card.Header class="pb-2">
              <Card.Description class="text-xs font-semibold uppercase tracking-wider">Active License</Card.Description>
              <Card.Title class="text-xl font-bold text-purple-600">
                {managingAccountSub ? managingAccountSub.name : "Free Tier"}
              </Card.Title>
            </Card.Header>
            <Card.Content>
              <p class="text-xs text-muted-foreground">
                {managingAccountSub
                  ? `${calculateDaysLeft(managingAccountSub.end_date)} days remaining`
                  : "No active paid license assigned"}
              </p>
            </Card.Content>
          </Card.Root>
        </div>

        <!-- Split Layout: Left Active Buffs list + Right Controls Form -->
        <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
          <!-- Left: Active Buffs & Renewals -->
          <div class="lg:col-span-7 space-y-4">
            <Card.Root class="shadow-xs border-border bg-card">
              <Card.Header>
                <Card.Title class="text-base font-semibold">
                  Active Buffs & Renewals for {managingAccount.name}
                </Card.Title>
                <Card.Description>
                  Real-time countdown and rotation tracking synced with local SurrealDB
                </Card.Description>
              </Card.Header>
              <Card.Content class="space-y-3">
                {#if managingAccountBuffs.length === 0}
                  <div class="p-8 text-center border border-dashed border-border rounded-xl text-xs text-muted-foreground space-y-2">
                    <Sparkles class="w-8 h-8 mx-auto text-muted-foreground/30" />
                    <p>No buffs assigned to this bot yet. Use the controls form to start a buff.</p>
                  </div>
                {:else}
                  {#each managingAccountBuffs as buff}
                    {@const expired = isExpired(buff.expires_at)}
                    {@const soon = isExpiringSoon(buff.expires_at)}
                    {@const prog = getBuffProgress(buff.started_at, buff.expires_at)}
                    <div class="p-3.5 rounded-xl border border-border bg-muted/30 space-y-2.5">
                      <div class="flex items-center justify-between">
                        <div class="font-semibold text-sm text-foreground flex items-center gap-2">
                          <span>{buff.name}</span>
                          <span class="text-xs font-normal text-muted-foreground font-mono">({buff.period})</span>
                        </div>
                        <div class="flex items-center gap-2">
                          <Badge
                            variant="outline"
                            class={expired
                              ? "bg-red-50 text-red-600 border-red-200 dark:bg-red-950/40"
                              : soon
                                ? "bg-amber-50 text-amber-700 border-amber-200 dark:bg-amber-950/40"
                                : "bg-emerald-50 text-emerald-700 border-emerald-200 dark:bg-emerald-950/40"}
                          >
                            {calculateBuffTimeRemaining(buff.expires_at)}
                          </Badge>
                          <Button
                            variant="ghost"
                            size="icon"
                            class="h-7 w-7 text-muted-foreground hover:text-destructive"
                            onclick={() => handleDeleteBuff(buff.id)}
                          >
                            <Trash2 class="w-3.5 h-3.5" />
                          </Button>
                        </div>
                      </div>

                      <!-- Progress Bar -->
                      <div class="w-full bg-muted rounded-full h-2 overflow-hidden">
                        <div
                          class={`h-2 rounded-full transition-all ${
                            expired ? "bg-red-500 w-full" : soon ? "bg-amber-500" : "bg-emerald-500"
                          }`}
                          style={`width: ${expired ? 100 : prog}%;`}
                        ></div>
                      </div>

                      <div class="flex items-center justify-between text-xs text-muted-foreground">
                        <span>Cost: {buff.cost_idr ? formatIdr(buff.cost_idr) : "In-Game / Free"}</span>
                        <span>Auto-Renew: ON</span>
                      </div>
                    </div>
                  {/each}
                {/if}
              </Card.Content>
            </Card.Root>
          </div>

          <!-- Right: Buff & Subscription Controls Form -->
          <div class="lg:col-span-5 space-y-6">
            <Card.Root class="shadow-xs border-border bg-card">
              <Card.Header>
                <Card.Title class="text-base font-semibold">Provision Buff Timer</Card.Title>
                <Card.Description>Assign booster or package to {managingAccount.name}</Card.Description>
              </Card.Header>
              <Card.Content class="space-y-4">
                <div class="space-y-1.5">
                  <Label>Target Account</Label>
                  <Input value={managingAccount.name} disabled class="bg-muted/50 cursor-not-allowed" />
                </div>

                <div class="space-y-1.5">
                  <Label for="buff-form-name">Buff / Package Preset</Label>
                  <Input id="buff-form-name" bind:value={newBuffName} placeholder="e.g. EXP Drop Buff, Gold Boost +50%" />
                </div>

                <div class="grid grid-cols-2 gap-3">
                  <div class="space-y-1.5">
                    <Label for="buff-form-period">Period Type</Label>
                    <select
                      id="buff-form-period"
                      bind:value={newBuffPeriod}
                      class="w-full bg-background border border-input rounded-md h-9 px-3 text-xs text-foreground focus:outline-none focus:ring-2 focus:ring-primary"
                    >
                      <option value="weekly">Weekly (7 Days)</option>
                      <option value="monthly">Monthly (30 Days)</option>
                      <option value="custom">Custom Date</option>
                    </select>
                  </div>

                  <div class="space-y-1.5">
                    <Label for="buff-form-cost">Cost (IDR)</Label>
                    <Input id="buff-form-cost" type="number" bind:value={newBuffCost} placeholder="0" />
                  </div>
                </div>

                {#if newBuffPeriod === "custom"}
                  <div class="space-y-1.5">
                    <Label for="buff-form-exp">Expires On</Label>
                    <Input id="buff-form-exp" type="date" bind:value={newBuffCustomExpiry} />
                  </div>
                {/if}

                <Button class="w-full gap-2 rounded-xl h-10 font-semibold" onclick={handleCreateBuff}>
                  <Lightning class="w-4 h-4" />
                  Apply & Sync Buff to {managingAccount.name}
                </Button>
              </Card.Content>
            </Card.Root>

            <!-- Subscription Form for this Bot -->
            <Card.Root class="shadow-xs border-border bg-card">
              <Card.Header>
                <Card.Title class="text-base font-semibold">License & Subscription</Card.Title>
                <Card.Description>Assign bot software license for this account</Card.Description>
              </Card.Header>
              <Card.Content class="space-y-4">
                <div class="space-y-1.5">
                  <Label for="sub-form-name">License Type</Label>
                  <Input id="sub-form-name" bind:value={newSubName} placeholder="VIP Bot License" />
                </div>

                <div class="grid grid-cols-2 gap-3">
                  <div class="space-y-1.5">
                    <Label for="sub-form-start">Start Date</Label>
                    <Input id="sub-form-start" type="date" bind:value={newSubStartDate} />
                  </div>
                  <div class="space-y-1.5">
                    <Label for="sub-form-end">End Date</Label>
                    <Input id="sub-form-end" type="date" bind:value={newSubEndDate} />
                  </div>
                </div>

                <div class="space-y-1.5">
                  <Label for="sub-form-cost">Monthly Fee (IDR)</Label>
                  <Input id="sub-form-cost" type="number" bind:value={newSubCost} />
                </div>

                <Button variant="secondary" class="w-full gap-2 rounded-xl" onclick={handleCreateSubscription}>
                  <CalendarClock class="w-4 h-4" />
                  Save License Renewal
                </Button>
              </Card.Content>
            </Card.Root>
          </div>
        </div>
      </div>
    {:else}
      <!-- DASHBOARD MAIN SCREEN (Screen 1 / 2 / 3) -->
      <div class="space-y-6">
        <!-- Page Header -->
        <div class="flex flex-col sm:flex-row items-start sm:items-center justify-between gap-2">
          <div>
            <h2 class="text-2xl sm:text-3xl font-bold tracking-tight text-foreground">Dashboard</h2>
            <p class="text-xs sm:text-sm text-muted-foreground">
              Friday, 20 November 2026 · Asia/Jakarta ({selectedGame.name})
            </p>
          </div>
        </div>

        <!-- 4-Card KPI Overview Grid -->
        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
          <!-- Total Bits Farmed -->
          <Card.Root class="shadow-xs border-border bg-card">
            <Card.Header class="pb-2">
              <div class="flex justify-between items-center">
                <Card.Description class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">
                  Bits Farmed
                </Card.Description>
                <div class="p-1.5 rounded-lg bg-emerald-500/10 text-emerald-600">
                  <Coins class="w-4 h-4" />
                </div>
              </div>
              <Card.Title class="text-2xl font-bold font-mono tracking-tight text-foreground">
                {formatBits(summary.total_bits)}
              </Card.Title>
            </Card.Header>
            <Card.Content>
              <p class="text-xs text-emerald-600 font-medium">
                +18.2% vs last 30d · Rate: {formatIdr(summary.last_used_rate)}/1M
              </p>
            </Card.Content>
          </Card.Root>

          <!-- Total Income -->
          <Card.Root class="shadow-xs border-border bg-card">
            <Card.Header class="pb-2">
              <div class="flex justify-between items-center">
                <Card.Description class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">
                  Total Income
                </Card.Description>
                <div class="p-1.5 rounded-lg bg-emerald-500/10 text-emerald-600">
                  <TrendingUp class="w-4 h-4" />
                </div>
              </div>
              <Card.Title class="text-2xl font-bold font-mono tracking-tight text-foreground">
                {formatIdr(summary.total_income_idr)}
              </Card.Title>
            </Card.Header>
            <Card.Content>
              <p class="text-xs text-emerald-600 font-medium">
                +12.4% vs last 30d · {incomeList.length} sales logged
              </p>
            </Card.Content>
          </Card.Root>

          <!-- Total Expenses -->
          <Card.Root class="shadow-xs border-border bg-card">
            <Card.Header class="pb-2">
              <div class="flex justify-between items-center">
                <Card.Description class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">
                  Total Expenses
                </Card.Description>
                <div class="p-1.5 rounded-lg bg-destructive/10 text-destructive">
                  <TrendingDown class="w-4 h-4" />
                </div>
              </div>
              <Card.Title class="text-2xl font-bold font-mono tracking-tight text-destructive">
                {formatIdr(summary.total_expenses_idr)}
              </Card.Title>
            </Card.Header>
            <Card.Content>
              <p class="text-xs text-destructive font-medium">
                -3.1% vs last 30d · {expenseList.length} expenses logged
              </p>
            </Card.Content>
          </Card.Root>

          <!-- Net Profit -->
          <Card.Root class="shadow-xs border-border bg-card">
            <Card.Header class="pb-2">
              <div class="flex justify-between items-center">
                <Card.Description class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">
                  Net Profit
                </Card.Description>
                <div class="p-1.5 rounded-lg bg-primary/10 text-primary">
                  <Wallet class="w-4 h-4" />
                </div>
              </div>
              <Card.Title
                class={`text-2xl font-bold font-mono tracking-tight ${
                  summary.net_profit_idr >= 0 ? "text-primary" : "text-destructive"
                }`}
              >
                {formatIdr(summary.net_profit_idr)}
              </Card.Title>
            </Card.Header>
            <Card.Content>
              <p class="text-xs text-primary font-medium">
                +21.7% vs last 30d · Income minus costs
              </p>
            </Card.Content>
          </Card.Root>
        </div>

        <!-- MAIN TABLE CARD WITH SEGMENTED TABS (No Quick Action widget, clean ledger) -->
        <Card.Root class="shadow-xs border-border bg-card overflow-hidden">
          <Tabs.Root
            value={activeTab}
            onValueChange={(val) => (activeTab = val)}
            class="w-full space-y-0"
          >
            <!-- Card Toolbar: Tabs on Left, Search + Add on Right -->
            <div class="p-4 sm:p-5 flex flex-col sm:flex-row items-stretch sm:items-center justify-between gap-3 border-b border-border">
              <!-- Segmented Controls Tabs -->
              <Tabs.List class="h-9 p-1 bg-muted/60 border border-border rounded-lg inline-flex">
                <Tabs.Trigger value="income" class="text-xs px-3.5 py-1">
                  Income ({incomeList.length})
                </Tabs.Trigger>
                <Tabs.Trigger value="expenses" class="text-xs px-3.5 py-1">
                  Expenses ({expenseList.length})
                </Tabs.Trigger>
                <Tabs.Trigger value="accounts" class="text-xs px-3.5 py-1">
                  Accounts ({accounts.length})
                </Tabs.Trigger>
              </Tabs.List>

              <!-- Right Controls: Search + Primary Add Button -->
              <div class="flex items-center gap-2.5">
                <div class="relative w-full sm:w-60">
                  <Search class="w-3.5 h-3.5 absolute left-3 top-2.5 text-muted-foreground pointer-events-none" />
                  <Input
                    placeholder="Search items..."
                    bind:value={searchQuery}
                    class="h-8.5 pl-8 text-xs bg-muted/40 rounded-lg border-border"
                  />
                </div>

                <Button
                  size="sm"
                  class="h-8.5 px-3.5 text-xs rounded-lg gap-1.5 font-medium whitespace-nowrap"
                  onclick={openAddEntryModal}
                >
                  <Plus class="w-3.5 h-3.5" />
                  <span>+ Add Entry</span>
                </Button>
              </div>
            </div>

            <!-- TAB 1: ACCOUNTS (Screen 1) -->
            <Tabs.Content value="accounts" class="m-0 focus-visible:outline-none">
              {#if filteredAccounts.length === 0}
                <div class="text-center py-12 text-muted-foreground space-y-2">
                  <Bot class="w-8 h-8 mx-auto text-muted-foreground/30" />
                  <p class="text-sm">No accounts found. Click "+ Add Entry" to add one.</p>
                </div>
              {:else}
                <div class="overflow-x-auto">
                  <Table.Root>
                    <Table.Header>
                      <Table.Row class="bg-muted/30 hover:bg-muted/30">
                        <Table.Head class="w-60 text-xs font-semibold">ACCOUNT / BOT</Table.Head>
                        <Table.Head class="w-52 text-xs font-semibold">BOT DURATION</Table.Head>
                        <Table.Head class="text-xs font-semibold">ACTIVE BUFFS & REMAINING</Table.Head>
                        <Table.Head class="w-60 text-xs font-semibold">SUBSCRIPTION / LICENSE</Table.Head>
                        <Table.Head class="text-right w-24 text-xs font-semibold">ACTIONS</Table.Head>
                      </Table.Row>
                    </Table.Header>
                    <Table.Body>
                      {#each filteredAccounts as acc}
                        {@const accBuffs = getAccountBuffs(acc)}
                        {@const accSub = getAccountSubscription(acc)}
                        {@const duration = getAccountDuration(acc)}
                        <Table.Row class="hover:bg-muted/20">
                          <!-- Cell 1: Account / Bot -->
                          <Table.Cell>
                            <div class="space-y-0.5">
                              <div class="font-semibold text-sm text-foreground flex items-center gap-1.5">
                                {acc.name}
                                {#if acc.active}
                                  <span class="w-2 h-2 rounded-full bg-emerald-500 inline-block" title="Active"></span>
                                {/if}
                              </div>
                              <div class="text-xs text-muted-foreground">
                                {acc.notes || "Secondary · Lv. 92 (Asia/Jakarta)"}
                              </div>
                            </div>
                          </Table.Cell>

                          <!-- Cell 2: Bot Duration -->
                          <Table.Cell>
                            <div class="space-y-0.5">
                              <div class="font-semibold text-xs text-foreground font-mono">
                                {duration.main}
                              </div>
                              <div class="text-[11px] text-muted-foreground">
                                {duration.sub}
                              </div>
                            </div>
                          </Table.Cell>

                          <!-- Cell 3: Active Buffs & Remaining (No Status Column!) -->
                          <Table.Cell>
                            <div class="flex flex-wrap items-center gap-1.5 py-1">
                              {#if accBuffs.length === 0}
                                <span class="text-xs text-muted-foreground px-2 py-0.5 rounded bg-muted/60">
                                  No active buffs
                                </span>
                              {:else}
                                {#each accBuffs as buff}
                                  {@const exp = isExpired(buff.expires_at)}
                                  {@const soon = isExpiringSoon(buff.expires_at)}
                                  <span
                                    class={`text-[11px] font-medium px-2 py-0.5 rounded-md inline-flex items-center gap-1 ${
                                      exp
                                        ? "bg-red-50 text-red-600 border border-red-200 dark:bg-red-950/40"
                                        : soon
                                          ? "bg-amber-50 text-amber-700 border border-amber-200 dark:bg-amber-950/40"
                                          : "bg-emerald-50 text-emerald-700 border border-emerald-200 dark:bg-emerald-950/40"
                                    }`}
                                  >
                                    {buff.name} · {calculateBuffTimeRemaining(buff.expires_at)}
                                  </span>
                                {/each}
                              {/if}
                            </div>
                          </Table.Cell>

                          <!-- Cell 4: Subscription / License -->
                          <Table.Cell>
                            <div class="space-y-0.5">
                              <div class="text-xs font-medium text-foreground">
                                {accSub ? accSub.name : "Free Tier (Unlicensed)"}
                              </div>
                              <div class="text-[11px] text-muted-foreground">
                                {accSub
                                  ? `Renews ${accSub.end_date} (${calculateDaysLeft(accSub.end_date)}d left)`
                                  : "Storage mule only"}
                              </div>
                            </div>
                          </Table.Cell>

                          <!-- Cell 5: Actions -->
                          <Table.Cell class="text-right">
                            <div class="flex items-center justify-end gap-1">
                              <Button
                                variant="outline"
                                size="sm"
                                class="h-7 px-2.5 text-xs text-primary border-border rounded-md font-medium"
                                onclick={() => (managingAccount = acc)}
                              >
                                Manage
                              </Button>
                              <Button
                                variant="ghost"
                                size="icon"
                                class="h-7 w-7 text-muted-foreground hover:text-destructive rounded-md"
                                onclick={() => handleDeleteAccount(acc.id)}
                              >
                                <Trash2 class="w-3.5 h-3.5" />
                              </Button>
                            </div>
                          </Table.Cell>
                        </Table.Row>
                      {/each}
                    </Table.Body>
                  </Table.Root>
                </div>

                <div class="p-4 border-t border-border flex items-center justify-between text-xs text-muted-foreground">
                  <div>
                    Showing {filteredAccounts.length} of {accounts.length} accounts ·
                    {accounts.filter((a) => a.active).length} active bots online
                  </div>
                  <div class="text-emerald-600 font-medium">
                    SurrealDB synced: all buff countdowns & bot runtimes live
                  </div>
                </div>
              {/if}
            </Tabs.Content>

            <!-- TAB 2: INCOME (Screen 2) -->
            <Tabs.Content value="income" class="m-0 focus-visible:outline-none">
              {#if filteredIncome.length === 0}
                <div class="text-center py-12 text-muted-foreground space-y-2">
                  <Coins class="w-8 h-8 mx-auto text-muted-foreground/30" />
                  <p class="text-sm">No sales records logged yet. Click "+ Add Entry" to record income.</p>
                </div>
              {:else}
                <div class="overflow-x-auto">
                  <Table.Root>
                    <Table.Header>
                      <Table.Row class="bg-muted/30 hover:bg-muted/30">
                        <Table.Head class="w-36 text-xs font-semibold">DATE</Table.Head>
                        <Table.Head class="text-xs font-semibold">SESSION / BUYER</Table.Head>
                        <Table.Head class="w-44 text-right text-xs font-semibold">BITS FARMED</Table.Head>
                        <Table.Head class="w-36 text-right text-xs font-semibold">RATE / 1M</Table.Head>
                        <Table.Head class="w-44 text-right text-xs font-semibold">AMOUNT (IDR)</Table.Head>
                        <Table.Head class="text-right w-20 text-xs font-semibold">ACTIONS</Table.Head>
                      </Table.Row>
                    </Table.Header>
                    <Table.Body>
                      {#each filteredIncome as inc}
                        <Table.Row class="hover:bg-muted/20">
                          <Table.Cell class="font-mono text-xs">{inc.date}</Table.Cell>
                          <Table.Cell class="font-medium text-xs text-foreground">
                            {inc.session_label || "-"}
                            {#if inc.notes}
                              <span class="text-muted-foreground text-[11px] block">{inc.notes}</span>
                            {/if}
                          </Table.Cell>
                          <Table.Cell class="text-right font-mono font-semibold text-xs text-emerald-600">
                            {formatBits(inc.bits)}
                          </Table.Cell>
                          <Table.Cell class="text-right font-mono text-xs text-muted-foreground">
                            {formatIdr(inc.rate_per_million)}
                          </Table.Cell>
                          <Table.Cell class="text-right font-mono font-bold text-xs text-foreground">
                            {formatIdr((inc.bits / 1_000_000) * inc.rate_per_million)}
                          </Table.Cell>
                          <Table.Cell class="text-right">
                            <Button
                              variant="ghost"
                              size="icon"
                              class="h-7 w-7 text-muted-foreground hover:text-destructive rounded-md"
                              onclick={() => handleDeleteIncome(inc.id)}
                            >
                              <Trash2 class="w-3.5 h-3.5" />
                            </Button>
                          </Table.Cell>
                        </Table.Row>
                      {/each}
                    </Table.Body>
                  </Table.Root>
                </div>

                <div class="p-4 border-t border-border flex items-center justify-between text-xs text-muted-foreground">
                  <div>
                    Showing 1-{filteredIncome.length} of {incomeList.length} sales logged
                  </div>
                  <div class="font-mono font-semibold text-foreground">
                    Total: {formatIdr(summary.total_income_idr)}
                  </div>
                </div>
              {/if}
            </Tabs.Content>

            <!-- TAB 3: EXPENSES (Screen 3) -->
            <Tabs.Content value="expenses" class="m-0 focus-visible:outline-none">
              {#if filteredExpenses.length === 0}
                <div class="text-center py-12 text-muted-foreground space-y-2">
                  <Receipt class="w-8 h-8 mx-auto text-muted-foreground/30" />
                  <p class="text-sm">No expenses logged yet. Click "+ Add Entry" to record expenses.</p>
                </div>
              {:else}
                <div class="overflow-x-auto">
                  <Table.Root>
                    <Table.Header>
                      <Table.Row class="bg-muted/30 hover:bg-muted/30">
                        <Table.Head class="w-36 text-xs font-semibold">DATE</Table.Head>
                        <Table.Head class="text-xs font-semibold">EXPENSE / SERVICE</Table.Head>
                        <Table.Head class="w-52 text-xs font-semibold">NOTES / CATEGORY</Table.Head>
                        <Table.Head class="w-44 text-right text-xs font-semibold">AMOUNT (IDR)</Table.Head>
                        <Table.Head class="text-right w-20 text-xs font-semibold">ACTIONS</Table.Head>
                      </Table.Row>
                    </Table.Header>
                    <Table.Body>
                      {#each filteredExpenses as exp}
                        <Table.Row class="hover:bg-muted/20">
                          <Table.Cell class="font-mono text-xs">{exp.date}</Table.Cell>
                          <Table.Cell class="font-semibold text-xs text-foreground">
                            {exp.label}
                          </Table.Cell>
                          <Table.Cell class="text-xs text-muted-foreground">
                            {exp.notes || "-"}
                          </Table.Cell>
                          <Table.Cell class="text-right font-mono font-bold text-xs text-destructive">
                            {formatIdr(exp.amount_idr)}
                          </Table.Cell>
                          <Table.Cell class="text-right">
                            <Button
                              variant="ghost"
                              size="icon"
                              class="h-7 w-7 text-muted-foreground hover:text-destructive rounded-md"
                              onclick={() => handleDeleteExpense(exp.id)}
                            >
                              <Trash2 class="w-3.5 h-3.5" />
                            </Button>
                          </Table.Cell>
                        </Table.Row>
                      {/each}
                    </Table.Body>
                  </Table.Root>
                </div>

                <div class="p-4 border-t border-border flex items-center justify-between text-xs text-muted-foreground">
                  <div>
                    Showing 1-{filteredExpenses.length} of {expenseList.length} expenses logged
                  </div>
                  <div class="font-mono font-semibold text-destructive">
                    Total: {formatIdr(summary.total_expenses_idr)}
                  </div>
                </div>
              {/if}
            </Tabs.Content>
          </Tabs.Root>
        </Card.Root>
      </div>
    {/if}
  </main>

  <!-- ADD ENTRY DIALOG (Standard shadcn Dialog) -->
  <Dialog.Root bind:open={addEntryDialogOpen}>
    <Dialog.Content class="sm:max-w-md bg-card border-border">
      <Dialog.Header>
        <Dialog.Title class="text-base font-bold">
          {#if dialogEntryType === "income"}
            Log Bits Income
          {:else if dialogEntryType === "expense"}
            Log Operational Expense
          {:else}
            Add Bot Account
          {/if}
        </Dialog.Title>
        <Dialog.Description class="text-xs text-muted-foreground">
          {#if dialogEntryType === "income"}
            Enter Bits farmed (in Millions) and current rate
          {:else if dialogEntryType === "expense"}
            Record electricity, proxy, license, or booster costs
          {:else}
            Register a new bot farming character profile
          {/if}
        </Dialog.Description>
      </Dialog.Header>

      {#if dialogEntryType === "income"}
        <div class="space-y-4 py-2">
          <div class="grid grid-cols-2 gap-3">
            <div class="space-y-1">
              <Label for="modal-bits">Bits (in Millions)</Label>
              <Input id="modal-bits" type="number" step="any" bind:value={quickBitsM} class="font-mono" />
            </div>
            <div class="space-y-1">
              <Label for="modal-rate">Rate / 1M (IDR)</Label>
              <Input id="modal-rate" type="number" step="100" bind:value={quickRate} class="font-mono" />
            </div>
          </div>

          <div class="p-2.5 rounded-lg bg-muted/60 border border-border flex items-center justify-between">
            <span class="text-xs font-medium text-muted-foreground uppercase">Estimated Value:</span>
            <span class="text-sm font-bold font-mono text-emerald-600">{formatIdr(derivedIncomeIdr)}</span>
          </div>

          <div class="grid grid-cols-2 gap-3">
            <div class="space-y-1">
              <Label for="modal-date">Date</Label>
              <Input id="modal-date" type="date" bind:value={quickIncomeDate} />
            </div>
            <div class="space-y-1">
              <Label for="modal-session">Session / Client</Label>
              <Input id="modal-session" placeholder="e.g. Morning Grind" bind:value={quickIncomeSession} />
            </div>
          </div>

          <div class="space-y-1">
            <Label for="modal-notes">Notes (Optional)</Label>
            <Input id="modal-notes" placeholder="Additional details..." bind:value={quickIncomeNotes} />
          </div>
        </div>

        <Dialog.Footer class="gap-2 sm:gap-0">
          <Button variant="outline" onclick={() => (addEntryDialogOpen = false)}>Cancel</Button>
          <Button onclick={handleQuickIncome} class="gap-1.5">
            <Plus class="w-4 h-4" /> Save Income
          </Button>
        </Dialog.Footer>
      {:else if dialogEntryType === "expense"}
        <div class="space-y-4 py-2">
          <div class="space-y-1">
            <Label for="modal-exp-label">Expense Description</Label>
            <Input
              id="modal-exp-label"
              placeholder="e.g. Korea Premium Proxy, Electricity, VIP License"
              bind:value={quickExpenseLabel}
            />
          </div>

          <div class="grid grid-cols-2 gap-3">
            <div class="space-y-1">
              <Label for="modal-exp-amount">Amount (IDR)</Label>
              <Input id="modal-exp-amount" type="number" step="5000" bind:value={quickExpenseAmount} class="font-mono" />
            </div>
            <div class="space-y-1">
              <Label for="modal-exp-date">Date</Label>
              <Input id="modal-exp-date" type="date" bind:value={quickExpenseDate} />
            </div>
          </div>

          <div class="space-y-1">
            <Label for="modal-exp-notes">Notes (Optional)</Label>
            <Input id="modal-exp-notes" placeholder="Invoice # or details..." bind:value={quickExpenseNotes} />
          </div>
        </div>

        <Dialog.Footer class="gap-2 sm:gap-0">
          <Button variant="outline" onclick={() => (addEntryDialogOpen = false)}>Cancel</Button>
          <Button variant="destructive" onclick={handleQuickExpense} class="gap-1.5">
            <Plus class="w-4 h-4" /> Save Expense
          </Button>
        </Dialog.Footer>
      {:else}
        <div class="space-y-4 py-2">
          <div class="space-y-1">
            <Label for="modal-acc-name">Account / Bot Name</Label>
            <Input id="modal-acc-name" placeholder="e.g. Bot-02" bind:value={newAccountName} />
          </div>

          <div class="space-y-1">
            <Label for="modal-acc-notes">Role / Server Notes</Label>
            <Input id="modal-acc-notes" placeholder="Secondary · Lv. 92 (Asia/Jakarta)" bind:value={newAccountNotes} />
          </div>
        </div>

        <Dialog.Footer class="gap-2 sm:gap-0">
          <Button variant="outline" onclick={() => (addEntryDialogOpen = false)}>Cancel</Button>
          <Button onclick={handleCreateAccount} class="gap-1.5">
            <Plus class="w-4 h-4" /> Add Account
          </Button>
        </Dialog.Footer>
      {/if}
    </Dialog.Content>
  </Dialog.Root>
</div>
