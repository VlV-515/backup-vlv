<script lang="ts">
  import { app } from '../lib/app.svelte';
  import { count, day, size, t } from '../lib/i18n.svelte';
  import type { Backup } from '../lib/types';
  import History from './History.svelte';
  import NoBackups from './NoBackups.svelte';
  import Segmented from './Segmented.svelte';

  let list = $state<'backups' | 'history'>('backups');
  const what = ({ sections, bytes, place, encrypted }: Backup) =>
    [sections ? count('oneSection', 'sections', sections.length) : t('singleFile'), bytes ? size(bytes) : '', encrypted ? t('withPassword') : '', place].filter(Boolean).join(' · ');
</script>

<div class="page">
  <header>
    <div class="grow">
      <h1>{t('nav.backups')}</h1>
      <p class="muted">{app.backups ? count('backupsOne', 'backupsMany', app.backups.length) : t('looking')}</p>
    </div>
    <button class={app.backups?.length === 0 ? 'primary' : 'plain'} disabled={!app.idle} onclick={app.lookElsewhere}>{t('lookElsewhere')}</button>
  </header>
  <div class="bar">
    <Segmented label={t('nav.backups')} value={list} options={(['backups', 'history'] as const).map((value) => ({ value, label: t(`list.${value}`) }))} onchange={(value) => (list = value)} />
    <span class="small muted grow">{app.cleaned && list === 'backups' ? count('cleanedOne', 'cleanedMany', app.cleaned) : ''}</span>
    {#if list === 'backups' && app.backups?.length}<button class="quiet" disabled={!app.idle} onclick={() => app.askClean()}>{t('clean')}</button>{/if}
  </div>
  {#if list === 'backups'}<NoBackups />{:else}<History />{/if}
  {#if list === 'backups' && app.backups?.length}
    <ul class="card">
      {#each app.backups as one (one.id)}
        <li>
          <div class="grow">
            <b>{one.number ? t('numbered', { date: day(one.date), number: one.number }) : day(one.date)}</b>
            <div class="small muted cut">{what(one)}</div>
          </div>
          <button class="plain" onclick={() => app.showBackup(one.id)}>{t('show')}</button>
          <button class="plain" disabled={!app.idle} onclick={() => app.pick(one.id)}>{t('restore')}</button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .bar { display: flex; align-items: center; gap: 14px; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 10px; min-height: 64px; padding: 10px 16px; }
  b { color: var(--strong); }
  li .plain { height: 34px; padding: 0 14px; font-size: 14px; }
</style>
