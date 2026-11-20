<script lang="ts">
	import { Calendar as CalendarPrimitive } from "bits-ui";
	import { cn } from "$lib/utils.js";
	import { CaretRight } from "phosphor-svelte";

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: CalendarPrimitive.NextButtonProps = $props();
</script>

<CalendarPrimitive.NextButton
	bind:ref
	class={cn(
		"h-7 w-7 bg-transparent p-0 text-muted-foreground hover:text-foreground hover:bg-muted inline-flex items-center justify-center rounded-lg border border-border transition-colors cursor-pointer disabled:opacity-30 disabled:pointer-events-none",
		className
	)}
	{...restProps}
>
	{#if children}
		{@render children()}
	{:else}
		<CaretRight class="size-3.5" />
	{/if}
</CalendarPrimitive.NextButton>
