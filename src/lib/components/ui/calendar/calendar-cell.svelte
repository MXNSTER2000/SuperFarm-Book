<script lang="ts">
	import { Calendar as CalendarPrimitive } from "bits-ui";
	import { cn } from "$lib/utils.js";

	let {
		ref = $bindable(null),
		class: className,
		date,
		month,
		...restProps
	}: CalendarPrimitive.CellProps = $props();
</script>

<CalendarPrimitive.Cell
	bind:ref
	{date}
	{month}
	class={cn(
		"relative p-0 text-center text-xs focus-within:relative focus-within:z-20 [&:has([data-selected])]:bg-accent/40 first:[&:has([data-selected])]:rounded-l-lg last:[&:has([data-selected])]:rounded-r-lg",
		className
	)}
	{...restProps}
/>
