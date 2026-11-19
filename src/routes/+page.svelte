<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";

  // shadcn-svelte UI components
  import * as Card from "$lib/components/ui/card";
  import * as Tabs from "$lib/components/ui/tabs";
  import * as Table from "$lib/components/ui/table";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Badge } from "$lib/components/ui/badge";

  // Lucide Icons
  import {
    Coins,
    TrendingUp,
    TrendingDown,
    Wallet,
    Bot,
    Sparkles,
    CalendarClock,
    RefreshCw,
    Plus,
    Trash2,
    Check,
    Layers,
    Receipt,
    ListPlus,
    Activity,
  } from "@lucide/svelte";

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
  let activeTab = $state("home");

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

  // Get Today's Date in Asia/Jakarta format YYYY-MM-DD
  function getTodayDateStr(): string {
    const now = new Date();
    const jakartaTime = new Date(
      now.getTime() + (7 * 60 + now.getTimezoneOffset()) * 60000,
    );
    return jakartaTime.toISOString().split("T")[0];
  }

  // Quick Income Form State
  let quickBitsM = $state<number>(50); // Entered in millions
  let quickRate = $state<number>(15000); // Rate per 1M
  let quickIncomeSession = $state<string>("");
  let quickIncomeDate = $state<string>(getTodayDateStr());
  let quickIncomeNotes = $state<string>("");

  // Derived Preview for Quick Income
  let derivedIncomeIdr = $derived(quickBitsM * quickRate);

  // Quick Expense Form State
  let quickExpenseLabel = $state<string>("");
  let quickExpenseAmount = $state<number>(100000);
  let quickExpenseDate = $state<string>(getTodayDateStr());
  let quickExpenseNotes = $state<string>("");

  // Add Account Form State
  let newAccountName = $state<string>("");
  let newAccountNotes = $state<string>("");

  // Add Buff Form State
  let newBuffName = $state<string>("EXP Drop Buff");
  let newBuffPeriod = $state<string>("weekly");
  let newBuffCustomExpiry = $state<string>(getTodayDateStr());
  let newBuffCost = $state<number>(0);
  let newBuffNotes = $state<string>("");

  // Add Subscription Form State
  let newSubName = $state<string>("VIP Bot License");
  let newSubStartDate = $state<string>(getTodayDateStr());
  let newSubEndDate = $state<string>(getTodayDateStr());
  let newSubCost = $state<number>(150000);
  let newSubNotes = $state<string>("");

  // Currency Formatter (IDR)
  function formatIdr(amount: number): string {
    return new Intl.NumberFormat("id-ID", {
      style: "currency",
      currency: "IDR",
      maximumFractionDigits: 0,
    }).format(amount);
  }

  function formatBits(bits: number): string {
    const inMillions = bits / 1_000_000;
    return `${inMillions.toLocaleString("id-ID", { maximumFractionDigits: 2 })} M`;
  }

  // Days left calculation
  function calculateDaysLeft(endDateStr: string): number {
    const end = new Date(endDateStr + "T23:59:59");
    const now = new Date();
    const diffTime = end.getTime() - now.getTime();
    return Math.ceil(diffTime / (1000 * 60 * 60 * 24));
  }

  // Buff expiry calculation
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
      await loadData();
    } catch (err) {
      alert("Error logging expense: " + err);
    }
  }

  async function handleSetActiveAccount(id: any) {
    try {
      const idStr =
        typeof id === "object" && id !== null ? JSON.stringify(id) : String(id);
      await invoke("set_active_account", { id: idStr });
      await loadData();
    } catch (err) {
      alert("Error changing active account: " + err);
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
      const idStr =
        typeof id === "object" && id !== null ? JSON.stringify(id) : String(id);
      await invoke("delete_account", { id: idStr });
      await loadData();
    } catch (err) {
      alert("Error deleting account: " + err);
    }
  }

  async function handleDeleteIncome(id: any) {
    if (!confirm("Delete this income record?")) return;
    try {
      const idStr =
        typeof id === "object" && id !== null ? JSON.stringify(id) : String(id);
      await invoke("delete_income", { id: idStr });
      await loadData();
    } catch (err) {
      alert("Error deleting income: " + err);
    }
  }

  async function handleDeleteExpense(id: any) {
    if (!confirm("Delete this expense record?")) return;
    try {
      const idStr =
        typeof id === "object" && id !== null ? JSON.stringify(id) : String(id);
      await invoke("delete_expense", { id: idStr });
      await loadData();
    } catch (err) {
      alert("Error deleting expense: " + err);
    }
  }

  async function handleCreateBuff() {
    if (!newBuffName || !summary.active_account?.id) {
      alert("Please ensure you have an active account selected.");
      return;
    }
    try {
      const accountIdStr =
        typeof summary.active_account.id === "object"
          ? JSON.stringify(summary.active_account.id)
          : String(summary.active_account.id);

      const now = new Date();
      const started_at = now.toISOString();
      let expires_at = '';
      if (newBuffPeriod === 'weekly') {
        expires_at = new Date(now.getTime() + 7 * 24 * 60 * 60 * 1000).toISOString();
      } else if (newBuffPeriod === 'monthly') {
        expires_at = new Date(now.getTime() + 30 * 24 * 60 * 60 * 1000).toISOString();
      } else {
        expires_at = new Date(newBuffCustomExpiry + 'T23:59:59').toISOString();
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
      const idStr =
        typeof id === "object" && id !== null ? JSON.stringify(id) : String(id);
      await invoke("delete_buff", { id: idStr });
      await loadData();
    } catch (err) {
      alert("Error deleting buff: " + err);
    }
  }

  async function handleCreateSubscription() {
    if (!newSubName || !summary.active_account?.id) {
      alert("Please ensure you have an active account selected.");
      return;
    }
    try {
      const accountIdStr =
        typeof summary.active_account.id === "object"
          ? JSON.stringify(summary.active_account.id)
          : String(summary.active_account.id);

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
      const idStr =
        typeof id === "object" && id !== null ? JSON.stringify(id) : String(id);
      await invoke("delete_subscription", { id: idStr });
      await loadData();
    } catch (err) {
      alert("Error deleting subscription: " + err);
    }
  }

  onMount(() => {
    loadData();
  });
</script>

<div class="w-full max-w-[1600px] mx-auto p-4 sm:p-6 lg:p-8 space-y-6">
  <!-- Top App Navigation / Header Bar -->
  <header
    class="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4 border-b border-border pb-5"
  >
    <div class="flex items-center gap-3">
      <div
        class="p-2.5 rounded-xl bg-primary/10 text-primary border border-primary/20 shadow-sm"
      >
        <Coins class="w-7 h-7" />
      </div>
      <div>
        <h1
          class="text-xl sm:text-2xl font-bold tracking-tight text-foreground flex items-center gap-2"
        >
          Digimon Bit Farm
          <Badge
            variant="outline"
            class="font-normal text-[11px] text-muted-foreground border-border"
            >SurrealDB</Badge
          >
        </h1>
        <p class="text-xs text-muted-foreground">
          Digimon Super Rumble Bit-Farming Ledger & Bot Operations
        </p>
      </div>
    </div>

    <!-- Active Profile & Quick Switcher -->
    <div
      class="flex flex-wrap items-center gap-3 w-full sm:w-auto justify-between sm:justify-end"
    >
      <div
        class="flex items-center gap-2.5 border border-border px-3.5 py-1.5 rounded-xl bg-card text-xs shadow-sm"
      >
        <Bot class="w-4 h-4 text-primary" />
        <span class="text-muted-foreground">Active Bot:</span>
        <span class="font-semibold text-foreground">
          {summary.active_account
            ? summary.active_account.name
            : "None selected"}
        </span>
      </div>

      <Button
        variant="outline"
        size="sm"
        onclick={loadData}
        title="Refresh data"
        class="rounded-xl"
      >
        <RefreshCw class={`w-4 h-4 ${loading ? "animate-spin" : ""}`} />
      </Button>
    </div>
  </header>

  <!-- 4-Card KPI Overview Grid -->
  <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
    <!-- Total Bits Farmed -->
    <Card.Root class="shadow-sm">
      <Card.Header class="pb-2">
        <div class="flex justify-between items-center">
          <Card.Description
            class="text-xs font-semibold uppercase tracking-wider"
            >Bits Farmed</Card.Description
          >
          <div class="p-1.5 rounded-lg bg-primary/10 text-primary">
            <Coins class="w-4 h-4" />
          </div>
        </div>
        <Card.Title class="text-2xl font-bold font-mono tracking-tight">
          {formatBits(summary.total_bits)}
        </Card.Title>
      </Card.Header>
      <Card.Content>
        <p class="text-xs text-muted-foreground">
          Rate: <span class="font-medium text-foreground"
            >{formatIdr(summary.last_used_rate)}</span
          > / 1M
        </p>
      </Card.Content>
    </Card.Root>

    <!-- Total Income -->
    <Card.Root class="shadow-sm">
      <Card.Header class="pb-2">
        <div class="flex justify-between items-center">
          <Card.Description
            class="text-xs font-semibold uppercase tracking-wider"
            >Total Income</Card.Description
          >
          <div class="p-1.5 rounded-lg bg-emerald-500/10 text-emerald-500">
            <TrendingUp class="w-4 h-4" />
          </div>
        </div>
        <Card.Title
          class="text-2xl font-bold font-mono tracking-tight text-foreground"
        >
          {formatIdr(summary.total_income_idr)}
        </Card.Title>
      </Card.Header>
      <Card.Content>
        <p class="text-xs text-muted-foreground">
          {incomeList.length} sales logged
        </p>
      </Card.Content>
    </Card.Root>

    <!-- Total Expenses -->
    <Card.Root class="shadow-sm">
      <Card.Header class="pb-2">
        <div class="flex justify-between items-center">
          <Card.Description
            class="text-xs font-semibold uppercase tracking-wider"
            >Total Expenses</Card.Description
          >
          <div class="p-1.5 rounded-lg bg-destructive/10 text-destructive">
            <TrendingDown class="w-4 h-4" />
          </div>
        </div>
        <Card.Title
          class="text-2xl font-bold font-mono tracking-tight text-destructive"
        >
          {formatIdr(summary.total_expenses_idr)}
        </Card.Title>
      </Card.Header>
      <Card.Content>
        <p class="text-xs text-muted-foreground">
          {expenseList.length} cash expenses
        </p>
      </Card.Content>
    </Card.Root>

    <!-- Net Profit -->
    <Card.Root class="shadow-sm">
      <Card.Header class="pb-2">
        <div class="flex justify-between items-center">
          <Card.Description
            class="text-xs font-semibold uppercase tracking-wider"
            >Net Profit</Card.Description
          >
          <div class="p-1.5 rounded-lg bg-primary/10 text-primary">
            <Wallet class="w-4 h-4" />
          </div>
        </div>
        <Card.Title
          class={`text-2xl font-bold font-mono tracking-tight ${summary.net_profit_idr >= 0 ? "text-primary" : "text-destructive"}`}
        >
          {formatIdr(summary.net_profit_idr)}
        </Card.Title>
      </Card.Header>
      <Card.Content>
        <p class="text-xs text-muted-foreground">
          Income minus all operational costs
        </p>
      </Card.Content>
    </Card.Root>
  </div>

  <!-- Navigation Tabs Container -->
  <Tabs.Root
    value={activeTab}
    onValueChange={(val) => (activeTab = val)}
    class="w-full space-y-6"
  >
    <Tabs.List
      class="flex flex-wrap w-full sm:w-auto h-auto p-1 gap-1 bg-muted/60 border border-border rounded-xl"
    >
      <Tabs.Trigger value="home" class="gap-1.5 px-4 py-2">
        <Activity class="w-4 h-4" /> Dashboard
      </Tabs.Trigger>
      <Tabs.Trigger value="income" class="gap-1.5 px-4 py-2">
        <Coins class="w-4 h-4" /> Income ({incomeList.length})
      </Tabs.Trigger>
      <Tabs.Trigger value="expenses" class="gap-1.5 px-4 py-2">
        <Receipt class="w-4 h-4" /> Expenses ({expenseList.length})
      </Tabs.Trigger>
      <Tabs.Trigger value="accounts" class="gap-1.5 px-4 py-2">
        <Bot class="w-4 h-4" /> Accounts ({accounts.length})
      </Tabs.Trigger>
      <Tabs.Trigger value="buffs_subs" class="gap-1.5 px-4 py-2">
        <Sparkles class="w-4 h-4" /> Buffs & Subs
      </Tabs.Trigger>
    </Tabs.List>

    <!-- TAB 1: HOME (Responsive 3-Column Grid) -->
    <Tabs.Content value="home" class="w-full mt-0">
      <div
        class="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-6 w-full items-start"
      >
        <!-- Column 1: Quick Income Entry -->
        <Card.Root class="shadow-sm">
          <Card.Header>
            <div class="flex items-center gap-2">
              <div class="p-1.5 rounded-lg bg-primary/10 text-primary">
                <Coins class="w-4 h-4" />
              </div>
              <Card.Title class="text-base font-semibold"
                >Quick Income Entry</Card.Title
              >
            </div>
            <Card.Description
              >Bits (in Millions) × Rate = Derived IDR</Card.Description
            >
          </Card.Header>
          <Card.Content class="space-y-4">
            <div class="space-y-1.5">
              <Label for="quick-bits">Bits (in Millions)</Label>
              <div class="relative">
                <Input
                  id="quick-bits"
                  type="number"
                  step="any"
                  bind:value={quickBitsM}
                  class="pr-16 font-mono text-base"
                />
                <span
                  class="absolute right-3 top-2.5 text-xs font-semibold text-muted-foreground pointer-events-none"
                >
                  M Bits
                </span>
              </div>
            </div>

            <div class="space-y-1.5">
              <Label for="quick-rate">Rate per 1M Bits (IDR)</Label>
              <Input
                id="quick-rate"
                type="number"
                step="100"
                bind:value={quickRate}
                class="font-mono text-base"
              />
            </div>

            <!-- Derived Preview Box -->
            <div
              class="p-3.5 bg-muted/70 rounded-xl border border-border/80 space-y-1"
            >
              <span
                class="text-[11px] text-muted-foreground uppercase font-semibold tracking-wider"
                >Derived Cash Preview</span
              >
              <div class="text-xl font-bold font-mono text-primary">
                {formatIdr(derivedIncomeIdr)}
              </div>
            </div>

            <div class="space-y-1.5">
              <Label for="quick-session">Session / Client Name (Optional)</Label
              >
              <Input
                id="quick-session"
                placeholder="e.g. Morning Grind / Discord Buyer"
                bind:value={quickIncomeSession}
              />
            </div>

            <div class="space-y-1.5">
              <Label for="quick-date">Date</Label>
              <Input id="quick-date" type="date" bind:value={quickIncomeDate} />
            </div>

            <Button class="w-full gap-2 rounded-xl" onclick={handleQuickIncome}>
              <Plus class="w-4 h-4" /> Log Bits Income
            </Button>
          </Card.Content>
        </Card.Root>

        <!-- Column 2: Quick Expense Entry -->
        <Card.Root class="shadow-sm">
          <Card.Header>
            <div class="flex items-center gap-2">
              <div class="p-1.5 rounded-lg bg-destructive/10 text-destructive">
                <TrendingDown class="w-4 h-4" />
              </div>
              <Card.Title class="text-base font-semibold"
                >Quick Expense Entry</Card.Title
              >
            </div>
            <Card.Description>Log operational cash expenses</Card.Description>
          </Card.Header>
          <Card.Content class="space-y-4">
            <div class="space-y-1.5">
              <Label for="expense-label">Expense Label</Label>
              <Input
                id="expense-label"
                placeholder="e.g. Proxy/VPN, Electricity PLN, Bot Sub"
                bind:value={quickExpenseLabel}
              />
            </div>

            <div class="space-y-1.5">
              <Label for="expense-amount">Amount (IDR)</Label>
              <Input
                id="expense-amount"
                type="number"
                step="5000"
                bind:value={quickExpenseAmount}
                class="font-mono text-base"
              />
            </div>

            <div class="space-y-1.5">
              <Label for="expense-date">Date</Label>
              <Input
                id="expense-date"
                type="date"
                bind:value={quickExpenseDate}
              />
            </div>

            <div class="space-y-1.5">
              <Label for="expense-notes">Notes (Optional)</Label>
              <Input
                id="expense-notes"
                placeholder="Invoice #, notes, or details..."
                bind:value={quickExpenseNotes}
              />
            </div>

            <Button
              variant="secondary"
              class="w-full gap-2 rounded-xl"
              onclick={handleQuickExpense}
            >
              <Plus class="w-4 h-4" /> Log Expense
            </Button>
          </Card.Content>
        </Card.Root>

        <!-- Column 3: Live Status Panel -->
        <Card.Root class="shadow-sm md:col-span-2 xl:col-span-1">
          <Card.Header>
            <div class="flex items-center gap-2">
              <div class="p-1.5 rounded-lg bg-primary/10 text-primary">
                <Bot class="w-4 h-4" />
              </div>
              <Card.Title class="text-base font-semibold"
                >Live Status Panel</Card.Title
              >
            </div>
            <Card.Description
              >Active bot subscriptions & expiring buffs</Card.Description
            >
          </Card.Header>
          <Card.Content class="space-y-5">
            <!-- Subscriptions Section -->
            <div class="space-y-2">
              <div class="flex items-center justify-between">
                <span
                  class="text-xs font-semibold text-muted-foreground uppercase tracking-wider flex items-center gap-1.5"
                >
                  <CalendarClock class="w-3.5 h-3.5 text-primary" /> Active Subscriptions
                </span>
                <span class="text-[11px] text-muted-foreground"
                  >{subsList.length} total</span
                >
              </div>

              {#if subsList.length === 0}
                <div
                  class="p-3 text-center rounded-xl border border-dashed border-border text-xs text-muted-foreground"
                >
                  No active bot subscriptions.
                </div>
              {:else}
                <div class="space-y-2 max-h-48 overflow-y-auto pr-1">
                  {#each subsList as sub}
                    {@const daysLeft = calculateDaysLeft(sub.end_date)}
                    <div
                      class="flex items-center justify-between p-2.5 rounded-xl border border-border bg-card/60"
                    >
                      <div>
                        <p class="text-xs font-semibold text-foreground">
                          {sub.name}
                        </p>
                        <p class="text-[11px] text-muted-foreground">
                          Expires: {sub.end_date}
                        </p>
                      </div>
                      <Badge
                        variant={daysLeft <= 3 ? "destructive" : "secondary"}
                        class="text-[10px]"
                      >
                        {daysLeft > 0 ? `${daysLeft}d left` : "Expired"}
                      </Badge>
                    </div>
                  {/each}
                </div>
              {/if}
            </div>

            <!-- Buff Timers Section -->
            <div class="space-y-2 pt-3 border-t border-border">
              <div class="flex items-center justify-between">
                <span
                  class="text-xs font-semibold text-muted-foreground uppercase tracking-wider flex items-center gap-1.5"
                >
                  <Sparkles class="w-3.5 h-3.5 text-primary" /> Buff Timers
                </span>
                {#if summary.expiring_buffs_count > 0}
                  <Badge variant="destructive" class="text-[10px]">
                    {summary.expiring_buffs_count} expiring soon
                  </Badge>
                {/if}
              </div>

              {#if buffsList.length === 0}
                <div
                  class="p-3 text-center rounded-xl border border-dashed border-border text-xs text-muted-foreground"
                >
                  No buff timers active.
                </div>
              {:else}
                <div class="space-y-2 max-h-48 overflow-y-auto pr-1">
                  {#each buffsList as buff}
                    <div
                      class="flex items-center justify-between p-2.5 rounded-xl border border-border bg-card/60"
                    >
                      <div>
                        <p class="text-xs font-semibold text-foreground">
                          {buff.name}
                        </p>
                        <p class="text-[11px] text-muted-foreground">
                          {buff.period} buff
                        </p>
                      </div>
                      <Badge
                        variant={isExpiringSoon(buff.expires_at)
                          ? "destructive"
                          : "outline"}
                        class="text-[10px]"
                      >
                        {calculateBuffTimeRemaining(buff.expires_at)}
                      </Badge>
                    </div>
                  {/each}
                </div>
              {/if}
            </div>
          </Card.Content>
        </Card.Root>
      </div>
    </Tabs.Content>

    <!-- TAB 2: INCOME HISTORY -->
    <Tabs.Content value="income" class="w-full mt-0">
      <Card.Root class="shadow-sm">
        <Card.Header>
          <Card.Title>Income Ledger</Card.Title>
          <Card.Description
            >History of Bits farmed and sold ({incomeList.length} total entries)</Card.Description
          >
        </Card.Header>
        <Card.Content>
          {#if incomeList.length === 0}
            <div class="text-center py-12 text-muted-foreground space-y-2">
              <Coins class="w-8 h-8 mx-auto text-muted-foreground/40" />
              <p class="text-sm">No income recorded yet.</p>
              <Button
                size="sm"
                variant="outline"
                onclick={() => (activeTab = "home")}
              >
                + Log your first Bits sale
              </Button>
            </div>
          {:else}
            <div class="overflow-x-auto rounded-xl border border-border">
              <Table.Root>
                <Table.Header>
                  <Table.Row class="bg-muted/40">
                    <Table.Head class="w-28">Date</Table.Head>
                    <Table.Head>Session / Client</Table.Head>
                    <Table.Head class="text-right">Bits Farmed</Table.Head>
                    <Table.Head class="text-right">Rate / 1M</Table.Head>
                    <Table.Head class="text-right">Derived IDR</Table.Head>
                    <Table.Head>Notes</Table.Head>
                    <Table.Head class="text-center w-20">Action</Table.Head>
                  </Table.Row>
                </Table.Header>
                <Table.Body>
                  {#each incomeList as inc}
                    <Table.Row>
                      <Table.Cell class="font-mono text-xs"
                        >{inc.date}</Table.Cell
                      >
                      <Table.Cell class="font-medium text-foreground"
                        >{inc.session_label || "-"}</Table.Cell
                      >
                      <Table.Cell
                        class="text-right font-mono font-semibold text-primary"
                      >
                        {formatBits(inc.bits)}
                      </Table.Cell>
                      <Table.Cell class="text-right font-mono"
                        >{formatIdr(inc.rate_per_million)}</Table.Cell
                      >
                      <Table.Cell
                        class="text-right font-mono font-bold text-foreground"
                      >
                        {formatIdr(
                          (inc.bits / 1_000_000) * inc.rate_per_million,
                        )}
                      </Table.Cell>
                      <Table.Cell class="text-xs text-muted-foreground"
                        >{inc.notes || "-"}</Table.Cell
                      >
                      <Table.Cell class="text-center">
                        <Button
                          variant="ghost"
                          size="icon"
                          class="h-8 w-8 text-muted-foreground hover:text-destructive"
                          onclick={() => handleDeleteIncome(inc.id)}
                        >
                          <Trash2 class="w-4 h-4" />
                        </Button>
                      </Table.Cell>
                    </Table.Row>
                  {/each}
                </Table.Body>
              </Table.Root>
            </div>
          {/if}
        </Card.Content>
      </Card.Root>
    </Tabs.Content>

    <!-- TAB 3: EXPENSES HISTORY -->
    <Tabs.Content value="expenses" class="w-full mt-0">
      <Card.Root class="shadow-sm">
        <Card.Header>
          <Card.Title>Expense Ledger</Card.Title>
          <Card.Description
            >All recorded operational costs and cash expenses ({expenseList.length}
            total entries)</Card.Description
          >
        </Card.Header>
        <Card.Content>
          {#if expenseList.length === 0}
            <div class="text-center py-12 text-muted-foreground space-y-2">
              <Receipt class="w-8 h-8 mx-auto text-muted-foreground/40" />
              <p class="text-sm">No expenses recorded yet.</p>
              <Button
                size="sm"
                variant="outline"
                onclick={() => (activeTab = "home")}
              >
                + Log an expense
              </Button>
            </div>
          {:else}
            <div class="overflow-x-auto rounded-xl border border-border">
              <Table.Root>
                <Table.Header>
                  <Table.Row class="bg-muted/40">
                    <Table.Head class="w-28">Date</Table.Head>
                    <Table.Head>Expense Label</Table.Head>
                    <Table.Head class="text-right">Amount (IDR)</Table.Head>
                    <Table.Head>Notes</Table.Head>
                    <Table.Head class="text-center w-20">Action</Table.Head>
                  </Table.Row>
                </Table.Header>
                <Table.Body>
                  {#each expenseList as exp}
                    <Table.Row>
                      <Table.Cell class="font-mono text-xs"
                        >{exp.date}</Table.Cell
                      >
                      <Table.Cell class="font-semibold text-foreground"
                        >{exp.label}</Table.Cell
                      >
                      <Table.Cell
                        class="text-right font-mono font-bold text-destructive"
                      >
                        {formatIdr(exp.amount_idr)}
                      </Table.Cell>
                      <Table.Cell class="text-xs text-muted-foreground"
                        >{exp.notes || "-"}</Table.Cell
                      >
                      <Table.Cell class="text-center">
                        <Button
                          variant="ghost"
                          size="icon"
                          class="h-8 w-8 text-muted-foreground hover:text-destructive"
                          onclick={() => handleDeleteExpense(exp.id)}
                        >
                          <Trash2 class="w-4 h-4" />
                        </Button>
                      </Table.Cell>
                    </Table.Row>
                  {/each}
                </Table.Body>
              </Table.Root>
            </div>
          {/if}
        </Card.Content>
      </Card.Root>
    </Tabs.Content>

    <!-- TAB 4: ACCOUNTS -->
    <Tabs.Content value="accounts" class="w-full mt-0 space-y-6">
      <!-- Add Account Card -->
      <Card.Root class="shadow-sm">
        <Card.Header>
          <Card.Title class="text-base">Add New Player / Bot Account</Card.Title
          >
          <Card.Description
            >Create accounts to organize buff timers and subscriptions</Card.Description
          >
        </Card.Header>
        <Card.Content>
          <div class="grid grid-cols-1 sm:grid-cols-3 gap-4 items-end">
            <div class="space-y-1.5 sm:col-span-1">
              <Label for="acc-name">Account Name</Label>
              <Input
                id="acc-name"
                placeholder="e.g. Bot-02 (Secondary)"
                bind:value={newAccountName}
              />
            </div>
            <div class="space-y-1.5 sm:col-span-1">
              <Label for="acc-notes">Notes</Label>
              <Input
                id="acc-notes"
                placeholder="Level, role, or server..."
                bind:value={newAccountNotes}
              />
            </div>
            <Button
              class="sm:col-span-1 gap-2 rounded-xl"
              onclick={handleCreateAccount}
            >
              <Plus class="w-4 h-4" /> Add Account
            </Button>
          </div>
        </Card.Content>
      </Card.Root>

      <!-- Accounts Table -->
      <Card.Root class="shadow-sm">
        <Card.Header>
          <Card.Title>Account Profiles</Card.Title>
          <Card.Description
            >Deleting an account cascades to its buffs and subscriptions</Card.Description
          >
        </Card.Header>
        <Card.Content>
          <div class="overflow-x-auto rounded-xl border border-border">
            <Table.Root>
              <Table.Header>
                <Table.Row class="bg-muted/40">
                  <Table.Head class="w-28">Status</Table.Head>
                  <Table.Head>Name</Table.Head>
                  <Table.Head>Notes</Table.Head>
                  <Table.Head class="text-right w-44">Actions</Table.Head>
                </Table.Row>
              </Table.Header>
              <Table.Body>
                {#each accounts as acc}
                  <Table.Row>
                    <Table.Cell>
                      {#if acc.active}
                        <Badge variant="default" class="gap-1">
                          <Check class="w-3 h-3" /> Active
                        </Badge>
                      {:else}
                        <Badge variant="secondary">Inactive</Badge>
                      {/if}
                    </Table.Cell>
                    <Table.Cell class="font-semibold text-foreground"
                      >{acc.name}</Table.Cell
                    >
                    <Table.Cell class="text-xs text-muted-foreground"
                      >{acc.notes || "-"}</Table.Cell
                    >
                    <Table.Cell class="text-right space-x-2">
                      {#if !acc.active}
                        <Button
                          variant="outline"
                          size="sm"
                          class="rounded-lg"
                          onclick={() => handleSetActiveAccount(acc.id)}
                        >
                          Set Active
                        </Button>
                      {/if}
                      <Button
                        variant="ghost"
                        size="icon"
                        class="h-8 w-8 text-muted-foreground hover:text-destructive"
                        onclick={() => handleDeleteAccount(acc.id)}
                      >
                        <Trash2 class="w-4 h-4" />
                      </Button>
                    </Table.Cell>
                  </Table.Row>
                {/each}
              </Table.Body>
            </Table.Root>
          </div>
        </Card.Content>
      </Card.Root>
    </Tabs.Content>

    <!-- TAB 5: BUFFS & SUBSCRIPTIONS -->
    <Tabs.Content value="buffs_subs" class="w-full mt-0 space-y-6">
      <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 w-full items-start">
        <!-- Buffs Section -->
        <Card.Root class="shadow-sm">
          <Card.Header>
            <div class="flex items-center gap-2">
              <div class="p-1.5 rounded-lg bg-primary/10 text-primary">
                <Sparkles class="w-4 h-4" />
              </div>
              <Card.Title class="text-base font-semibold"
                >Buff Timers</Card.Title
              >
            </div>
            <Card.Description
              >Booster timers for <span class="font-semibold text-foreground"
                >{summary.active_account?.name || "Active Account"}</span
              ></Card.Description
            >
          </Card.Header>
          <Card.Content class="space-y-5">
            <!-- Add Buff Form -->
            <div
              class="p-4 bg-muted/60 border border-border rounded-xl space-y-3.5"
            >
              <span
                class="text-xs font-semibold uppercase tracking-wider text-muted-foreground"
                >Add Buff Timer</span
              >
              <div class="grid grid-cols-2 gap-3">
                <div class="space-y-1">
                  <Label for="buff-name">Buff Name</Label>
                  <Input id="buff-name" bind:value={newBuffName} />
                </div>
                <div class="space-y-1">
                  <Label for="buff-period">Period Type</Label>
                  <select
                    id="buff-period"
                    bind:value={newBuffPeriod}
                    class="w-full bg-background border border-input rounded-md h-9 px-3 text-xs text-foreground focus:outline-none focus:ring-2 focus:ring-ring"
                  >
                    <option value="weekly">Weekly (7 Days)</option>
                    <option value="monthly">Monthly (30 Days)</option>
                    <option value="custom">Custom</option>
                  </select>
                </div>
              </div>
              <div class="grid grid-cols-2 gap-3">
                {#if newBuffPeriod === 'custom'}
                  <div class="space-y-1">
                    <Label for="buff-exp">Expires On</Label>
                    <Input id="buff-exp" type="date" bind:value={newBuffCustomExpiry} />
                  </div>
                {/if}
                <div class="space-y-1 {newBuffPeriod !== 'custom' ? 'col-span-2' : ''}">
                  <Label for="buff-cost">Cost IDR (Optional)</Label>
                  <Input
                    id="buff-cost"
                    type="number"
                    bind:value={newBuffCost}
                  />
                </div>
              </div>
              <Button
                size="sm"
                class="w-full gap-2 rounded-xl"
                onclick={handleCreateBuff}
              >
                <Plus class="w-3.5 h-3.5" /> Start Buff Timer
              </Button>
            </div>

            <!-- Buffs List -->
            <div class="space-y-2">
              {#if buffsList.length === 0}
                <div
                  class="p-4 text-center border border-dashed border-border rounded-xl text-xs text-muted-foreground"
                >
                  No active buff timers.
                </div>
              {:else}
                <div class="space-y-2">
                  {#each buffsList as buff}
                    <div
                      class="flex items-center justify-between p-3 rounded-xl border border-border bg-card/60"
                    >
                      <div>
                        <p class="text-xs font-bold text-foreground">
                          {buff.name}
                        </p>
                        <p class="text-[11px] text-muted-foreground">
                          Expires: {new Date(buff.expires_at).toLocaleString()}
                        </p>
                      </div>
                      <div class="flex items-center gap-2">
                        <Badge
                          variant={isExpiringSoon(buff.expires_at)
                            ? "destructive"
                            : "outline"}
                        >
                          {calculateBuffTimeRemaining(buff.expires_at)}
                        </Badge>
                        <Button
                          variant="ghost"
                          size="icon"
                          class="h-8 w-8 text-muted-foreground hover:text-destructive"
                          onclick={() => handleDeleteBuff(buff.id)}
                        >
                          <Trash2 class="w-3.5 h-3.5" />
                        </Button>
                      </div>
                    </div>
                  {/each}
                </div>
              {/if}
            </div>
          </Card.Content>
        </Card.Root>

        <!-- Subscriptions Section -->
        <Card.Root class="shadow-sm">
          <Card.Header>
            <div class="flex items-center gap-2">
              <div class="p-1.5 rounded-lg bg-primary/10 text-primary">
                <CalendarClock class="w-4 h-4" />
              </div>
              <Card.Title class="text-base font-semibold"
                >Bot Subscriptions</Card.Title
              >
            </div>
            <Card.Description
              >Renewal windows for <span class="font-semibold text-foreground"
                >{summary.active_account?.name || "Active Account"}</span
              ></Card.Description
            >
          </Card.Header>
          <Card.Content class="space-y-5">
            <!-- Add Subscription Form -->
            <div
              class="p-4 bg-muted/60 border border-border rounded-xl space-y-3.5"
            >
              <span
                class="text-xs font-semibold uppercase tracking-wider text-muted-foreground"
                >Add Bot Subscription</span
              >
              <div class="space-y-1">
                <Label for="sub-name">Subscription / License Name</Label>
                <Input id="sub-name" bind:value={newSubName} />
              </div>
              <div class="grid grid-cols-2 gap-3">
                <div class="space-y-1">
                  <Label for="sub-start">Start Date</Label>
                  <Input
                    id="sub-start"
                    type="date"
                    bind:value={newSubStartDate}
                  />
                </div>
                <div class="space-y-1">
                  <Label for="sub-end">End Date</Label>
                  <Input id="sub-end" type="date" bind:value={newSubEndDate} />
                </div>
              </div>
              <div class="space-y-1">
                <Label for="sub-cost">Cost IDR (Optional)</Label>
                <Input id="sub-cost" type="number" bind:value={newSubCost} />
              </div>
              <Button
                size="sm"
                class="w-full gap-2 rounded-xl"
                onclick={handleCreateSubscription}
              >
                <Plus class="w-3.5 h-3.5" /> Add Subscription
              </Button>
            </div>

            <!-- Subscriptions List -->
            <div class="space-y-2">
              {#if subsList.length === 0}
                <div
                  class="p-4 text-center border border-dashed border-border rounded-xl text-xs text-muted-foreground"
                >
                  No active bot subscriptions.
                </div>
              {:else}
                <div class="space-y-2">
                  {#each subsList as sub}
                    {@const daysLeft = calculateDaysLeft(sub.end_date)}
                    <div
                      class="flex items-center justify-between p-3 rounded-xl border border-border bg-card/60"
                    >
                      <div>
                        <p class="text-xs font-bold text-foreground">
                          {sub.name}
                        </p>
                        <p class="text-[11px] text-muted-foreground">
                          {sub.start_date} to {sub.end_date}
                        </p>
                      </div>
                      <div class="flex items-center gap-2">
                        <Badge
                          variant={daysLeft <= 3 ? "destructive" : "secondary"}
                        >
                          {daysLeft > 0 ? `${daysLeft} days left` : "Expired"}
                        </Badge>
                        <Button
                          variant="ghost"
                          size="icon"
                          class="h-8 w-8 text-muted-foreground hover:text-destructive"
                          onclick={() => handleDeleteSubscription(sub.id)}
                        >
                          <Trash2 class="w-3.5 h-3.5" />
                        </Button>
                      </div>
                    </div>
                  {/each}
                </div>
              {/if}
            </div>
          </Card.Content>
        </Card.Root>
      </div>
    </Tabs.Content>
  </Tabs.Root>
</div>
