<script lang="ts">
  import { HardDriveUpload, Settings2 } from '@lucide/svelte';
  import { app } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';

  const icons = { backup: HardDriveUpload, settings: Settings2 };
</script>

{#snippet option(screen: 'backup' | 'settings')}
  {const Icon = $derived(icons[screen])}
  <button aria-current={app.screen === screen ? 'page' : undefined} onclick={() => (app.screen = screen)}>
    <Icon size={18} /><span class="grow">{t(`nav.${screen}`)}</span>
    {#if screen === 'backup' && app.progress && app.running}<span class="small muted number">{Math.floor(app.progress.overall * 100)} %</span>{/if}
  </button>
{/snippet}

<aside>
  <div class="top" data-tauri-drag-region></div>
  <nav>
    {@render option('backup')}
    <div class="low">{@render option('settings')}</div>
  </nav>
</aside>

<style>
  aside { width: 206px; flex: none; display: flex; flex-direction: column; padding: 0 12px 14px; background: var(--panel); border-right: 1px solid var(--line); }
  .top { height: 56px; margin: 0 -12px; flex: none; }
  nav { flex: 1; display: flex; flex-direction: column; }
  .low { margin-top: auto; }
  button { display: flex; align-items: center; gap: 11px; width: 100%; height: 38px; padding: 0 11px; text-align: left; font-weight: 550; }
  button :global(svg) { color: var(--muted); }
  button:hover { background: color-mix(in srgb, var(--raised) 55%, transparent); }
  button[aria-current] { background: var(--raised); color: var(--strong); }
  button[aria-current] :global(svg) { color: var(--accent-ink); }
</style>
