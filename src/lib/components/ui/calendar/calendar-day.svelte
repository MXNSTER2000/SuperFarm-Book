<script lang="ts">
	import { Calendar as CalendarPrimitive } from "bits-ui";
	import { cn } from "$lib/utils.js";

	let {
		ref = $bindable(null),
		class: className,
		...restProps
	}: CalendarPrimitive.DayProps = $props();
</script>

<CalendarPrimitive.Day
	bind:ref
	class={cn(
		"h-8 w-8 p-0 font-normal text-xs text-foreground inline-flex items-center justify-center rounded-lg transition-colors outline-none cursor-pointer",
		"hover:bg-muted hover:text-foreground",
		"focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-1",
		"data-selected:bg-primary data-selected:text-primary-foreground data-selected:hover:bg-primary/90 data-selected:font-semibold",
		"data-today:bg-accent data-today:text-accent-foreground data-today:font-bold",
		"data-outside-month:text-muted-foreground/30 data-outside-month:pointer-events-none",
		"data-disabled:text-muted-foreground/30 data-disabled:pointer-events-none",
		"data-unavailable:text-destructive/50 data-unavailable:line-through",
		className
	)}
	{...restProps}
/>
