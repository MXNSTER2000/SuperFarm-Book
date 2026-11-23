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
  import { formatIdr, formatBits } from "$lib/formatters.js";
  import { i18n, t } from "$lib/i18n/index.svelte.js";
  import type { BitFarmSummary } from "$lib/types.js";

  let {
    summary,
    incomeCount = 0,
    expensesCount = 0,
  }: {
    summary: BitFarmSummary;
    incomeCount?: number;
    expensesCount?: number;
  } = $props();
</script>

<div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-3.5 sm:gap-4">
  <!-- 1. Total Bits Farmed -->
  <Card.Root class="shadow-xs border-border bg-card">
    <Card.Header class="pb-2">
      <div class="flex justify-between items-center">
        <Tooltip.Root>
          <Tooltip.Trigger>
            {#snippet child({ props })}
              <div {...props} class="cursor-help">
                <Card.Description class="text-xs font-semibold uppercase tracking-wider text-muted-foreground hover:text-foreground transition-colors">
                  {t('kpi.bitsFarmed')}
                </Card.Description>
              </div>
            {/snippet}
          </Tooltip.Trigger>
          <Tooltip.Content side="top" class="max-w-xs text-xs">
            {t('kpi.bitsFarmedTooltip')}
          </Tooltip.Content>
        </Tooltip.Root>
        <div class="p-1.5 rounded-lg bg-primary/10 text-primary">
          <Coins class="w-4 h-4" />
        </div>
      </div>
      <Card.Title class="text-2xl font-bold font-mono tracking-tight text-foreground">
        {formatBits(summary.total_bits, i18n.current)}
      </Card.Title>
    </Card.Header>
    <Card.Content class="space-y-1.5">
      <div class="flex items-center gap-1.5 flex-wrap">
        <span class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[11px] font-semibold bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border border-emerald-500/20 font-mono">
          ✓ {t('kpi.soldPill', { bits: formatBits(summary.total_bits_sold || 0, i18n.current) })}
        </span>
        <Tooltip.Root>
          <Tooltip.Trigger>
            {#snippet child({ props })}
              <span
                {...props}
                class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[11px] font-semibold bg-amber-500/10 text-amber-600 dark:text-amber-400 border border-amber-500/20 font-mono cursor-help"
              >
                ⏳ {t('kpi.unsoldPill', { bits: formatBits(summary.total_bits_unsold || 0, i18n.current) })}
              </span>
            {/snippet}
          </Tooltip.Trigger>
          <Tooltip.Content side="bottom" class="text-xs">
            {t('kpi.unsoldEstimateTooltip', {
              unsold: formatBits(summary.total_bits_unsold || 0, i18n.current),
              val: formatIdr(((summary.total_bits_unsold || 0) / 1_000_000) * summary.last_used_rate),
              rate: formatIdr(summary.last_used_rate)
            })}
          </Tooltip.Content>
        </Tooltip.Root>
      </div>

      <Tooltip.Root>
        <Tooltip.Trigger>
          {#snippet child({ props })}
            <p {...props} class="text-xs text-muted-foreground font-medium cursor-help">
              {t('kpi.rate')} <span class="text-foreground font-semibold">{formatIdr(summary.last_used_rate)}/1M</span>
            </p>
          {/snippet}
        </Tooltip.Trigger>
        <Tooltip.Content side="bottom" class="text-xs">
          {t('kpi.rateTooltip', { rate: formatIdr(summary.last_used_rate) })}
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
            {t('kpi.totalIncomeTooltip')}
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
