<script lang="ts">
	import { Select as SelectPrimitive } from "bits-ui";
	import { CheckIcon as Check } from "phosphor-svelte";
	import { cn, type WithoutChild } from "$lib/utils.js";

	let {
		ref = $bindable(null),
		class: className,
		value,
		label,
		disabled,
		children,
		...restProps
	}: WithoutChild<SelectPrimitive.ItemProps> = $props();
</script>

<SelectPrimitive.Item
	bind:ref
	data-slot="select-item"
	{value}
	{label}
	{disabled}
	class={cn(
		"data-highlighted:bg-accent data-highlighted:text-accent-foreground relative flex w-full cursor-pointer select-none items-center rounded-lg py-1.5 pl-2 pr-8 text-xs outline-none data-disabled:pointer-events-none data-disabled:opacity-50",
		className
	)}
	{...restProps}
>
	{#snippet children(props)}
		<span class="absolute right-2 flex size-3.5 items-center justify-center">
			{#if props.selected}
				<Check class="size-3.5 text-primary" />
			{/if}
		</span>
		{@render children?.(props)}
	{/snippet}
</SelectPrimitive.Item>
