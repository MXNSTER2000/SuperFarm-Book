<script lang="ts">
  /**
   * AddEntryDialog Component
   * Modal dialog for creating new Income, Expense, or Account entries.
   * Uses semantic tokens from app.css.
   */
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { PlusIcon as Plus } from "phosphor-svelte";
  import { formatIdr, getTodayDateStr } from "$lib/formatters.js";

  let {
    open = $bindable(false),
    entryType = "income",
    lastUsedRate = 15000,
    onCreateIncome = () => {},
    onCreateExpense = () => {},
    onCreateAccount = () => {},
  }: {
    open: boolean;
    entryType: "income" | "expense" | "account";
    lastUsedRate?: number;
    onCreateIncome: (data: {
      bitsM: number;
      rate?: number | null;
      date: string;
      session?: string;
      notes?: string;
    }) => void;
    onCreateExpense: (data: {
      label: string;
      amount: number;
      date: string;
      notes?: string;
    }) => void;
    onCreateAccount: (data: { name: string; notes?: string }) => void;
  } = $props();

  // Income form state
  let quickBitsM = $state<number>(50);
  let quickRate = $state<number | null>(null);
  let quickIncomeSession = $state("");
  let quickIncomeDate = $state(getTodayDateStr());
  let quickIncomeNotes = $state("");
  let derivedIncomeIdr = $derived(
    quickRate && quickRate > 0 ? quickBitsM * quickRate : null
  );

  // Expense form state
  let quickExpenseLabel = $state("");
  let quickExpenseAmount = $state(100000);
  let quickExpenseDate = $state(getTodayDateStr());
  let quickExpenseNotes = $state("");

  // Account form state
  let newAccountName = $state("");
  let newAccountNotes = $state("");

  // We allow quickRate to remain null/empty if bits are not yet sold
  let rateInitialized = $state(false);
  $effect(() => {
    if (!rateInitialized && lastUsedRate && lastUsedRate > 0) {
      // Keep empty by default as requested, or user can type it
      rateInitialized = true;
    }
  });

  function submitIncome() {
    onCreateIncome({
      bitsM: quickBitsM,
      rate: quickRate && Number(quickRate) > 0 ? Number(quickRate) : null,
      date: quickIncomeDate,
      session: quickIncomeSession,
      notes: quickIncomeNotes,
    });
    quickIncomeSession = "";
    quickIncomeNotes = "";
  }

  function submitExpense() {
    onCreateExpense({
      label: quickExpenseLabel,
      amount: quickExpenseAmount,
      date: quickExpenseDate,
      notes: quickExpenseNotes,
    });
    quickExpenseLabel = "";
    quickExpenseNotes = "";
  }

  function submitAccount() {
    onCreateAccount({
      name: newAccountName,
      notes: newAccountNotes,
    });
    newAccountName = "";
    newAccountNotes = "";
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content class="sm:max-w-md bg-card border-border">
    <Dialog.Header>
      <Dialog.Title class="text-base font-bold">
        {#if entryType === "income"}
          Log Bits Income
        {:else if entryType === "expense"}
          Log Operational Expense
        {:else}
          Add Bot Account
        {/if}
      </Dialog.Title>
      <Dialog.Description class="text-xs text-muted-foreground">
        {#if entryType === "income"}
          Enter Bits farmed (in Millions) and current rate
        {:else if entryType === "expense"}
          Record electricity, proxy, license, or booster costs
        {:else}
          Register a new bot farming character profile
        {/if}
      </Dialog.Description>
    </Dialog.Header>

    {#if entryType === "income"}
      <div class="space-y-4 py-2">
        <div class="grid grid-cols-2 gap-3">
          <div class="space-y-1">
            <Label for="modal-bits">Bits (in Millions)</Label>
            <Input id="modal-bits" type="number" step="any" bind:value={quickBitsM} class="font-mono" />
          </div>
          <div class="space-y-1">
            <Label for="modal-rate">Rate / 1M (IDR) <span class="text-muted-foreground font-normal text-[11px]">(Optional)</span></Label>
            <Input
              id="modal-rate"
              type="number"
              step="100"
              placeholder={lastUsedRate ? `e.g. ${lastUsedRate} (optional)` : "Optional"}
              bind:value={quickRate}
              class="font-mono"
            />
          </div>
        </div>

        <div class="p-2.5 rounded-lg bg-muted border border-border flex items-center justify-between">
          <span class="text-xs font-medium text-muted-foreground uppercase">Estimated Value:</span>
          {#if derivedIncomeIdr !== null}
            <span class="text-sm font-bold font-mono text-primary">{formatIdr(derivedIncomeIdr)}</span>
          {:else}
            <div class="flex items-center gap-2 font-mono">
              <span class="text-xs font-semibold text-muted-foreground">Rp 0</span>
              <span class="text-[10px] font-semibold text-muted-foreground bg-card px-1.5 py-0.5 rounded border border-border">Unsold</span>
            </div>
          {/if}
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
        <Button variant="outline" onclick={() => (open = false)}>Cancel</Button>
        <Button onclick={submitIncome} class="gap-1.5 cursor-pointer">
          <Plus class="w-4 h-4" /> Save Income
        </Button>
      </Dialog.Footer>
    {:else if entryType === "expense"}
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
        <Button variant="outline" onclick={() => (open = false)}>Cancel</Button>
        <Button variant="destructive" onclick={submitExpense} class="gap-1.5 cursor-pointer">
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
        <Button variant="outline" onclick={() => (open = false)}>Cancel</Button>
        <Button onclick={submitAccount} class="gap-1.5 cursor-pointer">
          <Plus class="w-4 h-4" /> Add Account
        </Button>
      </Dialog.Footer>
    {/if}
  </Dialog.Content>
</Dialog.Root>
