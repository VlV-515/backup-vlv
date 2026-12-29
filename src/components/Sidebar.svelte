<script lang="ts">
  import { Archive, CircleArrowDown, HardDriveUpload, RotateCcw, Settings2 } from '@lucide/svelte';
  import { app, type Screen } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';

  const icons = { backup: HardDriveUpload, restore: RotateCcw, backups: Archive, settings: Settings2 };
</script>

{#snippet option(screen: Screen)}
  {const Icon = $derived(icons[screen])}
  <button aria-current={app.screen === screen ? 'page' : undefined} onclick={() => app.go(screen)}>
    <Icon size={18} /><span class="grow">{t(`nav.${screen}`)}</span>
    {#if screen === app.home && app.progress && app.running}<span class="small muted number">{Math.floor(app.progress.overall * 100)} %</span>{/if}
  </button>
{/snippet}

<aside>
  <div class="top" data-tauri-drag-region></div>
  <nav>
    {@render option('backup')}
    {@render option('restore')}
    {@render option('backups')}
    <div class="low">
      {#if app.update}
        <button class="update" onclick={() => (app.updating = true)}>
          <CircleArrowDown size={18} /><span class="grow">{t('updateTo', { version: app.update.version })}</span>
        </button>
      {/if}
      {@render option('settings')}
    </div>
  </nav>
</aside>

<style>
  aside { width: 206px; flex: none; display: flex; flex-direction: column; padding: 0 12px 14px; background: var(--panel); border-right: 1px solid var(--line); }
  .top { height: 56px; margin: 0 -12px; flex: none; }
  nav { flex: 1; display: flex; flex-direction: column; gap: 2px; }
  .low { display: grid; gap: 2px; margin-top: auto; }
  button { display: flex; align-items: center; gap: 11px; width: 100%; height: 38px; padding: 0 11px; text-align: left; font-weight: 550; }
  button :global(svg) { color: var(--muted); }
  button:hover { background: color-mix(in srgb, var(--raised) 55%, transparent); }
  .update, .update :global(svg) { color: var(--accent-ink); }
  button[aria-current] { background: var(--raised); color: var(--strong); }
  button[aria-current] :global(svg) { color: var(--accent-ink); }
</style>
