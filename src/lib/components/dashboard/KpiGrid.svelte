<script lang="ts">
  /**
   * KpiGrid Component
   * 4-Card Overview KPI row (Bits Farmed, Total Income, Total Expenses, Net Profit).
   * Fully uses app.css semantic tokens and reactive i18n translations.
   */
  import * as Card from "$lib/components/ui/card";
  import * as Tooltip from "$lib/components/ui/tooltip/index.js";
  import {
    CoinsIcon as Coins,
    TrendUpIcon as TrendingUp,
    TrendDownIcon as TrendingDown,
    WalletIcon as Wallet,
  } from "phosphor-svelte";
  import { formatIdr, formatCurrencyUnits } from "$lib/formatters.js";
  import { i18n, t } from "$lib/i18n/index.svelte.js";
  import type { BitFarmSummary, GameOption } from "$lib/types.js";

  let {
    summary,
    activeGame,
    incomeCount = 0,
    expensesCount = 0,
  }: {
    summary: BitFarmSummary;
    activeGame: GameOption;
    incomeCount?: number;
    expensesCount?: number;
  } = $props();

  let currencyName = $derived(activeGame.currency_name || "Bits");
  let unitDivisor = $derived(
    activeGame.unit_divisor && activeGame.unit_divisor > 0
      ? activeGame.unit_divisor
      : 1_000_000,
  );
  let unitLabel = $derived(activeGame.unit_label ?? "M");
  let rateUnitLabel = $derived(activeGame.rate_unit_label || "1M");
  let currencyTotals = $derived(summary.currency_totals ?? []);
  let hasMultiCurrencyData = $derived(currencyTotals.length > 1);
</script>

<div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-3.5 sm:gap-4">
  <!-- 1. Total Currency Farmed -->
  <Card.Root class="shadow-xs border-border bg-card">
    <Card.Header class="pb-2">
      <div class="flex justify-between items-center">
        <Tooltip.Root>
          <Tooltip.Trigger>
            {#snippet child({ props })}
              <div {...props} class="cursor-help">
                <Card.Description class="text-xs font-semibold uppercase tracking-wider text-muted-foreground hover:text-foreground transition-colors">
                  {hasMultiCurrencyData
                    ? t('kpi.multiCurrencyTitle')
                    : t('kpi.currencyFarmed', { currency: currencyName })}
                </Card.Description>
              </div>
            {/snippet}
          </Tooltip.Trigger>
          <Tooltip.Content side="top" class="max-w-xs text-xs">
            {hasMultiCurrencyData
              ? t('kpi.multiCurrencyTooltip', { currencies: currencyTotals.map((c) => c.currency).join(', ') })
              : t('kpi.currencyFarmedTooltip', { currency: currencyName })}
          </Tooltip.Content>
        </Tooltip.Root>
        <div class="p-1.5 rounded-lg bg-primary/10 text-primary">
          <Coins class="w-4 h-4" />
        </div>
      </div>

      {#if hasMultiCurrencyData}
        <div class="space-y-1 pt-0.5">
          {#each currencyTotals as item (item.currency)}
            <div class="flex items-center justify-between text-xs font-mono">
              <span class="font-sans font-semibold text-foreground">{item.currency}</span>
              <div class="flex items-center gap-1.5">
                <span class="font-bold text-foreground">
                  {formatCurrencyUnits(item.total, i18n.current, unitDivisor, unitLabel)}
                </span>
                {#if item.unsold > 0}
                  <span class="text-[10px] px-1 py-0.2 rounded bg-amber-500/10 text-amber-600 dark:text-amber-400 border border-amber-500/20">
                    ⏳ {formatCurrencyUnits(item.unsold, i18n.current, unitDivisor, unitLabel)}
                  </span>
                {/if}
              </div>
            </div>
          {/each}
        </div>
      {:else}
        <Card.Title class="text-2xl font-bold font-mono tracking-tight text-foreground">
          {formatCurrencyUnits(summary.total_bits, i18n.current, unitDivisor, unitLabel)}
        </Card.Title>
      {/if}
    </Card.Header>
    <Card.Content class="space-y-1.5">
      {#if !hasMultiCurrencyData}
        <div class="flex items-center gap-1.5 flex-wrap">
          <span class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[11px] font-semibold bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border border-emerald-500/20 font-mono">
            ✓ {t('kpi.soldPill', { bits: formatCurrencyUnits(summary.total_bits_sold || 0, i18n.current, unitDivisor, unitLabel) })}
          </span>
          <Tooltip.Root>
            <Tooltip.Trigger>
              {#snippet child({ props })}
                <span
                  {...props}
                  class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[11px] font-semibold bg-amber-500/10 text-amber-600 dark:text-amber-400 border border-amber-500/20 font-mono cursor-help"
                >
                  ⏳ {t('kpi.unsoldPill', { bits: formatCurrencyUnits(summary.total_bits_unsold || 0, i18n.current, unitDivisor, unitLabel) })}
                </span>
              {/snippet}
            </Tooltip.Trigger>
            <Tooltip.Content side="bottom" class="text-xs">
              {t('kpi.unsoldEstimateTooltip', {
                unsold: formatCurrencyUnits(summary.total_bits_unsold || 0, i18n.current, unitDivisor, unitLabel),
                val: formatIdr(((summary.total_bits_unsold || 0) / unitDivisor) * summary.last_used_rate),
                rate: formatIdr(summary.last_used_rate)
              })}
            </Tooltip.Content>
          </Tooltip.Root>
        </div>
      {/if}

      <Tooltip.Root>
        <Tooltip.Trigger>
          {#snippet child({ props })}
            <p {...props} class="text-xs text-muted-foreground font-medium cursor-help">
              {t('kpi.rate')} <span class="text-foreground font-semibold">{formatIdr(summary.last_used_rate)}/{rateUnitLabel}</span>
            </p>
          {/snippet}
        </Tooltip.Trigger>
        <Tooltip.Content side="bottom" class="text-xs">
          {t('kpi.rateTooltipDynamic', {
            unit: rateUnitLabel,
            currency: hasMultiCurrencyData
              ? currencyTotals.map((c) => c.currency).join(' / ')
              : (currencyTotals[0]?.currency || currencyName),
            rate: formatIdr(summary.last_used_rate),
          })}
        </Tooltip.Content>
      </Tooltip.Root>
    </Card.Content>
  </Card.Root>

  <!-- 2. Total Income -->
  <Card.Root class="shadow-xs border-border bg-card">
    <Card.Header class="pb-2">
      <div class="flex justify-between items-center">
        <Tooltip.Root>
          <Tooltip.Trigger>
            {#snippet child({ props })}
              <div {...props} class="cursor-help">
                <Card.Description class="text-xs font-semibold uppercase tracking-wider text-muted-foreground hover:text-foreground transition-colors">
                  {t('kpi.totalIncome')}
                </Card.Description>
              </div>
            {/snippet}
          </Tooltip.Trigger>
          <Tooltip.Content side="top" class="max-w-xs text-xs">
            {t('kpi.totalIncomeTooltipDynamic', {
              currency: hasMultiCurrencyData
                ? currencyTotals.map((c) => c.currency).join(', ')
                : currencyName,
            })}
          </Tooltip.Content>
        </Tooltip.Root>
        <div class="p-1.5 rounded-lg bg-primary/10 text-primary">
          <TrendingUp class="w-4 h-4" />
        </div>
      </div>
      <Card.Title class="text-2xl font-bold font-mono tracking-tight text-foreground">
        {formatIdr(summary.total_income_idr)}
      </Card.Title>
    </Card.Header>
    <Card.Content>
      <p class="text-xs text-muted-foreground font-medium">
        {t('kpi.salesCount', { count: incomeCount })}
      </p>
    </Card.Content>
  </Card.Root>

  <!-- 3. Total Expenses -->
  <Card.Root class="shadow-xs border-border bg-card">
    <Card.Header class="pb-2">
      <div class="flex justify-between items-center">
        <Tooltip.Root>
          <Tooltip.Trigger>
            {#snippet child({ props })}
              <div {...props} class="cursor-help">
                <Card.Description class="text-xs font-semibold uppercase tracking-wider text-muted-foreground hover:text-foreground transition-colors">
                  {t('kpi.totalExpenses')}
                </Card.Description>
              </div>
            {/snippet}
          </Tooltip.Trigger>
          <Tooltip.Content side="top" class="max-w-xs text-xs">
            {t('kpi.totalExpensesTooltip')}
          </Tooltip.Content>
        </Tooltip.Root>
        <div class="p-1.5 rounded-lg bg-destructive/10 text-destructive">
          <TrendingDown class="w-4 h-4" />
        </div>
      </div>
      <Card.Title class="text-2xl font-bold font-mono tracking-tight text-destructive">
        {formatIdr(summary.total_expenses_idr)}
      </Card.Title>
    </Card.Header>
    <Card.Content>
      <p class="text-xs text-muted-foreground font-medium">
        {t('kpi.expensesCount', { count: expensesCount })}
      </p>
    </Card.Content>
  </Card.Root>

  <!-- 4. Net Profit -->
  <Card.Root class="shadow-xs border-border bg-card">
    <Card.Header class="pb-2">
      <div class="flex justify-between items-center">
        <Tooltip.Root>
          <Tooltip.Trigger>
            {#snippet child({ props })}
              <div {...props} class="cursor-help">
                <Card.Description class="text-xs font-semibold uppercase tracking-wider text-muted-foreground hover:text-foreground transition-colors">
                  {t('kpi.netProfit')}
                </Card.Description>
              </div>
            {/snippet}
          </Tooltip.Trigger>
          <Tooltip.Content side="top" class="max-w-xs text-xs">
            {t('kpi.netProfitTooltip', {
              income: formatIdr(summary.total_income_idr),
              expense: formatIdr(summary.total_expenses_idr),
            })}
          </Tooltip.Content>
        </Tooltip.Root>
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
      <p class="text-xs text-muted-foreground font-medium">
        {t('kpi.netProfitSub')}
      </p>
    </Card.Content>
  </Card.Root>
</div>
