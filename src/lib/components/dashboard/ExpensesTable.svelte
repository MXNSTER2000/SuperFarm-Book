<script lang="ts">
  /**
   * ExpensesTable Component
   * Displays all recorded operational costs, licenses, proxy, and electricity bills.
   */
  import * as Table from "$lib/components/ui/table";
  import * as Tooltip from "$lib/components/ui/tooltip/index.js";
  import { Button } from "$lib/components/ui/button";
  import { ReceiptIcon as Receipt, TrashIcon as Trash2, PencilSimpleIcon as Pencil } from "phosphor-svelte";
  import { formatIdr } from "$lib/formatters.js";
  import type { Expense, RecordIdLike } from "$lib/types.js";

  let {
    expenseList = [],
    totalExpensesIdr = 0,
    onEditExpense = () => {},
    onDeleteExpense = () => {},
  }: {
    expenseList: Expense[];
    totalExpensesIdr: number;
    onEditExpense?: (exp: Expense) => void;
    onDeleteExpense: (id: RecordIdLike) => void;
  } = $props();
</script>

{#if expenseList.length === 0}
  <div class="text-center py-12 text-muted-foreground space-y-2">
    <Receipt class="w-8 h-8 mx-auto text-muted-foreground/30" />
    <p class="text-sm">No expenses logged yet. Click "+ Add Entry" to record expenses.</p>
  </div>
{:else}
  <div class="overflow-x-auto">
    <Table.Root>
      <Table.Header>
        <Table.Row class="bg-muted/30 hover:bg-muted/30">
          <Table.Head class="w-36 text-xs font-semibold">DATE</Table.Head>
          <Table.Head class="text-xs font-semibold">EXPENSE / SERVICE</Table.Head>
          <Table.Head class="w-52 text-xs font-semibold">NOTES / CATEGORY</Table.Head>
          <Table.Head class="w-44 text-right text-xs font-semibold">AMOUNT (IDR)</Table.Head>
          <Table.Head class="text-right w-24 text-xs font-semibold">ACTIONS</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each expenseList as exp}
          <Table.Row class="hover:bg-muted/20">
            <Table.Cell class="font-mono text-xs">{exp.date}</Table.Cell>
            <Table.Cell class="font-semibold text-xs text-foreground">
              {exp.label}
            </Table.Cell>
            <Table.Cell class="text-xs text-muted-foreground">
              {exp.notes || "-"}
            </Table.Cell>
            <Table.Cell class="text-right font-mono font-bold text-xs text-destructive">
              {formatIdr(exp.amount_idr)}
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
                        onclick={() => onEditExpense(exp)}
                        aria-label="Edit expense record"
                      >
                        <Pencil class="w-3.5 h-3.5" />
                      </Button>
                    {/snippet}
                  </Tooltip.Trigger>
                  <Tooltip.Content side="top">
                    Edit expense record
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
                        onclick={() => onDeleteExpense(exp.id)}
                        aria-label="Delete expense record"
                      >
                        <Trash2 class="w-3.5 h-3.5" />
                      </Button>
                    {/snippet}
                  </Tooltip.Trigger>
                  <Tooltip.Content side="top">
                    Delete expense record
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
      Showing 1-{expenseList.length} expenses logged
    </div>
    <div class="font-mono font-semibold text-destructive">
      Total: {formatIdr(totalExpensesIdr)}
    </div>
  </div>
{/if}
