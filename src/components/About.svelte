<script lang="ts">
  import { ArrowUpRight } from '@lucide/svelte';
  import { version } from '../../package.json';
  import { app } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';
  import Mark from './Mark.svelte';

  const links = $derived([
    { page: 'project', label: 'GitHub' },
    { page: 'sourceforge', label: 'SourceForge' },
    { page: 'author', label: t('link.author') },
    { page: 'license', label: t('link.license') },
  ] as const);
</script>

<div class="about">
  <Mark size={132} />
  <h1>Backup vlv</h1>
  <p class="muted selectable">{t('version')} {version}</p>
  <p class="tagline">{t('tagline')}</p>
  <div class="card">
    {#each links as link (link.page)}
      <button onclick={() => app.openPage(link.page)}><span>{link.label}</span><ArrowUpRight size={15} /></button>
    {/each}
  </div>
  <p class="by small muted">{t('by')}</p>
</div>

<style>
  .about { display: flex; flex-direction: column; align-items: center; text-align: center; }
  h1 { margin: 6px 0 2px; font-size: 32px; }
  .tagline { margin: 14px 0 24px; font-size: 16px; }
  .card { width: 440px; overflow: hidden; }
  button { display: flex; align-items: center; justify-content: space-between; width: 100%; height: 44px; padding: 0 16px; border-radius: 0; }
  button:hover { background: var(--raised); }
  button:focus-visible { outline-offset: -2px; }
  button :global(svg) { color: var(--muted); }
  .by { margin-top: 22px; }
</style>
