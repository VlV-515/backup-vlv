<script lang="ts">
  import type { Snippet } from 'svelte';
  import Mark from './Mark.svelte';
  let { title, children }: { title: string; children: Snippet } = $props();
</script>

<div class="hero">
  <Mark size={260} />
  <div class="grow body">
    <h1>{title}</h1>
    {@render children()}
  </div>
</div>

<style>
  .hero { height: 100%; display: flex; align-items: center; gap: 48px; padding: 0 64px; }
  .body { max-height: 100%; overflow-y: auto; padding: 32px 4px; }
  h1 { font-size: 50px; line-height: 1.06; letter-spacing: -0.025em; }
</style>
