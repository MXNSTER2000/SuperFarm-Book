<script lang="ts">
  /**
   * IncomeTable Component
   * Displays history of bits farmed and sold in Indonesian Rupiah.
   * Uses semantic tokens from app.css.
   */
  import * as Table from "$lib/components/ui/table";
  import * as Tooltip from "$lib/components/ui/tooltip/index.js";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { CoinsIcon as Coins, TrashIcon as Trash2, PencilSimpleIcon as Pencil } from "phosphor-svelte";
  import { formatIdr, formatBits } from "$lib/formatters.js";
  import type { Income, RecordIdLike } from "$lib/types.js";

  let {
    incomeList = [],
    totalIncomeIdr = 0,
    onEditIncome = () => {},
    onDeleteIncome = () => {},
  }: {
    incomeList: Income[];
    totalIncomeIdr: number;
    onEditIncome?: (inc: Income) => void;
    onDeleteIncome: (id: RecordIdLike) => void;
  } = $props();
</script>

{#if incomeList.length === 0}
  <div class="text-center py-12 text-muted-foreground space-y-2">
    <Coins class="w-8 h-8 mx-auto text-muted-foreground/30" />
    <p class="text-sm">No sales records logged yet. Click "+ Add Entry" to record income.</p>
  </div>
{:else}
  <div class="overflow-x-auto">
    <Table.Root>
      <Table.Header>
        <Table.Row class="bg-muted/40 hover:bg-muted/40">
          <Table.Head class="w-36 text-xs font-semibold">DATE</Table.Head>
          <Table.Head class="text-xs font-semibold">SESSION / BUYER</Table.Head>
          <Table.Head class="w-44 text-right text-xs font-semibold">BITS FARMED</Table.Head>
          <Table.Head class="w-36 text-right text-xs font-semibold">RATE / 1M</Table.Head>
          <Table.Head class="w-44 text-right text-xs font-semibold">AMOUNT (IDR)</Table.Head>
          <Table.Head class="text-right w-24 text-xs font-semibold">ACTIONS</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each incomeList as inc}
          <Table.Row class="hover:bg-muted/20">
            <Table.Cell class="font-mono text-xs">{inc.date}</Table.Cell>
            <Table.Cell class="font-medium text-xs text-foreground">
              {inc.session_label || "-"}
              {#if inc.notes}
                <span class="text-muted-foreground text-[11px] block">{inc.notes}</span>
              {/if}
            </Table.Cell>
            <Table.Cell class="text-right font-mono font-semibold text-xs text-primary">
              {formatBits(inc.bits)}
            </Table.Cell>
            <Table.Cell class="text-right font-mono text-xs text-muted-foreground">
              {#if inc.rate_per_million && inc.rate_per_million > 0}
                {formatIdr(inc.rate_per_million)}
              {:else}
                <Tooltip.Root>
                  <Tooltip.Trigger>
                    {#snippet child({ props })}
                      <div {...props} class="inline-flex">
                        <Badge variant="outline" class="h-4.5 px-1.5 text-[10px] font-medium bg-muted text-muted-foreground border-border rounded cursor-help">Unsold</Badge>
                      </div>
                    {/snippet}
                  </Tooltip.Trigger>
                  <Tooltip.Content side="top">
                    Bits held in storage; not yet converted to cash
                  </Tooltip.Content>
                </Tooltip.Root>
              {/if}
            </Table.Cell>
            <Table.Cell class="text-right font-mono font-bold text-xs text-foreground">
              {#if inc.rate_per_million && inc.rate_per_million > 0}
                {formatIdr((inc.bits / 1_000_000) * inc.rate_per_million)}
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
                    Edit income record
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
                    Delete income record
                  </Tooltip.Content>
                </Tooltip.Root>
              </div>
            </Table.Cell>
          </Table.Row>
        {/each}
      </Table.Body>
    </Table.Root>
  </div>

  <div class="p-4 border-t border-border flex items-center justify-between text-xs text-muted-foreground">
    <div>
      Showing 1-{incomeList.length} sales logged
    </div>
    <div class="font-mono font-semibold text-foreground">
      Total: {formatIdr(totalIncomeIdr)}
    </div>
  </div>
{/if}
