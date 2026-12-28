<script lang="ts">
  import { Archive, Check, ChevronRight } from '@lucide/svelte';
  import { app } from '../lib/app.svelte';
  import { count, day, size, t } from '../lib/i18n.svelte';
  import NoBackups from './NoBackups.svelte';
  import SectionIcon from './SectionIcon.svelte';
  import Segmented from './Segmented.svelte';

  const backup = $derived(app.picked);
  const none = $derived(!app.wanted.length || !app.idle);
  const bytes = $derived((backup?.sections ?? []).reduce((sum, one) => sum + (app.wanted.includes(one.id) ? (one.bytes ?? 0) : 0), 0));
  const name = $derived(backup ? (backup.number ? t('numbered', { date: day(backup.date), number: backup.number }) : day(backup.date)) : '');
</script>

<div class="page">
  <header>
    <div class="grow">
      <h1>{app.wanted.length ? count('oneSection', 'sections', app.wanted.length) : backup?.sections ? t('nothingSelected') : t('nav.restore')}</h1>
      <p class="muted">{app.backups ? (bytes ? size(bytes) : '') : t('looking')}</p>
    </div>
    {#if backup?.sections}
      <button class="plain" onclick={app.toggleAllWanted}>{t(app.wanted.length === backup.sections.length ? 'selectNone' : 'selectAll')}</button>
      <button class="plain" disabled={none} title={t('onlyCheckTitle')} onclick={() => app.restore('check')}>{t('onlyCheck')}</button>
      <button class="primary" disabled={none} onclick={app.askRestore}>{t('restore')}</button>
    {/if}
  </header>
  <NoBackups />
  {#if backup}
    <div class="place">
      <Archive size={20} />
      <div class="grow">
        <button class="opener cut" onclick={() => app.go('backups')}>{name}</button>
        <div class="small muted cut">{[backup.place, backup.bytes ? size(backup.bytes) : ''].filter(Boolean).join(' · ')}</div>
      </div>
      <span class="small muted">{t('change')}</span><ChevronRight size={16} />
    </div>
    {#if !backup.sections}
      <div class="card">
        <div class="row">
          <div class="grow"><b>{t('oneFileTitle')}</b><div class="small muted">{t('oneFileText')}</div></div>
          {#if app.reading === null}
            <button class="primary" disabled={!app.idle} onclick={app.readBackup}>{t('readIt')}</button>
          {:else}
            <span class="muted number">{t('readingIt', { percent: Math.floor(app.reading * 100) })}</span>
            <button class="plain" disabled={app.cancelling} onclick={app.cancel}>{t(app.cancelling ? 'cancelling' : 'cancel')}</button>
          {/if}
        </div>
      </div>
    {:else}
      <div class="card">
        <div class="row">
          <div class="grow"><b>{t('whereTitle')}</b><div class="small muted cut">{app.elsewhere ? app.target : t('whereHome')}</div></div>
          <Segmented label={t('whereTitle')} value={app.elsewhere ? 'other' : 'home'} options={[{ value: 'home', label: t('thisMac') }, { value: 'other', label: t('anotherFolder') }]} onchange={(where) => app.setElsewhere(where === 'other')} />
        </div>
        <div class="row">
          <div class="grow"><b>{t('existingTitle')}</b><div class="small muted">{t(`modeText.${app.mode}`)}</div></div>
          <Segmented label={t('existingTitle')} value={app.mode} options={(['replace', 'merge'] as const).map((value) => ({ value, label: t(`mode.${value}`) }))} onchange={(mode) => (app.mode = mode)} />
        </div>
      </div>
      <ul class="card checks">
        {#each backup.sections as { id, bytes } (id)}
          <li>
            <label>
              <input type="checkbox" checked={app.wanted.includes(id)} onchange={() => app.toggleWanted(id)} />
              <span class="box"><Check size={14} strokeWidth={3} /></span>
              <span class="icon"><SectionIcon of={id} /></span>
              <b>{t(`section.${id}`)}</b>
            </label>
            {#if id === 'brave' && app.open.brave && !app.elsewhere}
              <span class="small warn grow cut">{t('braveOpen')}</span>
              <button class="plain" onclick={() => app.quitProgram('brave')}>{t('quitBrave')}</button>
            {:else if id === 'claude' && app.open.claude && !app.elsewhere}
              <span class="small warn grow cut">{t('claudeOpen')}</span>
              <button class="plain" onclick={() => app.quitProgram('claude')}>{t('quitClaude')}</button>
            {:else if id === 'claude' && app.open.claudeCode && !app.elsewhere}
              <span class="small warn grow cut">{t('claudeCodeOpen')}</span>
            {:else}
              <span class="small muted grow cut">{t(`about.${id}`)}</span>
            {/if}
            <span class="amount number muted">{bytes === null ? '' : size(bytes)}</span>
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
</div>

<style>
  .row { display: flex; align-items: center; gap: 12px; min-height: 64px; padding: 10px 16px; }
  .row b { color: var(--strong); }
</style>
