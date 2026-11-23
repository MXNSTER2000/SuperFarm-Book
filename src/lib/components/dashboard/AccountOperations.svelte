<script lang="ts">
  /**
   * AccountOperations Component
   * Modal dialog for bot account configuration: Buff Timers and Bot Subscriptions.
   * Completely utilizes app.css semantic tokens, UI primitives, and reactive i18n translations.
   */
  import * as Dialog from "$lib/components/ui/dialog";
  import * as Tabs from "$lib/components/ui/tabs";
  import * as Select from "$lib/components/ui/select/index.js";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Badge } from "$lib/components/ui/badge";
  import { DatePicker } from "$lib/components/ui/date-picker/index.js";
  import CategoryDropdown from "./CategoryDropdown.svelte";
  import {
    SparkleIcon as Sparkles,
    LightningIcon as Lightning,
    CalendarCheckIcon as CalendarClock,
    TrashIcon as Trash2,
    PencilSimpleIcon as Pencil,
    XIcon as X,
  } from "phosphor-svelte";
  import {
    formatIdr,
    calculateDaysLeftStr,
    calculateBuffTimeRemaining,
    isExpiringSoon,
    isExpired,
    getTodayDateStr,
    toRecordKey,
  } from "$lib/formatters.js";
  import { i18n, t } from "$lib/i18n/index.svelte.js";
  import type {
    Account,
    AccountCategory,
    Buff,
    Subscription,
    RecordIdLike,
  } from "$lib/types.js";

  function getDateStrOffset(days: number): string {
    const d = new Date();
    d.setDate(d.getDate() + days);
    return getTodayDateStr(d);
  }

  let {
    open = $bindable(false),
    account,
    buffs = [],
    subscription = undefined,
    now = new Date(),
    onClose = () => {},
    onUpdateCategory = () => {},
    onCreateBuff = () => {},
    onUpdateBuff = () => {},
    onDeleteBuff = () => {},
    onCreateSubscription = () => {},
    onDeleteSubscription = () => {},
    onDeleteAccount = undefined,
  }: {
    open: boolean;
    account: Account;
    buffs: Buff[];
    subscription?: Subscription;
    now?: Date;
    onClose: () => void;
    onUpdateCategory?: (id: RecordIdLike, category: AccountCategory) => void;
    onCreateBuff: (buffInput: {
      name: string;
      period: string;
      startDate?: string;
      endDate?: string;
      customExpiry?: string;
      cost?: number;
    }) => void;
    onUpdateBuff: (buffInput: {
      id: RecordIdLike;
      name: string;
      period: string;
      expires_at: string;
      cost_idr?: number | null;
    }) => void;
    onDeleteBuff: (id: RecordIdLike) => void;
    onCreateSubscription: (subInput: {
      name: string;
      startDate: string;
      endDate: string;
      cost: number;
    }) => void;
    onDeleteSubscription: (id: RecordIdLike) => void;
    onDeleteAccount?: (id: RecordIdLike) => void;
  } = $props();

  // Buff form states
  let activeTab = $state("buffs");
  let buffName = $state("EXP Drop Buff");
  let buffPeriod = $state("weekly");
  let buffStartDate = $state(getTodayDateStr());
  let buffEndDate = $state(getDateStrOffset(7));
  let buffCost = $state(0);
  let editingBuffId = $state<RecordIdLike>(null);

  // Bot subscription form states
  let subName = $state("");
  let subStartDate = $state(getTodayDateStr());
  let subEndDate = $state(getDateStrOffset(30));
  let subCost = $state(0);

  // Track the loaded account/subscription so inputs are only initialized when
  // opening or switching context, preventing user input from being overwritten.
  let currentLoadedKey = $state<string | null>(null);

  $effect(() => {
    const accKey = toRecordKey(account?.id, "account");
    const subKey = toRecordKey(subscription?.id, "subscription");
    const loadKey = `${open ? "open" : "closed"}|${accKey}|${subKey}`;
    if (accKey && loadKey !== currentLoadedKey) {
      currentLoadedKey = loadKey;
      if (subscription) {
        subName = subscription.name;
        subStartDate = subscription.start_date;
        subEndDate = subscription.end_date;
        subCost = subscription.cost_idr || 0;
      } else {
        subName = `${account.name} VIP License`;
        subStartDate = getTodayDateStr();
        subEndDate = getDateStrOffset(30);
        subCost = 0;
      }
    }
  });

  function startEditBuff(b: Buff) {
    editingBuffId = b.id;
    buffName = b.name;
    buffPeriod = b.period || "weekly";
    buffCost = b.cost_idr || 0;
    if (b.started_at) {
      buffStartDate = b.started_at.split("T")[0];
    } else {
      buffStartDate = getTodayDateStr();
    }
    if (b.expires_at) {
      buffEndDate = b.expires_at.split("T")[0];
    } else {
      buffEndDate = getDateStrOffset(7);
    }
  }

  function cancelEditBuff() {
    editingBuffId = null;
    buffName = "EXP Drop Buff";
    buffPeriod = "weekly";
    buffCost = 0;
    buffStartDate = getTodayDateStr();
    buffEndDate = getDateStrOffset(7);
  }

  function handleBuffSubmit() {
    if (!buffName) return;

    if (editingBuffId) {
      if (!buffEndDate) return;
      if (buffStartDate && buffEndDate && buffStartDate > buffEndDate) return;
      onUpdateBuff({
        id: editingBuffId,
        name: buffName,
        period: buffPeriod,
        expires_at: new Date(buffEndDate + "T23:59:59").toISOString(),
        cost_idr: Number(buffCost) || null,
      });
      cancelEditBuff();
    } else {
      if (buffPeriod === "custom") {
        if (!buffStartDate || !buffEndDate) return;
        if (buffStartDate > buffEndDate) return;
      }
      onCreateBuff({
        name: buffName,
        period: buffPeriod,
        startDate: buffStartDate,
        endDate: buffEndDate,
        customExpiry: buffEndDate,
        cost: Number(buffCost) || 0,
      });
      buffName = "EXP Drop Buff";
      buffPeriod = "weekly";
      buffCost = 0;
      buffStartDate = getTodayDateStr();
      buffEndDate = getDateStrOffset(7);
    }
  }

  function handleSubSubmit() {
    if (!subName || !subStartDate || !subEndDate) return;
    if (subStartDate > subEndDate) return;
    onCreateSubscription({
      name: subName,
      startDate: subStartDate,
      endDate: subEndDate,
      cost: Number(subCost) || 0,
    });
  }
</script>

<Dialog.Root
  bind:open
  onOpenChange={(val) => {
    if (!val) onClose();
  }}
>
  <Dialog.Content
    class="sm:max-w-lg bg-card border-border max-h-[90vh] overflow-y-auto"
    onInteractOutside={(e) => {
      if (document.querySelector('[data-confirm-dialog="true"]')) {
        e.preventDefault();
      }
    }}
    onEscapeKeydown={(e) => {
      if (document.querySelector('[data-confirm-dialog="true"]')) {
        e.preventDefault();
      }
    }}
  >
    <Dialog.Header>
      <div class="flex items-center justify-between pr-6">
        <div class="flex items-center gap-2">
          <Dialog.Title class="text-base font-bold text-foreground">
            {t('operations.title', { name: account.name })}
          </Dialog.Title>
        </div>
        <div class="flex items-center gap-1.5">
          <span class="text-xs text-muted-foreground font-medium">
            {t('operations.category')}
          </span>
          <CategoryDropdown
            value={account.category || "active"}
            onValueChange={(newCat) => onUpdateCategory(account.id, newCat)}
          />
          {#if onDeleteAccount}
            <Button
              variant="ghost"
              size="icon"
              class="h-7 w-7 text-muted-foreground hover:text-destructive rounded-md cursor-pointer ml-1"
              onclick={() => onDeleteAccount(account.id)}
              title={t('confirm.deleteAccountTitle')}
            >
              <Trash2 class="w-3.5 h-3.5" />
            </Button>
          {/if}
        </div>
      </div>
      <Dialog.Description class="text-xs text-muted-foreground">
        {t('operations.description')}
      </Dialog.Description>
    </Dialog.Header>

    <Tabs.Root bind:value={activeTab} class="w-full pt-2">
      <Tabs.List class="grid grid-cols-2 w-full h-9 bg-muted p-1 rounded-lg">
        <Tabs.Trigger value="buffs" class="text-xs font-semibold">
          {t('operations.tabBuffs', { count: buffs.filter((b) => !isExpired(b.expires_at, now)).length })}
        </Tabs.Trigger>
        <Tabs.Trigger value="subscription" class="text-xs font-semibold">
          {t('operations.tabSubscription')}
        </Tabs.Trigger>
      </Tabs.List>

      <!-- TAB 1: SET BUFF -->
      <Tabs.Content
        value="buffs"
        class="space-y-4 pt-3 focus-visible:outline-none"
      >
        <!-- New / Edit Buff Form -->
        <div
          class="p-3.5 rounded-xl border border-border bg-muted/30 space-y-3"
        >
          <div class="flex items-center justify-between">
            <div
              class="text-xs font-semibold text-foreground flex items-center gap-1.5"
            >
              <Lightning class="w-4 h-4 text-primary" />
              <span>
                {editingBuffId
                  ? t('operations.modifyBuff')
                  : t('operations.applyNewBuff')}
              </span>
            </div>
            {#if editingBuffId}
              <Button
                variant="ghost"
                size="sm"
                class="h-6 px-2 text-[11px] text-muted-foreground hover:text-foreground cursor-pointer gap-1"
                onclick={cancelEditBuff}
              >
                <X class="w-3 h-3" /> {t('operations.cancelEdit')}
              </Button>
            {/if}
          </div>

          <div class="space-y-1">
            <Label for="modal-buff-name" class="text-xs">{t('operations.buffName')}</Label>
            <Input
              id="modal-buff-name"
              bind:value={buffName}
              placeholder={t('operations.buffNamePlaceholder')}
              class="h-8.5 text-xs bg-background"
            />
          </div>

          <div class="space-y-1">
            <Label for="modal-buff-period" class="text-xs">{t('operations.duration')}</Label>
            <Select.Root
              value={buffPeriod}
              onValueChange={(val: string) => {
                if (val) buffPeriod = val;
              }}
            >
              <Select.Trigger class="h-8.5 bg-background">
                <span class="text-xs">
                  {buffPeriod === "weekly"
                    ? t('operations.weekly')
                    : buffPeriod === "monthly"
                      ? t('operations.monthly')
                      : t('operations.customDate')}
                </span>
              </Select.Trigger>
              <Select.Content>
                <Select.Item value="weekly" label={t('operations.weekly')}>
                  {t('operations.weekly')}
                </Select.Item>
                <Select.Item value="monthly" label={t('operations.monthly')}>
                  {t('operations.monthly')}
                </Select.Item>
                <Select.Item value="custom" label={t('operations.customDate')}>
                  {t('operations.customDate')}
                </Select.Item>
              </Select.Content>
            </Select.Root>
          </div>

          {#if buffPeriod === "custom" || editingBuffId}
            <div class="grid grid-cols-2 gap-3">
              <div class="space-y-1">
                <Label for="modal-buff-start" class="text-xs">{t('operations.startDate')}</Label>
                <DatePicker
                  id="modal-buff-start"
                  bind:value={buffStartDate}
                  class="h-8.5 text-xs bg-background"
                />
              </div>

              <div class="space-y-1">
                <Label for="modal-buff-end" class="text-xs">{t('operations.endDate')}</Label>
                <DatePicker
                  id="modal-buff-end"
                  bind:value={buffEndDate}
                  class="h-8.5 text-xs bg-background"
                />
              </div>
            </div>
          {/if}

          <Button
            size="sm"
            class="w-full gap-1.5 h-8.5 text-xs font-medium cursor-pointer"
            onclick={handleBuffSubmit}
          >
            {#if editingBuffId}
              <Pencil class="w-3.5 h-3.5" />
              <span>{t('operations.updateBuff')}</span>
            {:else}
              <Lightning class="w-3.5 h-3.5" />
              <span>{t('operations.applyBuff')}</span>
            {/if}
          </Button>
        </div>

        <!-- Active Buffs on this Account -->
        <div class="space-y-2">
          <div
            class="flex items-center justify-between text-xs font-semibold text-muted-foreground"
          >
            <span>{t('operations.activeBuffsHeading', { name: account.name.toUpperCase() })}</span>
            <span>{t('operations.totalBuffs', { count: buffs.length })}</span>
          </div>

          {#if buffs.length === 0}
            <div
              class="p-4 text-center border border-dashed border-border rounded-xl text-xs text-muted-foreground"
            >
              <Sparkles class="w-5 h-5 mx-auto text-muted-foreground/40 mb-1" />
              <span>{t('operations.noActiveBuffs')}</span>
            </div>
          {:else}
            <div class="space-y-1.5 max-h-48 overflow-y-auto pr-0.5">
              {#each buffs as buff}
                {@const expired = isExpired(buff.expires_at, now)}
                {@const soon = isExpiringSoon(buff.expires_at, now)}
                <div
                  class="p-2.5 rounded-lg border border-border bg-card flex items-center justify-between gap-2 text-xs"
                >
                  <div class="space-y-0.5 min-w-0">
                    <div
                      class="font-semibold text-foreground truncate flex items-center gap-1.5"
                    >
                      <span>{buff.name}</span>
                      <span
                        class="text-[10px] font-normal text-muted-foreground font-mono"
                        >({buff.period})</span
                      >
                    </div>
                    {#if buff.cost_idr}
                      <div class="text-[11px] text-muted-foreground">
                        {t('operations.cost', { cost: formatIdr(buff.cost_idr) })}
                      </div>
                    {/if}
                  </div>

                  <div class="flex items-center gap-1.5 shrink-0">
                    <Badge
                      variant="outline"
                      class={expired
                        ? "bg-destructive/10 text-destructive border-destructive/20 text-[10px] py-0"
                        : soon
                          ? "bg-amber-500/10 text-amber-600 dark:text-amber-400 border-amber-500/20 text-[10px] py-0"
                          : "bg-primary/10 text-primary border-primary/20 text-[10px] py-0"}
                    >
                      {calculateBuffTimeRemaining(buff.expires_at, now, i18n.current)}
                    </Badge>
                    <Button
                      variant="ghost"
                      size="icon"
                      class="h-6 w-6 text-muted-foreground hover:text-primary rounded-md cursor-pointer"
                      onclick={() => startEditBuff(buff)}
                      title={t('operations.editBuffTooltip')}
                    >
                      <Pencil class="w-3 h-3" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      class="h-6 w-6 text-muted-foreground hover:text-destructive rounded-md cursor-pointer"
                      onclick={() => onDeleteBuff(buff.id)}
                      title={t('operations.removeBuffTooltip')}
                    >
                      <Trash2 class="w-3 h-3" />
                    </Button>
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      </Tabs.Content>

      <!-- TAB 2: BOT SUBSCRIPTION -->
      <Tabs.Content
        value="subscription"
        class="space-y-4 pt-3 focus-visible:outline-none"
      >
        <!-- Current Subscription Status -->
        <div
          class="p-3 rounded-xl border border-border bg-muted/40 flex items-center justify-between"
        >
          <div class="space-y-0.5">
            <div
              class="text-[11px] uppercase tracking-wider font-semibold text-muted-foreground"
            >
              {t('operations.licenseStatus')}
            </div>
            <div class="text-xs font-bold text-foreground">
              {subscription
                ? subscription.name
                : t('operations.unlicensedStatus')}
            </div>
          </div>
          <div class="flex items-center gap-2">
            {#if subscription}
              <Badge
                variant="outline"
                class="bg-primary/10 text-primary border-primary/20 text-xs"
              >
                {calculateDaysLeftStr(subscription.end_date, now, i18n.current)}
              </Badge>
              <Button
                variant="ghost"
                size="icon"
                class="h-7 w-7 text-muted-foreground hover:text-destructive rounded-md cursor-pointer"
                onclick={() => onDeleteSubscription(subscription.id)}
                title={t('operations.removeSubTooltip')}
              >
                <Trash2 class="w-3.5 h-3.5" />
              </Button>
            {:else}
              <Badge
                variant="outline"
                class="text-muted-foreground border-border text-xs"
              >
                {t('operations.unlicensed')}
              </Badge>
            {/if}
          </div>
        </div>

        <!-- Subscription Form: Bot Name, Start & End Date, Cost -->
        <div class="space-y-3">
          <div class="space-y-1">
            <Label for="modal-sub-name" class="text-xs">
              {t('operations.subName')}
            </Label>
            <Input
              id="modal-sub-name"
              bind:value={subName}
              placeholder={t('operations.subNamePlaceholder')}
              class="h-8.5 text-xs bg-background"
            />
          </div>

          <div class="grid grid-cols-2 gap-3">
            <div class="space-y-1">
              <Label for="modal-sub-start" class="text-xs">{t('operations.startDate')}</Label>
              <DatePicker
                id="modal-sub-start"
                bind:value={subStartDate}
                class="h-8.5 text-xs bg-background"
              />
            </div>

            <div class="space-y-1">
              <Label for="modal-sub-end" class="text-xs">{t('operations.endDate')}</Label>
              <DatePicker
                id="modal-sub-end"
                bind:value={subEndDate}
                class="h-8.5 text-xs bg-background"
              />
            </div>
          </div>

          <Button
            size="sm"
            class="w-full gap-1.5 h-8.5 text-xs font-medium cursor-pointer"
            onclick={handleSubSubmit}
          >
            <CalendarClock class="w-3.5 h-3.5" />
            <span>{t('operations.saveSub')}</span>
          </Button>
        </div>
      </Tabs.Content>
    </Tabs.Root>

    <Dialog.Footer class="pt-2">
      <Button
        variant="outline"
        size="sm"
        onclick={onClose}
        class="text-xs cursor-pointer"
      >
        {t('common.close')}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
