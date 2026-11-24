<script lang="ts">
  /**
   * ExpensesTable Component
   * Displays all recorded operational costs, licenses, proxy, and electricity bills.
   * Uses semantic tokens from app.css and reactive i18n translations.
   */
  import * as Table from "$lib/components/ui/table";
  import * as Tooltip from "$lib/components/ui/tooltip/index.js";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import {
    ReceiptIcon as Receipt,
    TrashIcon as Trash2,
    PencilSimpleIcon as Pencil,
    CalendarBlank,
  } from "phosphor-svelte";
  import TablePagination from "./TablePagination.svelte";
  import { formatIdr } from "$lib/formatters.js";
  import { t } from "$lib/i18n/index.svelte.js";
  import type { Expense, RecordIdLike } from "$lib/types.js";

  let {
    expenseList = [],
    totalExpensesIdr = 0,
    periodLabel = "",
    onEditExpense = () => {},
    onDeleteExpense = () => {},
  }: {
    expenseList: Expense[];
    totalExpensesIdr: number;
    periodLabel?: string;
    onEditExpense?: (exp: Expense) => void;
    onDeleteExpense: (id: RecordIdLike) => void;
  } = $props();

  // Client-side pagination state & runes
  let currentPage = $state(1);
  let pageSize = $state(25);

  let totalItems = $derived(expenseList.length);
  let totalPages = $derived(Math.max(1, Math.ceil(totalItems / pageSize)));

  $effect(() => {
    if (currentPage > totalPages) {
      currentPage = totalPages;
    }
  });

  let paginatedExpenses = $derived(
    expenseList.slice((currentPage - 1) * pageSize, currentPage * pageSize),
  );
</script>

{#if expenseList.length === 0}
  <div class="text-center py-12 text-muted-foreground space-y-2">
    <Receipt class="w-8 h-8 mx-auto text-muted-foreground/30" />
    <p class="text-sm">{t('expenses.empty')}</p>
  </div>
{:else}
  {#if periodLabel}
    <div
      class="px-4 py-2 bg-muted/15 border-b border-border flex items-center justify-between gap-3 text-xs flex-wrap"
    >
      <div class="flex items-center gap-2">
        <Badge
          variant="outline"
          class="h-7 px-2.5 text-[11px] font-normal bg-background/50 border-border text-muted-foreground flex items-center gap-1.5"
        >
          <CalendarBlank class="w-3 h-3 text-primary" />
          <span>{periodLabel}</span>
        </Badge>
      </div>
      <div class="text-xs text-muted-foreground font-mono">
        {t('expenses.showing', { count: expenseList.length })}
      </div>
    </div>
  {/if}

  <div class="overflow-x-auto">
    <Table.Root class="min-w-[700px]">
      <Table.Header>
        <Table.Row class="bg-muted/30 hover:bg-muted/30">
          <Table.Head class="w-36 text-xs font-semibold">{t('expenses.thDate')}</Table.Head>
          <Table.Head class="text-xs font-semibold">{t('expenses.thService')}</Table.Head>
          <Table.Head class="w-52 text-xs font-semibold">{t('expenses.thCategory')}</Table.Head>
          <Table.Head class="w-44 text-right text-xs font-semibold">{t('expenses.thAmount')}</Table.Head>
          <Table.Head class="text-right w-24 text-xs font-semibold">{t('expenses.thActions')}</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each paginatedExpenses as exp}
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
                    {t('expenses.editTooltip')}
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
                    {t('expenses.deleteTooltip')}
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
      {t('expenses.showing', { count: expenseList.length })}
    </div>
    <div class="font-mono font-semibold text-destructive">
      {t('expenses.total', { total: formatIdr(totalExpensesIdr) })}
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
