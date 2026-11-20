<script lang="ts">
  import * as Popover from "$lib/components/ui/popover/index.js";
  import { Calendar } from "$lib/components/ui/calendar/index.js";
  import { buttonVariants } from "$lib/components/ui/button/button.svelte";
  import { CalendarBlank } from "phosphor-svelte";
  import { parseDate, type DateValue, today, getLocalTimeZone } from "@internationalized/date";
  import { cn } from "$lib/utils.js";

  let {
    id = undefined,
    value = $bindable(""),
    placeholder = "Select date",
    disabled = false,
    class: className = "",
  }: {
    id?: string;
    value?: string;
    placeholder?: string;
    disabled?: boolean;
    class?: string;
  } = $props();

  let open = $state(false);

  // Convert string (YYYY-MM-DD) to DateValue safely
  let calendarValue = $derived.by<DateValue | undefined>(() => {
    if (!value) return undefined;
    try {
      return parseDate(value.slice(0, 10));
    } catch {
      return undefined;
    }
  });

  function handleSelect(val: DateValue | undefined) {
    if (val) {
      value = val.toString();
    } else {
      value = "";
    }
    open = false;
  }

  function handleSelectToday() {
    const t = today(getLocalTimeZone());
    value = t.toString();
    open = false;
  }

  function handleClear() {
    value = "";
    open = false;
  }

  // Format date for display
  let formattedDisplay = $derived.by(() => {
    if (!value) return null;
    try {
      const parts = value.slice(0, 10).split("-");
      if (parts.length === 3) {
        const year = parseInt(parts[0], 10);
        const month = parseInt(parts[1], 10) - 1;
        const day = parseInt(parts[2], 10);
        const d = new Date(year, month, day);
        return d.toLocaleDateString("en-US", {
          month: "short",
          day: "numeric",
          year: "numeric",
        });
      }
      return value;
    } catch {
      return value;
    }
  });
</script>

<Popover.Root bind:open>
  <Popover.Trigger
    {id}
    {disabled}
    class={cn(
      buttonVariants({ variant: "outline" }),
      "w-full justify-start text-left font-normal h-9 px-3 rounded-lg border-border bg-background hover:bg-muted/40 text-xs transition-colors cursor-pointer",
      !value && "text-muted-foreground",
      disabled && "opacity-50 pointer-events-none",
      className
    )}
  >
    <CalendarBlank class="size-3.5 mr-2 shrink-0 text-muted-foreground" />
    <span class="truncate">
      {formattedDisplay ?? placeholder}
    </span>
  </Popover.Trigger>
  <Popover.Content
    align="start"
    sideOffset={4}
    class="w-auto p-0 border border-border rounded-xl shadow-xl z-50 bg-popover"
  >
    <Calendar
      type="single"
      value={calendarValue}
      onValueChange={handleSelect}
      class="border-0 shadow-none"
    />
    <div class="px-3 pb-3 pt-1 border-t border-border flex items-center justify-between text-xs">
      <button
        type="button"
        onclick={handleClear}
        class="text-muted-foreground hover:text-foreground text-[11px] font-medium transition-colors cursor-pointer"
      >
        Clear
      </button>
      <button
        type="button"
        onclick={handleSelectToday}
        class="text-primary hover:underline text-[11px] font-medium transition-colors cursor-pointer"
      >
        Today
      </button>
    </div>
  </Popover.Content>
</Popover.Root>
