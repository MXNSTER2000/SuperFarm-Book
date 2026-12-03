<script lang="ts">
  /**
   * AddEntryDialog Component
   * Modal dialog for creating & editing Income, Expense, or Account entries.
   * Uses semantic tokens from app.css and reactive i18n translations.
   */
  import * as Dialog from "$lib/components/ui/dialog";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { DatePicker } from "$lib/components/ui/date-picker/index.js";
  import { PlusIcon as Plus, PencilSimpleIcon as Pencil } from "phosphor-svelte";
  import CategoryDropdown from "./CategoryDropdown.svelte";
  import { formatIdr, formatNumberDots, getTodayDateStr } from "$lib/formatters.js";
  import { t } from "$lib/i18n/index.svelte.js";
  import type {
    Account,
    Income,
    Expense,
    AccountCategory,
    RecordIdLike,
  } from "$lib/types.js";

  let {
    open = $bindable(false),
    entryType = "income",
    lastUsedRate = 15000,
    editingItem = null,
    onCreateIncome = () => {},
    onUpdateIncome = () => {},
    onCreateExpense = () => {},
    onUpdateExpense = () => {},
    onCreateAccount = () => {},
    onUpdateAccount = () => {},
  }: {
    open: boolean;
    entryType: "income" | "expense" | "account";
    lastUsedRate?: number;
    editingItem?: Income | Expense | Account | null;
    onCreateIncome: (data: {
      bitsM: number;
      rate?: number | null;
      date: string;
      session?: string;
      notes?: string;
    }) => void;
    onUpdateIncome?: (
      id: RecordIdLike,
      data: {
        bitsM: number;
        rate?: number | null;
        date: string;
        session?: string;
        notes?: string;
      }
    ) => void;
    onCreateExpense: (data: {
      label: string;
      amount: number;
      date: string;
      notes?: string;
    }) => void;
    onUpdateExpense?: (
      id: RecordIdLike,
      data: {
        label: string;
        amount: number;
        date: string;
        notes?: string;
      }
    ) => void;
    onCreateAccount: (data: { name: string; notes?: string; category?: AccountCategory }) => void;
    onUpdateAccount?: (
      id: RecordIdLike,
      data: { name: string; notes?: string; category: AccountCategory }
    ) => void;
  } = $props();

  // Income form state
  let quickBitsM = $state<number>(50);
  let quickRate = $state<number | null>(null);
  let quickRateStr = $state("");
  let quickIncomeSession = $state("");
  let quickIncomeDate = $state(getTodayDateStr());
  let quickIncomeNotes = $state("");
  let derivedIncomeIdr = $derived(
    quickRate && quickRate > 0 ? quickBitsM * quickRate : null
  );

  // Expense form state
  let quickExpenseLabel = $state("");
  let quickExpenseAmount = $state(100000);
  let quickExpenseAmountStr = $state(formatNumberDots(100000));
  let quickExpenseDate = $state(getTodayDateStr());
  let quickExpenseNotes = $state("");

  function handleExpenseAmountInput(e: Event) {
    const input = e.target as HTMLInputElement;
    const raw = input.value;
    const cursor = input.selectionStart ?? raw.length;
    const digitsBeforeCursor = raw.slice(0, cursor).replace(/\D/g, "").length;

    const cleanDigits = raw.replace(/\D/g, "");
    if (!cleanDigits) {
      quickExpenseAmountStr = "";
      quickExpenseAmount = 0;
      return;
    }

    const formatted = formatNumberDots(cleanDigits);
    quickExpenseAmountStr = formatted;
    quickExpenseAmount = parseInt(cleanDigits, 10);

    requestAnimationFrame(() => {
      let newCursor = 0;
      let countedDigits = 0;
      for (let i = 0; i < formatted.length; i++) {
        if (countedDigits === digitsBeforeCursor) {
          newCursor = i;
          break;
        }
        if (/\d/.test(formatted[i])) {
          countedDigits++;
        }
        newCursor = i + 1;
      }
      input.setSelectionRange(newCursor, newCursor);
    });
  }

  function handleRateInput(e: Event) {
    const input = e.target as HTMLInputElement;
    const raw = input.value;
    const cursor = input.selectionStart ?? raw.length;
    const digitsBeforeCursor = raw.slice(0, cursor).replace(/\D/g, "").length;

    const cleanDigits = raw.replace(/\D/g, "");
    if (!cleanDigits) {
      quickRateStr = "";
      quickRate = null;
      return;
    }

    const formatted = formatNumberDots(cleanDigits);
    quickRateStr = formatted;
    quickRate = parseInt(cleanDigits, 10);

    requestAnimationFrame(() => {
      let newCursor = 0;
      let countedDigits = 0;
      for (let i = 0; i < formatted.length; i++) {
        if (countedDigits === digitsBeforeCursor) {
          newCursor = i;
          break;
        }
        if (/\d/.test(formatted[i])) {
          countedDigits++;
        }
        newCursor = i + 1;
      }
      input.setSelectionRange(newCursor, newCursor);
    });
  }

  // Account form state
  let newAccountName = $state("");
  let newAccountNotes = $state("");
  let newAccountCategory = $state<AccountCategory>("active");

  // Sync form inputs when editingItem changes or modal opens
  let lastLoadedEditId = $state<RecordIdLike | undefined>(undefined);

  $effect(() => {
    if (open) {
      if (editingItem) {
        const itemAny = editingItem as any;
        const itemId = itemAny?.id;
        if (itemId !== lastLoadedEditId) {
          lastLoadedEditId = itemId;
          if ("bits" in itemAny) {
            // Income item
            quickBitsM = itemAny.bits / 1_000_000;
            quickRate = itemAny.rate_per_million ?? null;
            quickRateStr = quickRate ? formatNumberDots(quickRate) : "";
            quickIncomeDate = itemAny.date;
            quickIncomeSession = itemAny.session_label || "";
            quickIncomeNotes = itemAny.notes || "";
          } else if ("amount_idr" in itemAny) {
            // Expense item
            quickExpenseLabel = itemAny.label || "";
            quickExpenseAmount = itemAny.amount_idr || 0;
            quickExpenseAmountStr = formatNumberDots(quickExpenseAmount);
            quickExpenseDate = itemAny.date;
            quickExpenseNotes = itemAny.notes || "";
          } else if ("name" in itemAny) {
            // Account item
            newAccountName = itemAny.name || "";
            newAccountNotes = itemAny.notes || "";
            newAccountCategory = (itemAny.category as AccountCategory) || "active";
          }
        }
      } else {
        if (lastLoadedEditId !== null) {
          lastLoadedEditId = null;
          quickBitsM = 50;
          quickRate = null;
          quickRateStr = "";
          quickIncomeDate = getTodayDateStr();
          quickIncomeSession = "";
          quickIncomeNotes = "";
          quickExpenseLabel = "";
          quickExpenseAmount = 100000;
          quickExpenseAmountStr = formatNumberDots(100000);
          quickExpenseDate = getTodayDateStr();
          quickExpenseNotes = "";
          newAccountName = "";
          newAccountNotes = "";
          newAccountCategory = "active";
        }
      }
    } else {
      lastLoadedEditId = undefined;
    }
  });

  function submitIncome() {
    if (!quickIncomeDate || quickBitsM <= 0) return;
    if (editingItem && "bits" in editingItem) {
      onUpdateIncome?.(editingItem.id, {
        bitsM: quickBitsM,
        rate: quickRate && Number(quickRate) > 0 ? Number(quickRate) : null,
        date: quickIncomeDate,
        session: quickIncomeSession,
        notes: quickIncomeNotes,
      });
    } else {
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
  }

  function submitExpense() {
    if (!quickExpenseDate || !quickExpenseLabel || quickExpenseAmount <= 0) {
      return;
    }
    if (editingItem && "amount_idr" in editingItem) {
      onUpdateExpense?.(editingItem.id, {
        label: quickExpenseLabel,
        amount: quickExpenseAmount,
        date: quickExpenseDate,
        notes: quickExpenseNotes,
      });
    } else {
      onCreateExpense({
        label: quickExpenseLabel,
        amount: quickExpenseAmount,
        date: quickExpenseDate,
        notes: quickExpenseNotes,
      });
      quickExpenseLabel = "";
      quickExpenseNotes = "";
    }
  }

  function submitAccount() {
    if (!newAccountName.trim()) return;
    if (editingItem && "name" in editingItem) {
      onUpdateAccount?.(editingItem.id, {
        name: newAccountName.trim(),
        notes: newAccountNotes.trim(),
        category: newAccountCategory,
      });
    } else {
      onCreateAccount({
        name: newAccountName.trim(),
        notes: newAccountNotes.trim(),
        category: newAccountCategory,
      });
      newAccountName = "";
      newAccountNotes = "";
      newAccountCategory = "active";
    }
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Content class="sm:max-w-md bg-card border-border">
    <Dialog.Header>
      <Dialog.Title class="text-base font-bold">
        {#if entryType === "income"}
          {editingItem ? t('dialog.editIncome') : t('dialog.logIncome')}
        {:else if entryType === "expense"}
          {editingItem ? t('dialog.editExpense') : t('dialog.logExpense')}
        {:else}
          {editingItem ? t('dialog.editAccount') : t('dialog.addAccount')}
        {/if}
      </Dialog.Title>
      <Dialog.Description class="text-xs text-muted-foreground">
        {#if entryType === "income"}
          {editingItem ? t('dialog.editIncomeDesc') : t('dialog.logIncomeDesc')}
        {:else if entryType === "expense"}
          {editingItem ? t('dialog.editExpenseDesc') : t('dialog.logExpenseDesc')}
        {:else}
          {editingItem ? t('dialog.editAccountDesc') : t('dialog.addAccountDesc')}
        {/if}
      </Dialog.Description>
    </Dialog.Header>

    {#if entryType === "income"}
      <div class="space-y-4 py-2">
        <div class="grid grid-cols-2 gap-3">
          <div class="space-y-1">
            <Label for="modal-bits">{t('dialog.bitsMillions')}</Label>
            <Input id="modal-bits" type="number" step="any" bind:value={quickBitsM} class="font-mono" />
          </div>
          <div class="space-y-1">
            <Label for="modal-rate">
              {t('dialog.ratePerMillion')} <span class="text-muted-foreground font-normal text-[11px]">({t('common.optional')})</span>
            </Label>
            <Input
              id="modal-rate"
              type="text"
              inputmode="numeric"
              placeholder={lastUsedRate ? t('dialog.ratePlaceholder', { rate: formatNumberDots(lastUsedRate) }) : t('common.optional')}
              value={quickRateStr}
              oninput={handleRateInput}
              class="font-mono"
            />
          </div>
        </div>

        <div class="p-2.5 rounded-lg bg-muted border border-border flex items-center justify-between">
          <span class="text-xs font-medium text-muted-foreground uppercase">{t('dialog.estimatedValue')}</span>
          {#if derivedIncomeIdr !== null}
            <span class="text-sm font-bold font-mono text-primary">{formatIdr(derivedIncomeIdr)}</span>
          {:else}
            <div class="flex items-center gap-2 font-mono">
              <span class="text-xs font-semibold text-muted-foreground">Rp 0</span>
              <Badge variant="outline" class="h-4.5 px-1.5 text-[10px] font-semibold text-muted-foreground bg-card rounded border-border">
                {t('income.unsold')}
              </Badge>
            </div>
          {/if}
        </div>

        <div class="grid grid-cols-2 gap-3">
          <div class="space-y-1">
            <Label for="modal-date">{t('dialog.date')}</Label>
            <DatePicker id="modal-date" bind:value={quickIncomeDate} />
          </div>
          <div class="space-y-1">
            <Label for="modal-session">{t('dialog.sessionLabel')}</Label>
            <Input id="modal-session" placeholder={t('dialog.sessionPlaceholder')} bind:value={quickIncomeSession} />
          </div>
        </div>

        <div class="space-y-1">
          <Label for="modal-notes">{t('dialog.notesOptional')}</Label>
          <Input id="modal-notes" placeholder={t('dialog.notesPlaceholder')} bind:value={quickIncomeNotes} />
        </div>
      </div>

      <Dialog.Footer class="gap-2 sm:gap-0">
        <Button variant="outline" onclick={() => (open = false)}>{t('common.cancel')}</Button>
        <Button onclick={submitIncome} class="gap-1.5 cursor-pointer">
          {#if editingItem}
            <Pencil class="w-4 h-4" /> {t('dialog.updateIncome')}
          {:else}
            <Plus class="w-4 h-4" /> {t('dialog.saveIncome')}
          {/if}
        </Button>
      </Dialog.Footer>
    {:else if entryType === "expense"}
      <div class="space-y-4 py-2">
        <div class="space-y-1">
          <Label for="modal-exp-label">{t('dialog.expenseLabel')}</Label>
          <Input
            id="modal-exp-label"
            placeholder={t('dialog.expensePlaceholder')}
            bind:value={quickExpenseLabel}
          />
        </div>

        <div class="grid grid-cols-2 gap-3">
          <div class="space-y-1">
            <Label for="modal-exp-amount">{t('dialog.amountIdr')}</Label>
            <Input
              id="modal-exp-amount"
              type="text"
              inputmode="numeric"
              value={quickExpenseAmountStr}
              oninput={handleExpenseAmountInput}
              class="font-mono"
            />
          </div>
          <div class="space-y-1">
            <Label for="modal-exp-date">{t('dialog.date')}</Label>
            <DatePicker id="modal-exp-date" bind:value={quickExpenseDate} />
          </div>
        </div>

        <div class="space-y-1">
          <Label for="modal-exp-notes">{t('dialog.notesOptional')}</Label>
          <Input id="modal-exp-notes" placeholder={t('dialog.expenseNotesPlaceholder')} bind:value={quickExpenseNotes} />
        </div>
      </div>

      <Dialog.Footer class="gap-2 sm:gap-0">
        <Button variant="outline" onclick={() => (open = false)}>{t('common.cancel')}</Button>
        <Button variant="destructive" onclick={submitExpense} class="gap-1.5 cursor-pointer">
          {#if editingItem}
            <Pencil class="w-4 h-4" /> {t('dialog.updateExpense')}
          {:else}
            <Plus class="w-4 h-4" /> {t('dialog.saveExpense')}
          {/if}
        </Button>
      </Dialog.Footer>
    {:else}
      <div class="space-y-4 py-2">
        <div class="space-y-1">
          <Label for="modal-acc-name">{t('dialog.accountName')}</Label>
          <Input id="modal-acc-name" placeholder={t('dialog.accountNamePlaceholder')} bind:value={newAccountName} />
        </div>

        <div class="space-y-1">
          <Label for="modal-acc-category">{t('dialog.category')}</Label>
          <CategoryDropdown
            fullWidth
            value={newAccountCategory}
            onValueChange={(c) => (newAccountCategory = c)}
          />
        </div>

        <div class="space-y-1">
          <Label for="modal-acc-notes">{t('dialog.accountNotes')}</Label>
          <Input id="modal-acc-notes" placeholder={t('dialog.accountNotesPlaceholder')} bind:value={newAccountNotes} />
        </div>
      </div>

      <Dialog.Footer class="gap-2 sm:gap-0">
        <Button variant="outline" onclick={() => (open = false)}>{t('common.cancel')}</Button>
        <Button onclick={submitAccount} class="gap-1.5 cursor-pointer">
          {#if editingItem}
            <Pencil class="w-4 h-4" /> {t('dialog.updateAccount')}
          {:else}
            <Plus class="w-4 h-4" /> {t('dialog.saveAccount')}
          {/if}
        </Button>
      </Dialog.Footer>
    {/if}
  </Dialog.Content>
</Dialog.Root>
