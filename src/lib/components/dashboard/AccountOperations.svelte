<script lang="ts">
  /**
   * AccountOperations Component
   * Detail view for bot operations: Buff Timers, auto-renewals, countdowns, and software licenses.
   * Completely utilizes app.css semantic tokens for clean, high-contrast aesthetics.
   */
  import * as Card from "$lib/components/ui/card";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Badge } from "$lib/components/ui/badge";
  import {
    ArrowLeftIcon as ArrowLeft,
    SparkleIcon as Sparkles,
    LightningIcon as Lightning,
    CalendarCheckIcon as CalendarClock,
    TrashIcon as Trash2,
  } from "phosphor-svelte";
  import {
    formatIdr,
    calculateDaysLeft,
    calculateBuffTimeRemaining,
    isExpiringSoon,
    isExpired,
    getBuffProgress,
    getTodayDateStr,
  } from "$lib/formatters.js";
  import type { Account, Buff, Subscription } from "$lib/types.js";

  let {
    account,
    buffs = [],
    subscription = undefined,
    onBack = () => {},
    onCreateBuff = () => {},
    onDeleteBuff = () => {},
    onCreateSubscription = () => {},
  }: {
    account: Account;
    buffs: Buff[];
    subscription?: Subscription;
    onBack: () => void;
    onCreateBuff: (buffInput: {
      name: string;
      period: string;
      customExpiry: string;
      cost: number;
    }) => void;
    onDeleteBuff: (id: any) => void;
    onCreateSubscription: (subInput: {
      name: string;
      startDate: string;
      endDate: string;
      cost: number;
    }) => void;
  } = $props();

  // Local form states
  let newBuffName = $state("EXP Drop Buff");
  let newBuffPeriod = $state("weekly");
  let newBuffCustomExpiry = $state(getTodayDateStr());
  let newBuffCost = $state(0);

  let newSubName = $state("VIP Bot License");
  let newSubStartDate = $state(getTodayDateStr());
  let newSubEndDate = $state(getTodayDateStr());
  let newSubCost = $state(150000);

  function handleBuffSubmit() {
    onCreateBuff({
      name: newBuffName,
      period: newBuffPeriod,
      customExpiry: newBuffCustomExpiry,
      cost: newBuffCost,
    });
  }

  function handleSubSubmit() {
    onCreateSubscription({
      name: newSubName,
      startDate: newSubStartDate,
      endDate: newSubEndDate,
      cost: newSubCost,
    });
  }
</script>

<div class="space-y-6 animate-in fade-in duration-200">
  <!-- Back Navigation & Title -->
  <div class="flex flex-col sm:flex-row items-start sm:items-center justify-between gap-4">
    <div class="flex items-center gap-3">
      <Button
        variant="outline"
        size="sm"
        class="rounded-lg gap-1.5 text-primary border-border bg-card shadow-xs cursor-pointer hover:bg-primary/10"
        onclick={onBack}
      >
        <ArrowLeft class="w-4 h-4" />
        <span>Back to Dashboard</span>
      </Button>
      <h2 class="text-xl sm:text-2xl font-bold tracking-tight text-foreground">
        Account Operations & Buff Manager — <span class="text-primary">{account.name}</span>
      </h2>
    </div>
  </div>

  <!-- 3 Overview Cards -->
  <div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
    <Card.Root class="shadow-xs border-border bg-card">
      <Card.Header class="pb-2">
        <Card.Description class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Active Buffs</Card.Description>
        <Card.Title class="text-xl font-bold text-primary">
          {buffs.filter((b) => !isExpired(b.expires_at)).length} Active
          <span class="text-xs text-muted-foreground font-normal">
            ({buffs.filter((b) => isExpired(b.expires_at)).length} Expired)
          </span>
        </Card.Title>
      </Card.Header>
      <Card.Content>
        <p class="text-xs text-muted-foreground">Automated buff rotation active</p>
      </Card.Content>
    </Card.Root>

    <Card.Root class="shadow-xs border-border bg-card">
      <Card.Header class="pb-2">
        <Card.Description class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Bot Uptime</Card.Description>
        <Card.Title class="text-xl font-bold text-foreground">
          {account.active ? "14d 6h online" : "Offline"}
        </Card.Title>
      </Card.Header>
      <Card.Content>
        <p class="text-xs text-muted-foreground">
          {account.active ? "Synced: just now" : "Standby mule"}
        </p>
      </Card.Content>
    </Card.Root>

    <Card.Root class="shadow-xs border-border bg-card">
      <Card.Header class="pb-2">
        <Card.Description class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Active License</Card.Description>
        <Card.Title class="text-xl font-bold text-foreground">
          {subscription ? subscription.name : "Free Tier"}
        </Card.Title>
      </Card.Header>
      <Card.Content>
        <p class="text-xs text-muted-foreground">
          {subscription
            ? `${calculateDaysLeft(subscription.end_date)} days remaining`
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
            Active Buffs & Renewals for {account.name}
          </Card.Title>
          <Card.Description>
            Real-time countdown and rotation tracking synced with local SurrealDB
          </Card.Description>
        </Card.Header>
        <Card.Content class="space-y-3">
          {#if buffs.length === 0}
            <div class="p-8 text-center border border-dashed border-border rounded-xl text-xs text-muted-foreground space-y-2">
              <Sparkles class="w-8 h-8 mx-auto text-muted-foreground/30" />
              <p>No buffs assigned to this bot yet. Use the controls form to start a buff.</p>
            </div>
          {:else}
            {#each buffs as buff}
              {@const expired = isExpired(buff.expires_at)}
              {@const soon = isExpiringSoon(buff.expires_at)}
              {@const prog = getBuffProgress(buff.started_at, buff.expires_at)}
              <div class="p-3.5 rounded-xl border border-border bg-muted/40 space-y-2.5">
                <div class="flex items-center justify-between">
                  <div class="font-semibold text-sm text-foreground flex items-center gap-2">
                    <span>{buff.name}</span>
                    <span class="text-xs font-normal text-muted-foreground font-mono">({buff.period})</span>
                  </div>
                  <div class="flex items-center gap-2">
                    <Badge
                      variant="outline"
                      class={expired
                        ? "bg-destructive/10 text-destructive border-destructive/20"
                        : soon
                          ? "bg-amber-500/10 text-amber-600 dark:text-amber-400 border-amber-500/20"
                          : "bg-primary/10 text-primary border-primary/20"}
                    >
                      {calculateBuffTimeRemaining(buff.expires_at)}
                    </Badge>
                    <Button
                      variant="ghost"
                      size="icon"
                      class="h-7 w-7 text-muted-foreground hover:text-destructive cursor-pointer"
                      onclick={() => onDeleteBuff(buff.id)}
                    >
                      <Trash2 class="w-3.5 h-3.5" />
                    </Button>
                  </div>
                </div>

                <!-- Progress Bar -->
                <div class="w-full bg-muted rounded-full h-2 overflow-hidden border border-border/40">
                  <div
                    class={`h-2 rounded-full transition-all ${
                      expired ? "bg-destructive w-full" : soon ? "bg-amber-500" : "bg-primary"
                    }`}
                    style={`width: ${expired ? 100 : prog}%;`}
                  ></div>
                </div>

                <div class="flex items-center justify-between text-xs text-muted-foreground">
                  <span>Cost: {buff.cost_idr ? formatIdr(buff.cost_idr) : "In-Game / Free"}</span>
                  <span class="text-primary font-medium">Auto-Renew: ON</span>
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
          <Card.Description>Assign booster or package to {account.name}</Card.Description>
        </Card.Header>
        <Card.Content class="space-y-4">
          <div class="space-y-1.5">
            <Label>Target Account</Label>
            <Input value={account.name} disabled class="bg-muted/50 cursor-not-allowed" />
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
                class="w-full bg-background border border-input rounded-md h-9 px-3 text-xs text-foreground focus:outline-none focus:ring-2 focus:ring-ring"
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

          <Button class="w-full gap-2 rounded-xl h-10 font-semibold cursor-pointer" onclick={handleBuffSubmit}>
            <Lightning class="w-4 h-4" />
            Apply & Sync Buff to {account.name}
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

          <Button variant="secondary" class="w-full gap-2 rounded-xl cursor-pointer" onclick={handleSubSubmit}>
            <CalendarClock class="w-4 h-4" />
            Save License Renewal
          </Button>
        </Card.Content>
      </Card.Root>
    </div>
  </div>
</div>
