<script lang="ts">
  import { TriangleAlert, X } from '@lucide/svelte';
  import { app } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';

  let { error }: { error: { text: string; detail: string } } = $props();
</script>

<div class="notice" role="alert">
  <TriangleAlert size={18} />
  <div class="grow">
    <p>{error.text}</p>
    {#if error.detail}<p class="detail small muted selectable">{error.detail}</p>{/if}
  </div>
  <button class="square" aria-label={t('close')} onclick={app.dismiss}><X size={16} /></button>
</div>

<style>
  .notice { position: fixed; right: 24px; bottom: 24px; z-index: 5; display: flex; align-items: center; gap: 12px; max-width: 480px; padding: 10px 8px 10px 16px; background: var(--raised); border: 1px solid var(--danger); border-radius: 12px; box-shadow: 0 12px 40px #00000060; }
  .notice > :global(svg) { color: var(--danger); }
  p { font-weight: 550; }
  .detail { font-weight: 400; max-height: 80px; overflow-y: auto; overflow-wrap: anywhere; }
</style>
