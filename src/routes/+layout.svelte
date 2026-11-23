<script lang="ts">
  import '../app.css';
  import { theme } from '$lib/theme.svelte.js';
  import { scale } from '$lib/scale.svelte.js';
  import { i18n } from '$lib/i18n/index.svelte.js';
  import * as Tooltip from '$lib/components/ui/tooltip/index.js';
  import { onMount } from 'svelte';

  let { children } = $props();

  onMount(() => {
    theme.init();
    scale.init();
    i18n.init();
  });
</script>

<Tooltip.Provider delayDuration={200}>
  <div class="min-h-screen w-full bg-background text-foreground flex flex-col font-sans selection:bg-primary/20 selection:text-primary">
    {@render children()}
  </div>
</Tooltip.Provider>
