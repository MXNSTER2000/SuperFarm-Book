<script lang="ts">
  /**
   * IncomeTable Component
   * Displays history of bits farmed and sold in Indonesian Rupiah.
   * Uses semantic tokens from app.css and reactive i18n translations.
   */
  import * as Table from "$lib/components/ui/table";
  import * as Tooltip from "$lib/components/ui/tooltip/index.js";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { CoinsIcon as Coins, TrashIcon as Trash2, PencilSimpleIcon as Pencil } from "phosphor-svelte";
  import TablePagination from "./TablePagination.svelte";
  import { formatIdr, formatBits } from "$lib/formatters.js";
  import { i18n, t } from "$lib/i18n/index.svelte.js";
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

  // Client-side pagination state & runes
  let currentPage = $state(1);
  let pageSize = $state(25);

  let totalItems = $derived(incomeList.length);
  let totalPages = $derived(Math.max(1, Math.ceil(totalItems / pageSize)));

  $effect(() => {
    if (currentPage > totalPages) {
      currentPage = totalPages;
    }
  });

  let paginatedIncome = $derived(
    incomeList.slice((currentPage - 1) * pageSize, currentPage * pageSize),
  );
</script>

{#if incomeList.length === 0}
  <div class="text-center py-12 text-muted-foreground space-y-2">
    <Coins class="w-8 h-8 mx-auto text-muted-foreground/30" />
    <p class="text-sm">{t('income.empty')}</p>
  </div>
{:else}
  <div class="overflow-x-auto">
    <Table.Root class="min-w-[720px]">
      <Table.Header>
        <Table.Row class="bg-muted/40 hover:bg-muted/40">
          <Table.Head class="w-36 text-xs font-semibold">{t('income.thDate')}</Table.Head>
          <Table.Head class="text-xs font-semibold">{t('income.thSession')}</Table.Head>
          <Table.Head class="w-44 text-right text-xs font-semibold">{t('income.thBits')}</Table.Head>
          <Table.Head class="w-36 text-right text-xs font-semibold">{t('income.thRate')}</Table.Head>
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
              {formatBits(inc.bits, i18n.current)}
            </Table.Cell>
            <Table.Cell class="text-right font-mono text-xs text-muted-foreground">
              {#if inc.rate_per_million && inc.rate_per_million > 0}
                {formatIdr(inc.rate_per_million)}
              {:else}
                <Tooltip.Root>
                  <Tooltip.Trigger>
                    {#snippet child({ props })}
                      <div {...props} class="inline-flex">
                        <Badge variant="outline" class="h-4.5 px-1.5 text-[10px] font-medium bg-muted text-muted-foreground border-border rounded cursor-help">
                          {t('income.unsold')}
                        </Badge>
                      </div>
                    {/snippet}
                  </Tooltip.Trigger>
                  <Tooltip.Content side="top">
                    {t('income.unsoldTooltip')}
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

  <div class="p-4 border-t border-border flex items-center justify-between text-xs text-muted-foreground">
    <div>
      {t('income.showing', { count: incomeList.length })}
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
