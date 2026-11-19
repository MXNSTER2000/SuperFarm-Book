<script lang="ts">
  import '../app.css';
  let { children } = $props();
</script>

<div class="min-h-screen w-full bg-background text-foreground flex flex-col font-sans selection:bg-primary/20 selection:text-primary">
  {@render children()}
</div>
