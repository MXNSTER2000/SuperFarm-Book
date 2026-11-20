<script lang="ts">
	import { Select as SelectPrimitive } from "bits-ui";
	import type { Snippet } from "svelte";

	let {
		open = $bindable(false),
		value = $bindable(),
		onValueChange,
		children,
		...restProps
	}: {
		open?: boolean;
		value?: string;
		onValueChange?: (val: string) => void;
		children?: Snippet;
		[key: string]: any;
	} = $props();
</script>

<SelectPrimitive.Root bind:open bind:value {onValueChange} type="single" {...restProps}>
	{@render children?.()}
</SelectPrimitive.Root>
