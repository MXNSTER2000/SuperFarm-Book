<script lang="ts">
  /**
   * PeriodFilter Component
   * Segmented date filter bar allowing filtering by All, Daily, Weekly, Monthly, and Custom ranges.
   * Includes interactive navigation controls (< >), quick shortcuts, and DatePicker integration.
   */
  import {
    CalendarBlank,
    CaretLeft,
    CaretRight,
    FunnelSimple,
    X,
  } from "phosphor-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import DatePicker from "$lib/components/ui/date-picker/date-picker.svelte";
  import {
    type PeriodMode,
    type DateFilterRange,
    shiftDaily,
    shiftWeekly,
    shiftMonthly,
    isSameDay,
    isSameWeek,
    isSameMonth,
    formatDateIso,
  } from "$lib/dateFilter.js";
  import { t } from "$lib/i18n/index.svelte.js";

  let {
    mode = $bindable<PeriodMode>("all"),
    refDate = $bindable<Date>(new Date()),
    customStartDate = $bindable<string>(""),
    customEndDate = $bindable<string>(""),
    activeRange,
    incomeCount = 0,
    expensesCount = 0,
    onReset = () => {},
  }: {
    mode: PeriodMode;
    refDate: Date;
    customStartDate: string;
    customEndDate: string;
    activeRange: DateFilterRange;
    incomeCount?: number;
    expensesCount?: number;
    onReset?: () => void;
  } = $props();

  const today = new Date();

  let isCurrentRef = $derived.by(() => {
    if (mode === "daily") return isSameDay(refDate, today);
    if (mode === "weekly") return isSameWeek(refDate, today);
    if (mode === "monthly") return isSameMonth(refDate, today);
    return true;
  });

  function handlePrev() {
    if (mode === "daily") refDate = shiftDaily(refDate, -1);
    else if (mode === "weekly") refDate = shiftWeekly(refDate, -1);
    else if (mode === "monthly") refDate = shiftMonthly(refDate, -1);
  }

  function handleNext() {
    if (mode === "daily") refDate = shiftDaily(refDate, 1);
    else if (mode === "weekly") refDate = shiftWeekly(refDate, 1);
    else if (mode === "monthly") refDate = shiftMonthly(refDate, 1);
  }

  function handleJumpCurrent() {
    refDate = new Date();
  }

  let dailyPickerValue = $state("");
  let internalSync = false;

  $effect(() => {
    if (mode === "daily") {
      const iso = formatDateIso(refDate);
      if (dailyPickerValue !== iso) {
        internalSync = true;
        dailyPickerValue = iso;
      }
    }
  });

  $effect(() => {
    if (mode === "daily" && dailyPickerValue) {
      if (internalSync) {
        internalSync = false;
        return;
      }
      const parts = dailyPickerValue.slice(0, 10).split("-");
      if (parts.length === 3) {
        const y = parseInt(parts[0], 10);
        const m = parseInt(parts[1], 10) - 1;
        const d = parseInt(parts[2], 10);
        if (!isNaN(y) && !isNaN(m) && !isNaN(d)) {
          refDate = new Date(y, m, d);
        }
      }
    }
  });
</script>

<div
  class="bg-card border border-border rounded-xl p-2.5 sm:p-3 shadow-xs space-y-2.5 transition-all"
>
  <!-- Main Controls Row -->
  <div class="flex flex-col lg:flex-row lg:items-center justify-between gap-2.5 flex-wrap">
    <!-- Left: Filter Presets Segmented Bar -->
    <div class="flex items-center gap-1.5 sm:gap-2 flex-wrap">
      <div class="flex items-center gap-1 text-xs font-semibold text-muted-foreground mr-1">
        <FunnelSimple class="w-3.5 h-3.5 text-primary" />
        <span>{t("filter.period")}</span>
      </div>

      <div
        class="h-8 p-0.5 bg-muted/60 border border-border rounded-lg inline-flex items-center gap-0.5"
      >
        <button
          type="button"
          class="h-7 px-2.5 sm:px-3 text-xs font-medium rounded-md transition-all cursor-pointer {mode ===
          'all'
            ? 'bg-background text-foreground shadow-xs font-semibold'
            : 'text-muted-foreground hover:text-foreground hover:bg-muted/50'}"
          onclick={() => (mode = "all")}
        >
          {t("filter.all")}
        </button>

        <button
          type="button"
          class="h-7 px-2.5 sm:px-3 text-xs font-medium rounded-md transition-all cursor-pointer {mode ===
          'daily'
            ? 'bg-background text-foreground shadow-xs font-semibold'
            : 'text-muted-foreground hover:text-foreground hover:bg-muted/50'}"
          onclick={() => {
            mode = "daily";
            refDate = new Date();
          }}
        >
          {t("filter.daily")}
        </button>

        <button
          type="button"
          class="h-7 px-2.5 sm:px-3 text-xs font-medium rounded-md transition-all cursor-pointer {mode ===
          'weekly'
            ? 'bg-background text-foreground shadow-xs font-semibold'
            : 'text-muted-foreground hover:text-foreground hover:bg-muted/50'}"
          onclick={() => {
            mode = "weekly";
            refDate = new Date();
          }}
        >
          {t("filter.weekly")}
        </button>

        <button
          type="button"
          class="h-7 px-2.5 sm:px-3 text-xs font-medium rounded-md transition-all cursor-pointer {mode ===
          'monthly'
            ? 'bg-background text-foreground shadow-xs font-semibold'
            : 'text-muted-foreground hover:text-foreground hover:bg-muted/50'}"
          onclick={() => {
            mode = "monthly";
            refDate = new Date();
          }}
        >
          {t("filter.monthly")}
        </button>

        <button
          type="button"
          class="h-7 px-2.5 sm:px-3 text-xs font-medium rounded-md transition-all cursor-pointer {mode ===
          'custom'
            ? 'bg-background text-foreground shadow-xs font-semibold'
            : 'text-muted-foreground hover:text-foreground hover:bg-muted/50'}"
          onclick={() => (mode = "custom")}
        >
          {t("filter.custom")}
        </button>
      </div>
    </div>

    <!-- Right: Matched Counts & Quick Reset -->
    <div class="flex items-center gap-2 self-start lg:self-auto flex-wrap">
      <Badge
        variant="secondary"
        class="h-7 px-2.5 text-xs font-medium rounded-md bg-muted/80 text-muted-foreground border-border"
      >
        {t("filter.matchingCount", {
          income: incomeCount,
          expense: expensesCount,
        })}
      </Badge>

      {#if mode !== "all"}
        <Button
          variant="ghost"
          size="sm"
          class="h-7 px-2 text-xs text-muted-foreground hover:text-destructive hover:bg-destructive/10 rounded-md gap-1 cursor-pointer"
          onclick={() => {
            mode = "all";
            customStartDate = "";
            customEndDate = "";
            onReset();
          }}
        >
          <X class="w-3 h-3" />
          <span>{t("filter.reset")}</span>
        </Button>
      {/if}
    </div>
  </div>

  <!-- Sub-Row: Navigation Bar for Date Scopes -->
  {#if mode === "daily" || mode === "weekly" || mode === "monthly"}
    <div
      class="pt-2 border-t border-border/60 flex items-center justify-between gap-2 flex-wrap"
    >
      <div class="flex items-center gap-1.5 flex-wrap">
        <Button
          variant="outline"
          size="icon"
          class="h-7.5 w-7.5 rounded-lg border-border cursor-pointer hover:bg-muted"
          onclick={handlePrev}
          aria-label={mode === "daily"
            ? t("filter.prevDay")
            : mode === "weekly"
              ? t("filter.prevWeek")
              : t("filter.prevMonth")}
        >
          <CaretLeft class="w-3.5 h-3.5" />
        </Button>

        <div
          class="px-3 h-7.5 bg-muted/40 border border-border rounded-lg inline-flex items-center gap-2 text-xs font-semibold text-foreground font-mono"
        >
          <CalendarBlank class="w-3.5 h-3.5 text-primary" />
          <span>{activeRange.label}</span>
        </div>

        <Button
          variant="outline"
          size="icon"
          class="h-7.5 w-7.5 rounded-lg border-border cursor-pointer hover:bg-muted"
          onclick={handleNext}
          aria-label={mode === "daily"
            ? t("filter.nextDay")
            : mode === "weekly"
              ? t("filter.nextWeek")
              : t("filter.nextMonth")}
        >
          <CaretRight class="w-3.5 h-3.5" />
        </Button>

        {#if !isCurrentRef}
          <Button
            variant="secondary"
            size="sm"
            class="h-7.5 px-2.5 text-xs rounded-lg cursor-pointer font-medium"
            onclick={handleJumpCurrent}
          >
            {mode === "daily"
              ? t("filter.today")
              : mode === "weekly"
                ? t("filter.thisWeek")
                : t("filter.thisMonth")}
          </Button>
        {/if}
      </div>

      {#if mode === "daily"}
        <div class="w-44">
          <DatePicker
            bind:value={dailyPickerValue}
            placeholder={t("filter.pickDate")}
            class="h-7.5 text-xs"
          />
        </div>
      {/if}
    </div>
  {:else if mode === "custom"}
    <!-- Sub-Row: Custom Range DatePickers -->
    <div
      class="pt-2 border-t border-border/60 flex flex-col sm:flex-row sm:items-center gap-2 text-xs"
    >
      <div class="flex items-center gap-2 flex-1">
        <span class="text-muted-foreground font-medium shrink-0"
          >{t("filter.startDate")}:</span
        >
        <DatePicker
          bind:value={customStartDate}
          placeholder={t("filter.startDate")}
          class="h-7.5 text-xs flex-1 max-w-[200px]"
        />
      </div>

      <div class="flex items-center gap-2 flex-1">
        <span class="text-muted-foreground font-medium shrink-0"
          >{t("filter.endDate")}:</span
        >
        <DatePicker
          bind:value={customEndDate}
          placeholder={t("filter.endDate")}
          class="h-7.5 text-xs flex-1 max-w-[200px]"
        />
      </div>

      {#if customStartDate || customEndDate}
        <Button
          variant="outline"
          size="sm"
          class="h-7.5 px-2 text-xs rounded-lg cursor-pointer text-muted-foreground hover:text-foreground"
          onclick={() => {
            customStartDate = "";
            customEndDate = "";
          }}
        >
          <X class="w-3 h-3 mr-1" />
          <span>{t("datePicker.clear")}</span>
        </Button>
      {/if}
    </div>
  {/if}
</div>
