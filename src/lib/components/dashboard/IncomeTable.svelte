<script lang="ts">
  /**
   * IncomeTable Component
   * Displays history of bits farmed and sold in Indonesian Rupiah.
   * Uses semantic tokens from app.css and reactive i18n translations.
   */
  import * as Table from "$lib/components/ui/table";
  import * as Tooltip from "$lib/components/ui/tooltip/index.js";
  import * as Select from "$lib/components/ui/select/index.js";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { CoinsIcon as Coins, TrashIcon as Trash2, PencilSimpleIcon as Pencil, CalendarBlank } from "phosphor-svelte";
  import TablePagination from "./TablePagination.svelte";
  import { formatIdr, formatCurrencyUnits } from "$lib/formatters.js";
  import { i18n, t } from "$lib/i18n/index.svelte.js";
  import type { GameOption, Income, RecordIdLike } from "$lib/types.js";

  let {
    incomeList = [],
    totalIncomeIdr = 0,
    periodLabel = "",
    activeGame,
    onEditIncome = () => {},
    onDeleteIncome = () => {},
  }: {
    incomeList: Income[];
    totalIncomeIdr: number;
    periodLabel?: string;
    activeGame: GameOption;
    onEditIncome?: (inc: Income) => void;
    onDeleteIncome: (id: RecordIdLike) => void;
  } = $props();

  let currencyName = $derived(activeGame.currency_name || "Bits");
  let unitDivisor = $derived(
    activeGame.unit_divisor && activeGame.unit_divisor > 0
      ? activeGame.unit_divisor
      : 1_000_000,
  );
  let unitLabel = $derived(activeGame.unit_label ?? "M");
  let rateUnitLabel = $derived(activeGame.rate_unit_label || "1M");
  let availableCurrencies = $derived(
    activeGame.available_currencies && activeGame.available_currencies.length > 0
      ? activeGame.available_currencies
      : [currencyName],
  );
  let hasMultiCurrencies = $derived(availableCurrencies.length > 1);

  // Status & optional currency filter state
  let statusFilter = $state<"all" | "sold" | "unsold">("all");
  let currencyFilter = $state<string>("all");

  $effect(() => {
    if (!hasMultiCurrencies) {
      currencyFilter = "all";
    }
  });

  let currencyScopedIncome = $derived(
    currencyFilter === "all"
      ? incomeList
      : incomeList.filter((inc) => (inc.currency || currencyName) === currencyFilter),
  );

  let soldItems = $derived(
    currencyScopedIncome.filter((inc) => inc.rate_per_million && inc.rate_per_million > 0),
  );
  let unsoldItems = $derived(
    currencyScopedIncome.filter((inc) => !inc.rate_per_million || inc.rate_per_million <= 0),
  );

  let soldCount = $derived(soldItems.length);
  let unsoldCount = $derived(unsoldItems.length);

  let totalBitsSold = $derived(
    soldItems.reduce((acc, cur) => acc + cur.bits, 0),
  );
  let totalBitsUnsold = $derived(
    unsoldItems.reduce((acc, cur) => acc + cur.bits, 0),
  );

  let filteredIncome = $derived(
    statusFilter === "all"
      ? currencyScopedIncome
      : statusFilter === "sold"
        ? soldItems
        : unsoldItems,
  );

  // Client-side pagination state & runes
  let currentPage = $state(1);
  let pageSize = $state(25);

  let totalItems = $derived(filteredIncome.length);
  let totalPages = $derived(Math.max(1, Math.ceil(totalItems / pageSize)));

  $effect(() => {
    if (currentPage > totalPages) {
      currentPage = totalPages;
    }
  });

  let paginatedIncome = $derived(
    filteredIncome.slice((currentPage - 1) * pageSize, currentPage * pageSize),
  );
</script>

{#if incomeList.length === 0}
  <div class="text-center py-12 text-muted-foreground space-y-2">
    <Coins class="w-8 h-8 mx-auto text-muted-foreground/30" />
    <p class="text-sm">{t('income.empty')}</p>
  </div>
{:else}
  <!-- Status Filter Dropdown Bar -->
  <div
    class="px-4 py-2 bg-muted/15 border-b border-border flex items-center justify-between gap-3 text-xs flex-wrap"
  >
    <div class="flex items-center gap-2 flex-wrap">
      <Select.Root
        value={statusFilter}
        onValueChange={(val: string) => {
          if (val) statusFilter = val as "all" | "sold" | "unsold";
          currentPage = 1;
        }}
      >
        <Select.Trigger class="h-7.5 w-auto px-2.5 py-1 text-xs bg-card border-border cursor-pointer">
          <span class="text-muted-foreground mr-1.5">{t('common.filter')}</span>
          <span class="font-medium text-foreground">
            {statusFilter === "all"
              ? t('income.filterAll', { count: incomeList.length })
              : statusFilter === "sold"
                ? t('income.filterSold', { count: soldCount })
                : t('income.filterUnsold', { count: unsoldCount })}
          </span>
        </Select.Trigger>
        <Select.Content>
          <Select.Item value="all" label={t('income.filterAll', { count: incomeList.length })}>
            <span class="flex items-center gap-2">
              <span>{t('income.filterAll', { count: incomeList.length })}</span>
            </span>
          </Select.Item>
          <Select.Item value="sold" label={t('income.filterSold', { count: soldCount })}>
            <span class="flex items-center gap-2">
              <span class="w-2 h-2 rounded-full bg-emerald-500"></span>
              <span>{t('income.filterSold', { count: soldCount })}</span>
            </span>
          </Select.Item>
          <Select.Item value="unsold" label={t('income.filterUnsold', { count: unsoldCount })}>
            <span class="flex items-center gap-2">
              <span class="w-2 h-2 rounded-full bg-amber-500"></span>
              <span>{t('income.filterUnsold', { count: unsoldCount })}</span>
            </span>
          </Select.Item>
        </Select.Content>
      </Select.Root>

      {#if hasMultiCurrencies}
        <Select.Root
          value={currencyFilter}
          onValueChange={(val: string) => {
            if (val) currencyFilter = val;
            currentPage = 1;
          }}
        >
          <Select.Trigger class="h-7.5 w-auto px-2.5 py-1 text-xs bg-card border-border cursor-pointer">
            <span class="text-muted-foreground mr-1">{t('dialog.currencyLabel')}:</span>
            <span class="font-medium text-foreground">
              {currencyFilter === "all" ? t('income.filterAllCurrencies') : currencyFilter}
            </span>
          </Select.Trigger>
          <Select.Content>
            <Select.Item value="all" label={t('income.filterAllCurrencies')}>
              {t('income.filterAllCurrencies')}
            </Select.Item>
            {#each availableCurrencies as cur}
              <Select.Item value={cur} label={cur}>
                {cur}
              </Select.Item>
            {/each}
          </Select.Content>
        </Select.Root>
      {/if}

      {#if periodLabel}
        <Badge
          variant="outline"
          class="h-7 px-2.5 text-[11px] font-normal bg-background/50 border-border text-muted-foreground flex items-center gap-1.5"
        >
          <CalendarBlank class="w-3 h-3 text-primary" />
          <span>{periodLabel}</span>
        </Badge>
      {/if}
    </div>

    {#if !hasMultiCurrencies || currencyFilter !== "all"}
      <div class="flex items-center gap-3 font-mono text-[11px] text-muted-foreground">
        <span class="text-emerald-600 dark:text-emerald-400 font-semibold">
          ✓ {formatCurrencyUnits(totalBitsSold, i18n.current, unitDivisor, unitLabel)} ({t('income.soldCount', { count: soldCount })})
        </span>
        <span>·</span>
        <span class="text-amber-600 dark:text-amber-400 font-semibold">
          ⏳ {formatCurrencyUnits(totalBitsUnsold, i18n.current, unitDivisor, unitLabel)} ({t('income.unsoldCount', { count: unsoldCount })})
        </span>
      </div>
    {:else}
      <div class="flex items-center gap-3 font-mono text-[11px] text-muted-foreground">
        <span class="text-emerald-600 dark:text-emerald-400 font-semibold">
          ✓ {t('income.soldCount', { count: soldCount })}
        </span>
        <span>·</span>
        <span class="text-amber-600 dark:text-amber-400 font-semibold">
          ⏳ {t('income.unsoldCount', { count: unsoldCount })}
        </span>
      </div>
    {/if}
  </div>

  <div class="overflow-x-auto">
    <Table.Root class="min-w-[720px]">
      <Table.Header>
        <Table.Row class="bg-muted/40 hover:bg-muted/40">
          <Table.Head class="w-36 text-xs font-semibold">{t('income.thDate')}</Table.Head>
          <Table.Head class="text-xs font-semibold">{t('income.thSession')}</Table.Head>
          <Table.Head class="w-44 text-right text-xs font-semibold">
            {hasMultiCurrencies
              ? t('income.thCurrencyAmount', { currency: t('dialog.currencyLabel').toUpperCase() })
              : t('income.thCurrencyAmount', { currency: currencyName.toUpperCase() })}
          </Table.Head>
          <Table.Head class="w-36 text-right text-xs font-semibold">
            {t('income.thRateDynamic', { unit: rateUnitLabel })}
          </Table.Head>
          <Table.Head class="w-44 text-right text-xs font-semibold">{t('income.thAmount')}</Table.Head>
          <Table.Head class="text-right w-24 text-xs font-semibold">{t('income.thActions')}</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each paginatedIncome as inc}
          <Table.Row class="hover:bg-muted/20">
            <Table.Cell class="font-mono text-xs">{inc.date}</Table.Cell>
            <Table.Cell class="font-medium text-xs text-foreground">
              {inc.session_label || "-"}
              {#if inc.notes}
                <span class="text-muted-foreground text-[11px] block">{inc.notes}</span>
              {/if}
            </Table.Cell>
            <Table.Cell class="text-right font-mono font-semibold text-xs text-primary">
              <span>{formatCurrencyUnits(inc.bits, i18n.current, unitDivisor, unitLabel)}</span>
              {#if hasMultiCurrencies}
                <Badge
                  variant="outline"
                  class="ml-1.5 h-4.5 px-1.5 text-[10px] font-sans font-semibold bg-primary/10 text-primary border-primary/25"
                >
                  {inc.currency || currencyName}
                </Badge>
              {/if}
            </Table.Cell>
            <Table.Cell class="text-right font-mono text-xs text-muted-foreground">
              {#if inc.rate_per_million && inc.rate_per_million > 0}
                {formatIdr(inc.rate_per_million)}
              {:else}
                <Tooltip.Root>
                  <Tooltip.Trigger>
                    {#snippet child({ props })}
                      <button
                        {...props}
                        type="button"
                        class="inline-flex items-center gap-1 h-5 px-2 text-[10px] font-semibold bg-amber-500/10 hover:bg-amber-500/20 text-amber-600 dark:text-amber-400 border border-amber-500/30 rounded cursor-pointer transition-colors shadow-2xs"
                        onclick={() => onEditIncome(inc)}
                      >
                        <span>{t('income.unsold')}</span>
                        <span class="text-[9px] opacity-75">✎</span>
                      </button>
                    {/snippet}
                  </Tooltip.Trigger>
                  <Tooltip.Content side="top">
                    {t('income.quickSellTooltip')}
                  </Tooltip.Content>
                </Tooltip.Root>
              {/if}
            </Table.Cell>
            <Table.Cell class="text-right font-mono font-bold text-xs text-foreground">
              {#if inc.rate_per_million && inc.rate_per_million > 0}
                {formatIdr((inc.bits / unitDivisor) * inc.rate_per_million)}
              {:else}
                <span class="text-muted-foreground text-xs italic font-normal">—</span>
              {/if}
            </Table.Cell>
            <Table.Cell class="text-right">
              <div class="flex items-center justify-end gap-1">
                <Tooltip.Root>
                  <Tooltip.Trigger>
                    {#snippet child({ props })}
                      <Button
                        {...props}
                        variant="ghost"
                        size="icon"
                        class="h-7 w-7 text-muted-foreground hover:text-foreground rounded-md cursor-pointer"
                        onclick={() => onEditIncome(inc)}
                        aria-label="Edit income record"
                      >
                        <Pencil class="w-3.5 h-3.5" />
                      </Button>
                    {/snippet}
                  </Tooltip.Trigger>
                  <Tooltip.Content side="top">
                    {t('income.editTooltip')}
                  </Tooltip.Content>
                </Tooltip.Root>

                <Tooltip.Root>
                  <Tooltip.Trigger>
                    {#snippet child({ props })}
                      <Button
                        {...props}
                        variant="ghost"
                        size="icon"
                        class="h-7 w-7 text-muted-foreground hover:text-destructive rounded-md cursor-pointer"
                        onclick={() => onDeleteIncome(inc.id)}
                        aria-label="Delete income record"
                      >
                        <Trash2 class="w-3.5 h-3.5" />
                      </Button>
                    {/snippet}
                  </Tooltip.Trigger>
                  <Tooltip.Content side="top">
                    {t('income.deleteTooltip')}
                  </Tooltip.Content>
                </Tooltip.Root>
              </div>
            </Table.Cell>
          </Table.Row>
        {/each}
      </Table.Body>
    </Table.Root>
  </div>

  <div class="p-4 border-t border-border flex items-center justify-between text-xs text-muted-foreground flex-wrap gap-2">
    <div>
      {t('income.footerSummary', {
        displayed: filteredIncome.length,
        total: incomeList.length,
        sold: soldCount,
        unsold: unsoldCount,
      })}
    </div>
    <div class="font-mono font-semibold text-foreground">
      {t('income.total', { total: formatIdr(totalIncomeIdr) })}
    </div>
  </div>

  {#if totalItems > 0}
    <TablePagination
      bind:currentPage
      bind:pageSize
      {totalItems}
    />
  {/if}
{/if}
