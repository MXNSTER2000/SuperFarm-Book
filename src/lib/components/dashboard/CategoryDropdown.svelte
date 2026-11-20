<script lang="ts">
  /**
   * CategoryDropdown Component
   * Stack-styled select dropdown for account category (Active, Stock, Banned).
   * Built on top of the UI stack Select primitive with semantic app.css styling.
   */
  import * as Select from "$lib/components/ui/select/index.js";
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

  const categories: {
    id: AccountCategory;
    label: string;
    desc: string;
    dot: string;
    pill: string;
  }[] = [
    {
      id: "active",
      label: "Active",
      desc: "Online · Farming",
      dot: "bg-emerald-500",
      pill: "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 border-emerald-500/20 hover:bg-emerald-500/15",
    },
    {
      id: "stock",
      label: "Stock",
      desc: "Reserve · Mule",
      dot: "bg-amber-500",
      pill: "bg-amber-500/10 text-amber-600 dark:text-amber-400 border-amber-500/20 hover:bg-amber-500/15",
    },
    {
      id: "banned",
      label: "Banned",
      desc: "Restricted · Offline",
      dot: "bg-destructive",
      pill: "bg-destructive/10 text-destructive border-destructive/20 hover:bg-destructive/15",
    },
  ];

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
      : `h-7 px-2.5 py-0.5 rounded-md border text-xs font-semibold gap-1.5 transition-colors cursor-pointer w-auto min-w-[96px] justify-between ${currentCategory.pill} ${className}`}
  >
    <div class="flex items-center gap-1.5">
      <span class="w-1.5 h-1.5 rounded-full {currentCategory.dot}"></span>
      <span>{currentCategory.label}</span>
      {#if fullWidth}
        <span class="text-muted-foreground font-normal text-[11px] ml-1">({currentCategory.desc})</span>
      {/if}
    </div>
  </Select.Trigger>
  <Select.Content class="w-44">
    {#each categories as cat}
      <Select.Item value={cat.id} label={cat.label} class="text-xs py-2">
        <div class="space-y-0.5">
          <div class="flex items-center gap-2">
            <span class="w-2 h-2 rounded-full {cat.dot}"></span>
            <span class="font-semibold text-xs text-foreground">{cat.label}</span>
          </div>
          <div class="text-[10px] text-muted-foreground pl-4">
            {cat.desc}
          </div>
        </div>
      </Select.Item>
    {/each}
  </Select.Content>
</Select.Root>
