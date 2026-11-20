<script lang="ts">
  /**
   * AccountsTable Component
   * Displays player & bot accounts, category (Active / Stock / Banned), live buff remaining pills, and licenses.
   * Uses semantic tokens from app.css for consistent, high-contrast readability.
   */
  import * as Table from "$lib/components/ui/table";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { RobotIcon as Bot, TrashIcon as Trash2 } from "phosphor-svelte";
  import CategoryDropdown from "./CategoryDropdown.svelte";
  import {
    calculateBuffTimeRemaining,
    calculateDaysLeft,
    isExpiringSoon,
    isExpired,
    toIdString,
  } from "$lib/formatters.js";
  import type {
    Account,
    AccountCategory,
    Buff,
    Subscription,
  } from "$lib/types.js";

  let {
    accounts = [],
    buffs = [],
    subscriptions = [],
    onManageAccount = () => {},
    onUpdateCategory = () => {},
    onDeleteAccount = () => {},
  }: {
    accounts: Account[];
    buffs: Buff[];
    subscriptions: Subscription[];
    onManageAccount: (acc: Account) => void;
    onUpdateCategory?: (id: any, category: AccountCategory) => void;
    onDeleteAccount: (id: any) => void;
  } = $props();

  // Category filter state
  let selectedCategoryFilter = $state<"all" | AccountCategory>("all");

  let activeCount = $derived(
    accounts.filter((a) => (a.category || "active") === "active").length,
  );
  let stockCount = $derived(
    accounts.filter((a) => a.category === "stock").length,
  );
  let bannedCount = $derived(
    accounts.filter((a) => a.category === "banned").length,
  );

  let displayedAccounts = $derived(
    selectedCategoryFilter === "all"
      ? accounts
      : accounts.filter(
          (a) => (a.category || "active") === selectedCategoryFilter,
        ),
  );

  function getBuffsForAccount(acc: Account): Buff[] {
    const accIdStr = toIdString(acc.id).replace(/^account:/, "");
    return buffs.filter((b) => {
      const bAid = toIdString(b.account_id).replace(/^account:/, "");
      return bAid === accIdStr;
    });
  }

  function getSubForAccount(acc: Account): Subscription | undefined {
    const accIdStr = toIdString(acc.id).replace(/^account:/, "");
    return subscriptions.find((s) => {
      const sAid = toIdString(s.account_id).replace(/^account:/, "");
      return sAid === accIdStr;
    });
  }
</script>

{#if accounts.length === 0}
  <div class="text-center py-12 text-muted-foreground space-y-2">
    <Bot class="w-8 h-8 mx-auto text-muted-foreground/30" />
    <p class="text-sm">No accounts found. Click "+ Add Entry" to add one.</p>
  </div>
{:else}
  <!-- Category Filter Pills Bar (shadcn-svelte Button and Badge) -->
  <div
    class="px-4 py-2.5 bg-muted/20 border-b border-border flex items-center gap-1.5 overflow-x-auto text-xs"
  >
    <span
      class="text-muted-foreground font-medium text-[11px] uppercase tracking-wider mr-1"
      >Filter:</span
    >
    <Button
      size="xs"
      variant={selectedCategoryFilter === "all" ? "default" : "outline"}
      class="cursor-pointer gap-1"
      onclick={() => (selectedCategoryFilter = "all")}
    >
      <span>All</span>
      <Badge variant="secondary" class="h-4 px-1 text-[10px] font-mono leading-none">
        {accounts.length}
      </Badge>
    </Button>
    <Button
      size="xs"
      variant={selectedCategoryFilter === "active" ? "default" : "outline"}
      class={`cursor-pointer gap-1 ${
        selectedCategoryFilter === "active"
          ? "bg-emerald-600 hover:bg-emerald-700 text-white border-transparent"
          : "hover:bg-emerald-500/10 hover:text-emerald-600 hover:border-emerald-500/30"
      }`}
      onclick={() => (selectedCategoryFilter = "active")}
    >
      <span class="w-1.5 h-1.5 rounded-full bg-emerald-500"></span>
      <span>Active</span>
      <Badge variant="secondary" class="h-4 px-1 text-[10px] font-mono leading-none">
        {activeCount}
      </Badge>
    </Button>
    <Button
      size="xs"
      variant={selectedCategoryFilter === "stock" ? "default" : "outline"}
      class={`cursor-pointer gap-1 ${
        selectedCategoryFilter === "stock"
          ? "bg-amber-600 hover:bg-amber-700 text-white border-transparent"
          : "hover:bg-amber-500/10 hover:text-amber-600 hover:border-amber-500/30"
      }`}
      onclick={() => (selectedCategoryFilter = "stock")}
    >
      <span class="w-1.5 h-1.5 rounded-full bg-amber-500"></span>
      <span>Stock</span>
      <Badge variant="secondary" class="h-4 px-1 text-[10px] font-mono leading-none">
        {stockCount}
      </Badge>
    </Button>
    <Button
      size="xs"
      variant={selectedCategoryFilter === "banned" ? "destructive" : "outline"}
      class={`cursor-pointer gap-1 ${
        selectedCategoryFilter === "banned"
          ? ""
          : "hover:bg-destructive/10 hover:text-destructive hover:border-destructive/30"
      }`}
      onclick={() => (selectedCategoryFilter = "banned")}
    >
      <span class="w-1.5 h-1.5 rounded-full bg-destructive"></span>
      <span>Banned</span>
      <Badge variant="secondary" class="h-4 px-1 text-[10px] font-mono leading-none">
        {bannedCount}
      </Badge>
    </Button>
  </div>

  <div class="overflow-x-auto">
    <Table.Root>
      <Table.Header>
        <Table.Row class="bg-muted/40 hover:bg-muted/40">
          <Table.Head class="w-64 text-xs font-semibold"
            >ACCOUNT / BOT</Table.Head
          >
          <Table.Head class="w-32 text-xs font-semibold">CATEGORY</Table.Head>
          <Table.Head class="text-xs font-semibold"
            >ACTIVE BUFFS & REMAINING</Table.Head
          >
          <Table.Head class="w-56 text-xs font-semibold"
            >SUBSCRIPTION / LICENSE</Table.Head
          >
          <Table.Head class="text-right w-24 text-xs font-semibold"
            >ACTIONS</Table.Head
          >
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each displayedAccounts as acc}
          {@const accBuffs = getBuffsForAccount(acc)}
          {@const accSub = getSubForAccount(acc)}
          {@const cat = acc.category || "active"}
          <Table.Row class="hover:bg-muted/20">
            <!-- Cell 1: Account / Bot -->
            <Table.Cell>
              <div class="space-y-0.5">
                <div
                  class="font-semibold text-sm text-foreground flex items-center gap-1.5"
                >
                  {acc.name}
                </div>
                <div class="text-xs text-muted-foreground">
                  {acc.notes || "Secondary · Lv. 92 (Asia/Jakarta)"}
                </div>
              </div>
            </Table.Cell>

            <!-- Cell 2: Category Selector / Badge -->
            <Table.Cell>
              <CategoryDropdown
                value={cat}
                onValueChange={(newCat) => onUpdateCategory(acc.id, newCat)}
              />
            </Table.Cell>

            <!-- Cell 3: Active Buffs & Remaining (Consistent semantic badges) -->
            <Table.Cell>
              <div class="flex flex-wrap items-center gap-1.5 py-1">
                {#if accBuffs.length === 0}
                  <Badge
                    variant="outline"
                    class="text-xs text-muted-foreground font-normal bg-muted border-border"
                  >
                    No active buffs
                  </Badge>
                {:else}
                  {#each accBuffs as buff}
                    {@const exp = isExpired(buff.expires_at)}
                    {@const soon = isExpiringSoon(buff.expires_at)}
                    <Badge
                      variant="outline"
                      class={`text-[11px] font-medium gap-1 rounded-md ${
                        exp
                          ? "bg-destructive/10 text-destructive border-destructive/20"
                          : soon
                            ? "bg-amber-500/10 text-amber-600 dark:text-amber-400 border-amber-500/20"
                            : "bg-primary/10 text-primary border-primary/20"
                      }`}
                    >
                      {buff.name} · {calculateBuffTimeRemaining(buff.expires_at)}
                    </Badge>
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
                  class="h-7 px-2.5 text-xs text-primary border-border rounded-md font-medium cursor-pointer hover:bg-primary/10"
                  onclick={() => onManageAccount(acc)}
                >
                  Manage
                </Button>
                <Button
                  variant="ghost"
                  size="icon"
                  class="h-7 w-7 text-muted-foreground hover:text-destructive rounded-md cursor-pointer"
                  onclick={() => onDeleteAccount(acc.id)}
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

  <div
    class="p-4 border-t border-border flex items-center justify-between text-xs text-muted-foreground"
  >
    <div>
      Showing {displayedAccounts.length} of {accounts.length} accounts ·
      <span class="text-emerald-600 dark:text-emerald-400 font-medium"
        >{activeCount} active</span
      >
      ·
      <span class="text-amber-600 dark:text-amber-400 font-medium"
        >{stockCount} stock</span
      >
      ·
      <span class="text-destructive font-medium">{bannedCount} banned</span>
    </div>
    <div class="text-primary font-medium">
      SurrealDB synced: all buff countdowns live
    </div>
  </div>
{/if}
