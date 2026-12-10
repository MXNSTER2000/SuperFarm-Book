<script lang="ts">
  /**
   * AccountsTable Component
   * Displays player & bot accounts, category (Active / Stock / Banned), live buff remaining pills, and licenses.
   * Uses semantic tokens from app.css and reactive i18n translations.
   */
  import * as Table from "$lib/components/ui/table";
  import * as Select from "$lib/components/ui/select/index.js";
  import * as Tooltip from "$lib/components/ui/tooltip/index.js";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { RobotIcon as Bot, TrashIcon as Trash2, PencilSimpleIcon as Pencil } from "phosphor-svelte";
  import CategoryDropdown from "./CategoryDropdown.svelte";
  import TablePagination from "./TablePagination.svelte";
  import {
    calculateBuffTimeRemaining,
    calculateDaysLeft,
    isExpiringSoon,
    isExpired,
    toRecordKey,
    formatIdr,
  } from "$lib/formatters.js";
  import { i18n, t } from "$lib/i18n/index.svelte.js";
  import type {
    Account,
    AccountCategory,
    Buff,
    Subscription,
    RecordIdLike,
    FactionCurrency,
  } from "$lib/types.js";

  let {
    accounts = [],
    buffs = [],
    subscriptions = [],
    factions = [],
    now = new Date(),
    onManageAccount = () => {},
    onEditAccount = () => {},
    onUpdateCategory = () => {},
    onDeleteAccount = () => {},
  }: {
    accounts: Account[];
    buffs: Buff[];
    subscriptions: Subscription[];
    factions?: FactionCurrency[];
    now?: Date;
    onManageAccount: (acc: Account) => void;
    onEditAccount?: (acc: Account) => void;
    onUpdateCategory?: (id: RecordIdLike, category: AccountCategory) => void;
    onDeleteAccount: (id: RecordIdLike) => void;
  } = $props();

  // Category & optional Race/Faction filter state
  let selectedCategoryFilter = $state<"all" | AccountCategory>("all");
  let selectedFactionFilter = $state<string>("all");

  $effect(() => {
    // Reset faction filter whenever game switches to one without factions
    if (factions.length === 0) {
      selectedFactionFilter = "all";
    }
  });

  function factionBadgeClass(faction?: string | null): string {
    if (!faction) return "";
    const lower = faction.toLowerCase();
    if (lower.includes("bellato")) {
      return "bg-sky-500/10 text-sky-600 dark:text-sky-400 border-sky-500/25";
    }
    if (lower.includes("cora")) {
      return "bg-violet-500/10 text-violet-600 dark:text-violet-400 border-violet-500/25";
    }
    if (lower.includes("accretia")) {
      return "bg-orange-500/10 text-orange-600 dark:text-orange-400 border-orange-500/25";
    }
    return "bg-primary/10 text-primary border-primary/25";
  }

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
    accounts.filter((a) => {
      const catMatch =
        selectedCategoryFilter === "all" ||
        (a.category || "active") === selectedCategoryFilter;
      const factionMatch =
        selectedFactionFilter === "all" ||
        (a.faction || "") === selectedFactionFilter;
      return catMatch && factionMatch;
    }),
  );

  // Client-side pagination state & runes
  let currentPage = $state(1);
  let pageSize = $state(25);

  let totalItems = $derived(displayedAccounts.length);
  let totalPages = $derived(Math.max(1, Math.ceil(totalItems / pageSize)));

  $effect(() => {
    // When category filter changes or accounts list shrinks, clamp page
    if (currentPage > totalPages) {
      currentPage = totalPages;
    }
  });

  let paginatedAccounts = $derived(
    displayedAccounts.slice(
      (currentPage - 1) * pageSize,
      currentPage * pageSize,
    ),
  );

  function getBuffsForAccount(acc: Account): Buff[] {
    const accIdStr = toRecordKey(acc.id, "account");
    return buffs.filter((b) => {
      const bAid = toRecordKey(b.account_id, "account");
      return bAid === accIdStr;
    });
  }

  function getSubForAccount(acc: Account): Subscription | undefined {
    const accIdStr = toRecordKey(acc.id, "account");
    return subscriptions.find((s) => {
      const sAid = toRecordKey(s.account_id, "account");
      return sAid === accIdStr;
    });
  }
</script>

{#if accounts.length === 0}
  <div class="text-center py-12 text-muted-foreground space-y-2">
    <Bot class="w-8 h-8 mx-auto text-muted-foreground/30" />
    <p class="text-sm">{t('accounts.empty')}</p>
  </div>
{:else}
  <!-- Category Filter Dropdown -->
  <div
    class="px-4 py-2 bg-muted/15 border-b border-border flex items-center justify-between gap-3 text-xs"
  >
    <div class="flex items-center gap-2">
      <Select.Root
        value={selectedCategoryFilter}
        onValueChange={(val: string) => {
          if (val) selectedCategoryFilter = val as "all" | AccountCategory;
        }}
      >
        <Select.Trigger class="h-7.5 w-48 bg-background border-border text-xs px-2.5 rounded-lg">
          <div class="flex items-center gap-1.5 truncate">
            <span class="text-muted-foreground text-xs font-normal">{t('common.filter')}</span>
            <span class="font-semibold text-foreground text-xs">
              {selectedCategoryFilter === "all"
                ? t('accounts.filterAll', { count: accounts.length })
                : selectedCategoryFilter === "active"
                  ? t('accounts.filterActive', { count: activeCount })
                  : selectedCategoryFilter === "stock"
                    ? t('accounts.filterStock', { count: stockCount })
                    : t('accounts.filterBanned', { count: bannedCount })}
            </span>
          </div>
        </Select.Trigger>
        <Select.Content class="w-48">
          <Select.Item value="all" label={t('accounts.filterAll', { count: accounts.length })} class="text-xs">
            {t('accounts.filterAll', { count: accounts.length })}
          </Select.Item>
          <Select.Item value="active" label={t('accounts.filterActive', { count: activeCount })} class="text-xs">
            {t('accounts.filterActive', { count: activeCount })}
          </Select.Item>
          <Select.Item value="stock" label={t('accounts.filterStock', { count: stockCount })} class="text-xs">
            {t('accounts.filterStock', { count: stockCount })}
          </Select.Item>
          <Select.Item value="banned" label={t('accounts.filterBanned', { count: bannedCount })} class="text-xs">
            {t('accounts.filterBanned', { count: bannedCount })}
          </Select.Item>
        </Select.Content>
      </Select.Root>

      {#if factions.length > 0}
        <Select.Root
          value={selectedFactionFilter}
          onValueChange={(val: string) => {
            if (val) selectedFactionFilter = val;
          }}
        >
          <Select.Trigger class="h-7.5 w-auto px-2.5 bg-background border-border text-xs rounded-lg">
            <div class="flex items-center gap-1.5 truncate">
              <span class="text-muted-foreground text-xs font-normal">{t('accounts.factionTag')}:</span>
              <span class="font-semibold text-foreground text-xs">
                {selectedFactionFilter === "all"
                  ? t('accounts.filterAllFactions')
                  : selectedFactionFilter}
              </span>
            </div>
          </Select.Trigger>
          <Select.Content class="w-44">
            <Select.Item value="all" label={t('accounts.filterAllFactions')} class="text-xs">
              {t('accounts.filterAllFactions')}
            </Select.Item>
            {#each factions as fac (fac.name)}
              <Select.Item value={fac.name} label={fac.name} class="text-xs">
                <span>{fac.name}</span>
                <span class="ml-auto text-[10px] text-muted-foreground">({fac.currency})</span>
              </Select.Item>
            {/each}
          </Select.Content>
        </Select.Root>
      {/if}
    </div>

    <div class="text-[11px] text-muted-foreground font-medium">
      {t('accounts.showingBots', { displayed: displayedAccounts.length, total: accounts.length })}
    </div>
  </div>

  <div class="overflow-x-auto">
    <Table.Root class="min-w-[800px]">
      <Table.Header>
        <Table.Row class="bg-muted/40 hover:bg-muted/40">
          <Table.Head class="w-64 text-xs font-semibold">
            {t('accounts.thAccount')}
          </Table.Head>
          <Table.Head class="w-32 text-xs font-semibold">
            {t('accounts.thCategory')}
          </Table.Head>
          <Table.Head class="text-xs font-semibold">
            {t('accounts.thBuffs')}
          </Table.Head>
          <Table.Head class="w-56 text-xs font-semibold">
            {t('accounts.thSubscription')}
          </Table.Head>
          <Table.Head class="text-right w-24 text-xs font-semibold">
            {t('accounts.thActions')}
          </Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each paginatedAccounts as acc}
          {@const accBuffs = getBuffsForAccount(acc)}
          {@const accSub = getSubForAccount(acc)}
          {@const cat = acc.category || "active"}
          <Table.Row class="hover:bg-muted/20">
            <!-- Cell 1: Account / Bot -->
            <Table.Cell>
              <div class="space-y-0.5">
                <div
                  class="font-semibold text-sm text-foreground flex items-center gap-1.5 flex-wrap"
                >
                  <span>{acc.name}</span>
                  {#if factions.length > 0 && acc.faction}
                    <Badge
                      variant="outline"
                      class={`h-4.5 px-1.5 text-[10px] font-semibold ${factionBadgeClass(acc.faction)}`}
                    >
                      {acc.faction}
                    </Badge>
                  {/if}
                </div>
                <div class="text-xs text-muted-foreground">
                  {acc.notes || t('accounts.noNotes')}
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

            <!-- Cell 3: Active Buffs & Remaining -->
            <Table.Cell>
              <div class="flex flex-wrap items-center gap-1.5 py-1">
                {#if accBuffs.length === 0}
                  <Badge
                    variant="outline"
                    class="text-xs text-muted-foreground font-normal bg-muted border-border"
                  >
                    {t('accounts.noBuffs')}
                  </Badge>
                {:else}
                  {#each accBuffs as buff}
                    {@const exp = isExpired(buff.expires_at, now)}
                    {@const soon = isExpiringSoon(buff.expires_at, now)}
                    <Tooltip.Root>
                      <Tooltip.Trigger>
                        {#snippet child({ props })}
                          <div {...props} class="inline-flex">
                            <Badge
                              variant="outline"
                              class={`text-[11px] font-medium gap-1 rounded-md cursor-help ${
                                exp
                                  ? "bg-destructive/10 text-destructive border-destructive/20"
                                  : soon
                                    ? "bg-amber-500/10 text-amber-600 dark:text-amber-400 border-amber-500/20"
                                    : "bg-primary/10 text-primary border-primary/20"
                              }`}
                            >
                              {buff.name} · {calculateBuffTimeRemaining(buff.expires_at, now, i18n.current)}
                            </Badge>
                          </div>
                        {/snippet}
                      </Tooltip.Trigger>
                      <Tooltip.Content side="top" class="text-xs">
                        <p class="font-semibold text-foreground">{buff.name} ({buff.period || "custom"})</p>
                        <p class="text-[10.5px] text-muted-foreground">{t('accounts.buffExpires', { date: buff.expires_at })}</p>
                        {#if buff.cost_idr}
                          <p class="text-[10.5px] text-muted-foreground">{t('accounts.buffCost', { cost: formatIdr(buff.cost_idr) })}</p>
                        {/if}
                      </Tooltip.Content>
                    </Tooltip.Root>
                  {/each}
                {/if}
              </div>
            </Table.Cell>

            <!-- Cell 4: Subscription / License -->
            <Table.Cell>
              {#if accSub}
                <Tooltip.Root>
                  <Tooltip.Trigger>
                    {#snippet child({ props })}
                      <div {...props} class="space-y-0.5 cursor-help">
                        <div class="text-xs font-medium text-foreground hover:text-primary transition-colors">
                          {accSub.name}
                        </div>
                        <div class="text-[11px] text-muted-foreground">
                          {t('accounts.subRenews', { date: accSub.end_date, days: calculateDaysLeft(accSub.end_date, now) })}
                        </div>
                      </div>
                    {/snippet}
                  </Tooltip.Trigger>
                  <Tooltip.Content side="top" class="text-xs">
                    <p class="font-semibold text-foreground">{t('accounts.subTitle', { name: accSub.name })}</p>
                    <p class="text-[10.5px] text-muted-foreground">{t('accounts.subStartRenews', { start: accSub.start_date, end: accSub.end_date })}</p>
                    {#if accSub.cost_idr}
                      <p class="text-[10.5px] text-muted-foreground">{t('accounts.subFee', { cost: formatIdr(accSub.cost_idr) })}</p>
                    {/if}
                  </Tooltip.Content>
                </Tooltip.Root>
              {:else}
                <div class="space-y-0.5">
                  <div class="text-xs font-medium text-muted-foreground">
                    {t('accounts.freeTier')}
                  </div>
                  <div class="text-[11px] text-muted-foreground/80">
                    {t('accounts.storageMule')}
                  </div>
                </div>
              {/if}
            </Table.Cell>

            <!-- Cell 5: Actions -->
            <Table.Cell class="text-right">
              <div class="flex items-center justify-end gap-1">
                <Tooltip.Root>
                  <Tooltip.Trigger>
                    {#snippet child({ props })}
                      <Button
                        {...props}
                        variant="outline"
                        size="sm"
                        class="h-7 px-2.5 text-xs text-primary border-border rounded-md font-medium cursor-pointer hover:bg-primary/10"
                        onclick={() => onManageAccount(acc)}
                      >
                        {t('common.manage')}
                      </Button>
                    {/snippet}
                  </Tooltip.Trigger>
                  <Tooltip.Content side="top">
                    {t('accounts.manageTooltip')}
                  </Tooltip.Content>
                </Tooltip.Root>

                <Tooltip.Root>
                  <Tooltip.Trigger>
                    {#snippet child({ props })}
                      <Button
                        {...props}
                        variant="ghost"
                        size="icon"
                        class="h-7 w-7 text-muted-foreground hover:text-foreground rounded-md cursor-pointer"
                        onclick={() => onEditAccount(acc)}
                        aria-label="Edit account"
                      >
                        <Pencil class="w-3.5 h-3.5" />
                      </Button>
                    {/snippet}
                  </Tooltip.Trigger>
                  <Tooltip.Content side="top">
                    {t('accounts.editTooltip')}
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
                        onclick={() => onDeleteAccount(acc.id)}
                        aria-label="Delete account"
                      >
                        <Trash2 class="w-3.5 h-3.5" />
                      </Button>
                    {/snippet}
                  </Tooltip.Trigger>
                  <Tooltip.Content side="top">
                    {t('accounts.deleteTooltip')}
                  </Tooltip.Content>
                </Tooltip.Root>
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
      {t('accounts.footerSummary', {
        displayed: displayedAccounts.length,
        total: accounts.length,
        active: activeCount,
        stock: stockCount,
        banned: bannedCount,
      })}
    </div>
    <div class="text-primary font-medium">
      {t('accounts.footerSync')}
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
