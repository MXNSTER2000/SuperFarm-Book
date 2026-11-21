<script lang="ts">
  /**
   * TablePagination Component
   * Lightweight, reactive client-side pagination toolbar with page size selector,
   * range indicators, and accessible prev/next/first/last navigation.
   * Uses project UI stack: bits-ui / shadcn-svelte components and semantic tokens.
   */
  import { Button } from "$lib/components/ui/button";
  import * as Tooltip from "$lib/components/ui/tooltip/index.js";
  import * as Select from "$lib/components/ui/select/index.js";
  import {
    CaretLeft,
    CaretRight,
    CaretDoubleLeft,
    CaretDoubleRight,
  } from "phosphor-svelte";
  import { t } from "$lib/i18n/index.svelte.js";

  let {
    currentPage = $bindable(1),
    pageSize = $bindable(25),
    totalItems = 0,
    pageSizeOptions = [25, 50, 100],
    onPageChange = () => {},
    onPageSizeChange = () => {},
  }: {
    currentPage: number;
    pageSize: number;
    totalItems: number;
    pageSizeOptions?: number[];
    onPageChange?: (page: number) => void;
    onPageSizeChange?: (size: number) => void;
  } = $props();

  let totalPages = $derived(Math.max(1, Math.ceil(totalItems / pageSize)));
  let fromIndex = $derived(totalItems === 0 ? 0 : (currentPage - 1) * pageSize + 1);
  let toIndex = $derived(Math.min(totalItems, currentPage * pageSize));

  function setPage(targetPage: number) {
    const validPage = Math.max(1, Math.min(totalPages, targetPage));
    if (validPage !== currentPage) {
      currentPage = validPage;
      onPageChange(validPage);
    }
  }

  function handleSelectPageSize(val: string) {
    if (!val) return;
    const newSize = Number(val) || 25;
    pageSize = newSize;
    const newTotalPages = Math.max(1, Math.ceil(totalItems / newSize));
    if (currentPage > newTotalPages) {
      currentPage = newTotalPages;
    }
    onPageSizeChange(newSize);
  }
</script>

<div
  class="flex flex-col sm:flex-row items-center justify-between gap-3 px-4 py-3 border-t border-border bg-card/40 text-xs text-muted-foreground select-none"
>
  <!-- Showing X-Y of Z entries -->
  <div class="flex items-center gap-1.5 font-medium">
    {#if totalItems === 0}
      <span>{t('pagination.showing', { from: 0, to: 0, total: 0 })}</span>
    {:else}
      <span>{t('pagination.showing', { from: fromIndex, to: toIndex, total: totalItems })}</span>
    {/if}
  </div>

  <!-- Pagination Controls & Rows Per Page -->
  <div class="flex flex-wrap items-center justify-end gap-3 sm:gap-4">
    <!-- Rows per page selector using shadcn-svelte Select -->
    <div class="flex items-center gap-2">
      <span class="text-xs text-muted-foreground">{t('pagination.rowsPerPage')}</span>
      <Select.Root
        value={String(pageSize)}
        onValueChange={handleSelectPageSize}
      >
        <Select.Trigger class="h-7 w-16 bg-background border-border text-xs px-2 rounded-md font-mono shadow-xs">
          <span>{pageSize}</span>
        </Select.Trigger>
        <Select.Content class="min-w-16 w-16 p-1">
          {#each pageSizeOptions as opt}
            <Select.Item
              value={String(opt)}
              label={String(opt)}
              class="text-xs font-mono justify-center py-1 cursor-pointer"
            >
              {opt}
            </Select.Item>
          {/each}
        </Select.Content>
      </Select.Root>
    </div>

    <!-- Navigation Buttons -->
    <div class="flex items-center gap-1">
      <!-- First Page -->
      <Tooltip.Root>
        <Tooltip.Trigger>
          {#snippet child({ props })}
            <Button
              {...props}
              variant="outline"
              size="icon"
              class="h-7 w-7 rounded border-border hover:bg-muted/50 cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed"
              onclick={() => setPage(1)}
              disabled={currentPage <= 1 || totalItems === 0}
              aria-label="First page"
            >
              <CaretDoubleLeft class="w-3.5 h-3.5" />
            </Button>
          {/snippet}
        </Tooltip.Trigger>
        <Tooltip.Content side="top">
          {t('pagination.first')}
        </Tooltip.Content>
      </Tooltip.Root>

      <!-- Previous Page -->
      <Tooltip.Root>
        <Tooltip.Trigger>
          {#snippet child({ props })}
            <Button
              {...props}
              variant="outline"
              size="icon"
              class="h-7 w-7 rounded border-border hover:bg-muted/50 cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed"
              onclick={() => setPage(currentPage - 1)}
              disabled={currentPage <= 1 || totalItems === 0}
              aria-label="Previous page"
            >
              <CaretLeft class="w-3.5 h-3.5" />
            </Button>
          {/snippet}
        </Tooltip.Trigger>
        <Tooltip.Content side="top">
          {t('pagination.previous')}
        </Tooltip.Content>
      </Tooltip.Root>

      <!-- Page indicator -->
      <span class="px-2 font-mono font-medium text-foreground text-xs min-w-[70px] text-center">
        {t('pagination.pageOf', { current: totalItems === 0 ? 0 : currentPage, total: totalPages })}
      </span>

      <!-- Next Page -->
      <Tooltip.Root>
        <Tooltip.Trigger>
          {#snippet child({ props })}
            <Button
              {...props}
              variant="outline"
              size="icon"
              class="h-7 w-7 rounded border-border hover:bg-muted/50 cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed"
              onclick={() => setPage(currentPage + 1)}
              disabled={currentPage >= totalPages || totalItems === 0}
              aria-label="Next page"
            >
              <CaretRight class="w-3.5 h-3.5" />
            </Button>
          {/snippet}
        </Tooltip.Trigger>
        <Tooltip.Content side="top">
          {t('pagination.next')}
        </Tooltip.Content>
      </Tooltip.Root>

      <!-- Last Page -->
      <Tooltip.Root>
        <Tooltip.Trigger>
          {#snippet child({ props })}
            <Button
              {...props}
              variant="outline"
              size="icon"
              class="h-7 w-7 rounded border-border hover:bg-muted/50 cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed"
              onclick={() => setPage(totalPages)}
              disabled={currentPage >= totalPages || totalItems === 0}
              aria-label="Last page"
            >
              <CaretDoubleRight class="w-3.5 h-3.5" />
            </Button>
          {/snippet}
        </Tooltip.Trigger>
        <Tooltip.Content side="top">
          {t('pagination.last')}
        </Tooltip.Content>
      </Tooltip.Root>
    </div>
  </div>
</div>
