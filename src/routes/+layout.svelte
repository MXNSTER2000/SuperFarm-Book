<script lang="ts">
  import '../app.css';
  import { theme } from '$lib/theme.svelte.js';
  import { onMount } from 'svelte';

  let { children } = $props();

  onMount(() => {
    theme.init();
  });
</script>

<div class="min-h-screen w-full bg-background text-foreground flex flex-col font-sans selection:bg-primary/20 selection:text-primary">
  {@render children()}
</div>
