<script lang="ts">
  /**
   * CategoryDropdown Component
   * Stack-styled select dropdown for account category (Active, Stock, Banned).
   * Built on top of the UI stack Select primitive with semantic app.css styling.
   * Clean typography badge without colored dots.
   */
  import * as Select from "$lib/components/ui/select/index.js";
  import { t } from "$lib/i18n/index.svelte.js";
  import type { AccountCategory } from "$lib/types.js";

  let {
    value = "active",
    onValueChange = () => {},
    class: className = "",
    fullWidth = false,
  }: {
    value: AccountCategory;
    onValueChange?: (val: AccountCategory) => void;
    class?: string;
    fullWidth?: boolean;
  } = $props();

  let categories = $derived<{
    id: AccountCategory;
    label: string;
    desc: string;
    pill: string;
  }[]>([
    {
      id: "active",
      label: t("category.active"),
      desc: t("category.activeDesc"),
      pill: "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border-emerald-500/20 hover:bg-emerald-500/15",
    },
    {
      id: "stock",
      label: t("category.stock"),
      desc: t("category.stockDesc"),
      pill: "bg-amber-500/10 text-amber-600 dark:text-amber-400 border-amber-500/20 hover:bg-amber-500/15",
    },
    {
      id: "banned",
      label: t("category.banned"),
      desc: t("category.bannedDesc"),
      pill: "bg-destructive/10 text-destructive border-destructive/20 hover:bg-destructive/15",
    },
  ]);

  let currentCategory = $derived(
    categories.find((c) => c.id === value) || categories[0]
  );
</script>

<Select.Root
  value={value}
  onValueChange={(val: string) => {
    if (val) onValueChange(val as AccountCategory);
  }}
>
  <Select.Trigger
    class={fullWidth
      ? `h-8.5 w-full bg-background border border-border px-3 text-xs font-semibold rounded-lg justify-between ${className}`
      : `h-7 px-2.5 py-0.5 rounded-md border text-xs font-semibold gap-1.5 transition-colors cursor-pointer w-auto min-w-[88px] justify-between ${currentCategory.pill} ${className}`}
  >
    <div class="flex items-center gap-1.5">
      <span>{currentCategory.label}</span>
      {#if fullWidth}
        <span class="text-muted-foreground font-normal text-[11px] ml-1">({currentCategory.desc})</span>
      {/if}
    </div>
  </Select.Trigger>
  <Select.Content class="w-40">
    {#each categories as cat}
      <Select.Item value={cat.id} label={cat.label} class="text-xs py-1.5">
        <div class="space-y-0.5">
          <div class="font-semibold text-xs text-foreground">{cat.label}</div>
          <div class="text-[10px] text-muted-foreground">
            {cat.desc}
          </div>
        </div>
      </Select.Item>
    {/each}
  </Select.Content>
</Select.Root>
