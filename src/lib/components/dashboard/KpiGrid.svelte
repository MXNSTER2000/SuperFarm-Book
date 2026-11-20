<script lang="ts">
  /**
   * KpiGrid Component
   * 4-Card Overview KPI row (Bits Farmed, Total Income, Total Expenses, Net Profit).
   * Fully uses app.css semantic tokens.
   */
  import * as Card from "$lib/components/ui/card";
  import {
    CoinsIcon as Coins,
    TrendUpIcon as TrendingUp,
    TrendDownIcon as TrendingDown,
    WalletIcon as Wallet,
  } from "phosphor-svelte";
  import { formatIdr, formatBits } from "$lib/formatters.js";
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

<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
  <!-- 1. Total Bits Farmed -->
  <Card.Root class="shadow-xs border-border bg-card">
    <Card.Header class="pb-2">
      <div class="flex justify-between items-center">
        <Card.Description class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">
          Bits Farmed
        </Card.Description>
        <div class="p-1.5 rounded-lg bg-primary/10 text-primary">
          <Coins class="w-4 h-4" />
        </div>
      </div>
      <Card.Title class="text-2xl font-bold font-mono tracking-tight text-foreground">
        {formatBits(summary.total_bits)}
      </Card.Title>
    </Card.Header>
    <Card.Content>
      <p class="text-xs text-muted-foreground font-medium">
        Rate: <span class="text-foreground font-semibold">{formatIdr(summary.last_used_rate)}/1M</span>
      </p>
    </Card.Content>
  </Card.Root>

  <!-- 2. Total Income -->
  <Card.Root class="shadow-xs border-border bg-card">
    <Card.Header class="pb-2">
      <div class="flex justify-between items-center">
        <Card.Description class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">
          Total Income
        </Card.Description>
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
        <span class="text-foreground font-semibold">{incomeCount}</span> sales recorded
      </p>
    </Card.Content>
  </Card.Root>

  <!-- 3. Total Expenses -->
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
      <p class="text-xs text-muted-foreground font-medium">
        <span class="text-destructive font-semibold">{expensesCount}</span> expenses recorded
      </p>
    </Card.Content>
  </Card.Root>

  <!-- 4. Net Profit -->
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
      <p class="text-xs text-muted-foreground font-medium">
        Income minus operational costs
      </p>
    </Card.Content>
  </Card.Root>
</div>
