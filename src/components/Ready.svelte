<script lang="ts">
  import { Check, Plus, X } from '@lucide/svelte';
  import { app } from '../lib/app.svelte';
  import { aboutOf, ago, count, nameOf, size, t } from '../lib/i18n.svelte';
  import DestinationCard from './DestinationCard.svelte';
  import SectionIcon from './SectionIcon.svelte';

  const about = $derived(
    [
      count('oneSection', 'sections', app.chosen.length),
      app.encrypts ? t('withPassword') : '',
      app.measuring ? t('measuring') : '',
      app.lastBackup === null ? t('noBackup') : t('lastBackup', { when: ago(app.lastBackup) }),
    ].filter(Boolean).join(' · '),
  );
</script>

<div class="page">
  <header>
    <div class="grow">
      <h1 class="number">{app.chosen.length ? t('toBackUp', { size: size(app.bytes) }) : t('nothingSelected')}</h1>
      <p class="muted">{about}</p>
    </div>
    <button class="plain" onclick={app.toggleAll}>{t(app.chosen.length === app.sections.length ? 'selectNone' : 'selectAll')}</button>
    {#if app.destination === null}
      <button class="primary" onclick={app.choose}>{t('chooseTitle')}</button>
    {:else}
      <button class="primary" disabled={!app.ready} onclick={() => app.backUp()}>{t('backUp')}</button>
    {/if}
  </header>
  {#if app.destination}<DestinationCard place={app.destination} />{/if}
  <ul class="card checks">
    {#each app.sections as id (id)}
      {const size_ = $derived(app.sizes[id])}
      <li>
        <label>
          <input type="checkbox" checked={app.chosen.includes(id)} onchange={() => app.toggle(id)} />
          <span class="box"><Check size={14} strokeWidth={3} /></span>
          <span class="icon"><SectionIcon of={id} /></span>
          <b>{nameOf(id)}</b>
        </label>
        {#if id === 'brave' && app.open.brave}
          <span class="small warn grow cut">{t('braveOpen')}</span>
          <button class="plain" onclick={() => app.quitProgram('brave')}>{t('quitBrave')}</button>
        {:else if size_?.denied}
          <span class="small warn grow cut">{t('needsAccess')}</span>
          <button class="plain" onclick={() => app.openPage('disk_access')}>{t('allow')}</button>
        {:else}
          <span class="small muted grow cut">{aboutOf(id)}</span>
        {/if}
        {#if id.startsWith('own:')}
          <button class="square" aria-label={t('removeFolder')} title={t('removeFolder')} onclick={() => app.removeFolder(id)}><X size={16} /></button>
        {/if}
        <span class="amount number muted">{size_ ? size(size_.bytes) : '…'}</span>
      </li>
    {/each}
    <li>
      <button class="add" onclick={app.addFolder}><Plus size={18} /><b>{t('addFolder')}</b><span class="small muted">{t('addFolderText')}</span></button>
    </li>
  </ul>
</div>

<style>
  .square { position: relative; }
  .add { position: absolute; inset: 0; display: flex; align-items: center; gap: 13px; padding: 0 16px 0 17px; border-radius: 0; text-align: left; }
  .add > :global(svg) { color: var(--accent-ink); }
  .add:focus-visible { outline-offset: -2px; }
</style>
