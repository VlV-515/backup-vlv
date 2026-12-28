<script lang="ts">
  import { Check } from '@lucide/svelte';
  import { app } from '../lib/app.svelte';
  import { ago, count, size, t } from '../lib/i18n.svelte';
  import DestinationCard from './DestinationCard.svelte';
  import SectionIcon from './SectionIcon.svelte';

  const about = $derived(
    [
      count('oneSection', 'sections', app.chosen.length),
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
  <DestinationCard />
  <ul class="card">
    {#each app.sections as id (id)}
      {const size_ = $derived(app.sizes[id])}
      <li>
        <label>
          <input type="checkbox" checked={app.chosen.includes(id)} onchange={() => app.toggle(id)} />
          <span class="box"><Check size={14} strokeWidth={3} /></span>
          <span class="icon"><SectionIcon of={id} /></span>
          <b>{t(`section.${id}`)}</b>
        </label>
        {#if id === 'brave' && app.braveOpen}
          <span class="small warn grow cut">{t('braveOpen')}</span>
          <button class="plain" onclick={app.quitBrave}>{t('quitBrave')}</button>
        {:else if size_?.denied}
          <span class="small warn grow cut">{t('needsAccess')}</span>
          <button class="plain" onclick={() => app.openPage('disk_access')}>{t('allow')}</button>
        {:else}
          <span class="small muted grow cut">{t(`about.${id}`)}</span>
        {/if}
        <span class="size number muted">{size_ ? size(size_.bytes) : '…'}</span>
      </li>
    {/each}
  </ul>
</div>

<style>
  ul { margin: 0; padding: 0; list-style: none; overflow: hidden; }
  li { position: relative; display: flex; align-items: center; gap: 12px; height: 46px; padding: 0 16px; }
  li:hover { background: var(--block); }
  label { display: flex; align-items: center; gap: 13px; flex: none; cursor: pointer; }
  /* The whole row checks it. */
  label::after { content: ''; position: absolute; inset: 0; }
  input { position: absolute; opacity: 0; pointer-events: none; }
  .box { display: grid; place-items: center; width: 20px; height: 20px; border: 1.5px solid var(--edge); border-radius: 6px; color: transparent; }
  input:checked + .box { background: var(--accent); border-color: var(--accent); color: var(--on-accent); }
  li:has(input:focus-visible) { outline: 2px solid var(--accent); outline-offset: -2px; }
  .icon { display: flex; color: var(--muted); }
  li .plain { position: relative; height: 30px; padding: 0 12px; font-size: 13px; }
  .size { width: 76px; flex: none; text-align: right; }
</style>
