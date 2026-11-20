<script lang="ts">
  /**
   * AccountsTable Component
   * Displays player & bot accounts, live buff remaining pills, and licenses.
   * Uses semantic tokens from app.css for consistent, high-contrast readability.
   */
  import * as Table from "$lib/components/ui/table";
  import { Button } from "$lib/components/ui/button";
  import { RobotIcon as Bot, TrashIcon as Trash2 } from "phosphor-svelte";
  import {
    calculateBuffTimeRemaining,
    calculateDaysLeft,
    isExpiringSoon,
    isExpired,
  } from "$lib/formatters.js";
  import type { Account, Buff, Subscription } from "$lib/types.js";

  let {
    accounts = [],
    buffs = [],
    subscriptions = [],
    onManageAccount = () => {},
    onDeleteAccount = () => {},
  }: {
    accounts: Account[];
    buffs: Buff[];
    subscriptions: Subscription[];
    onManageAccount: (acc: Account) => void;
    onDeleteAccount: (id: any) => void;
  } = $props();

  function getBuffsForAccount(acc: Account): Buff[] {
    const accIdStr = String(acc.id?.id?.String || acc.id?.id || acc.id);
    return buffs.filter((b) => {
      const bAid = String(b.account_id);
      return (
        bAid === accIdStr ||
        bAid === `account:${accIdStr}` ||
        accIdStr === `account:${bAid}`
      );
    });
  }

  function getSubForAccount(acc: Account): Subscription | undefined {
    const accIdStr = String(acc.id?.id?.String || acc.id?.id || acc.id);
    return subscriptions.find((s) => {
      const sAid = String(s.account_id);
      return (
        sAid === accIdStr ||
        sAid === `account:${sAid}` ||
        accIdStr === `account:${sAid}`
      );
    });
  }
</script>

{#if accounts.length === 0}
  <div class="text-center py-12 text-muted-foreground space-y-2">
    <Bot class="w-8 h-8 mx-auto text-muted-foreground/30" />
    <p class="text-sm">No accounts found. Click "+ Add Entry" to add one.</p>
  </div>
{:else}
  <div class="overflow-x-auto">
    <Table.Root>
      <Table.Header>
        <Table.Row class="bg-muted/40 hover:bg-muted/40">
          <Table.Head class="w-72 text-xs font-semibold">ACCOUNT / BOT</Table.Head>
          <Table.Head class="text-xs font-semibold">ACTIVE BUFFS & REMAINING</Table.Head>
          <Table.Head class="w-64 text-xs font-semibold">SUBSCRIPTION / LICENSE</Table.Head>
          <Table.Head class="text-right w-24 text-xs font-semibold">ACTIONS</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each accounts as acc}
          {@const accBuffs = getBuffsForAccount(acc)}
          {@const accSub = getSubForAccount(acc)}
          <Table.Row class="hover:bg-muted/20">
            <!-- Cell 1: Account / Bot -->
            <Table.Cell>
              <div class="space-y-0.5">
                <div class="font-semibold text-sm text-foreground flex items-center gap-1.5">
                  {acc.name}
                  {#if acc.active}
                    <span
                      class="w-2 h-2 rounded-full bg-primary inline-block"
                      title="Active"
                    ></span>
                  {/if}
                </div>
                <div class="text-xs text-muted-foreground">
                  {acc.notes || "Secondary · Lv. 92 (Asia/Jakarta)"}
                </div>
              </div>
            </Table.Cell>

            <!-- Cell 2: Active Buffs & Remaining (Consistent semantic badges) -->
            <Table.Cell>
              <div class="flex flex-wrap items-center gap-1.5 py-1">
                {#if accBuffs.length === 0}
                  <span class="text-xs text-muted-foreground px-2 py-0.5 rounded bg-muted border border-border">
                    No active buffs
                  </span>
                {:else}
                  {#each accBuffs as buff}
                    {@const exp = isExpired(buff.expires_at)}
                    {@const soon = isExpiringSoon(buff.expires_at)}
                    <span
                      class={`text-[11px] font-medium px-2 py-0.5 rounded-md inline-flex items-center gap-1 border ${
                        exp
                          ? "bg-destructive/10 text-destructive border-destructive/20"
                          : soon
                            ? "bg-amber-500/10 text-amber-600 dark:text-amber-400 border-amber-500/20"
                            : "bg-primary/10 text-primary border-primary/20"
                      }`}
                    >
                      {buff.name} · {calculateBuffTimeRemaining(buff.expires_at)}
                    </span>
                  {/each}
                {/if}
              </div>
            </Table.Cell>

            <!-- Cell 3: Subscription / License -->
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

            <!-- Cell 4: Actions -->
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

  <div class="p-4 border-t border-border flex items-center justify-between text-xs text-muted-foreground">
    <div>
      Showing {accounts.length} accounts ·
      {accounts.filter((a) => a.active).length} active bots online
    </div>
    <div class="text-primary font-medium">
      SurrealDB synced: all buff countdowns live
    </div>
  </div>
{/if}
