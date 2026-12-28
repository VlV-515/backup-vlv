<script lang="ts">
  import { ArrowLeft, Check, ChevronRight, Minus, ShieldCheck, TriangleAlert, X } from '@lucide/svelte';
  import { app } from '../lib/app.svelte';
  import { clock, coded, count, duration, nameOf, size, t } from '../lib/i18n.svelte';
  import { ending, isDone, missing, stateText } from '../lib/report';
  import type { Outcome, Report } from '../lib/types';

  let { report }: { report: Report } = $props();
  const end = $derived(ending(report));
  const saved = $derived(report.sections.filter((one) => isDone(one.state)).length);
  const lost = $derived(missing(report));
</script>

{#snippet line(one: Outcome)}
  <span class="icon {one.state}">
    {#if one.state === 'warned'}<TriangleAlert size={18} />
    {:else if isDone(one.state)}<Check size={18} />
    {:else if one.state === 'failed'}<X size={18} />
    {:else}<Minus size={18} />{/if}
  </span>
  <b class="grow cut">{nameOf(one.id)}</b>
  <span class="small number {one.state}">{stateText(one, app.job)}{one.kept.length ? ` · ${t('setAside')}` : ''}{one.reason ? ` · ${coded(one.reason)}` : ''}</span>
{/snippet}

<div class="page">
  <header>
    <button class="square" aria-label={t('back')} title={t('back')} onclick={app.close}><ArrowLeft size={20} /></button>
    <div class="grow">
      <h1>{t(`done.${app.job}.${end}`)}</h1>
      <p class="muted number">{t('times', { start: clock(report.started), end: clock(report.ended), time: duration(report.ended - report.started) })}</p>
    </div>
    {#if lost.length}<button class={report.folder ? 'plain' : 'primary'} onclick={() => app.retry(lost)}>{t('retry')}</button>{/if}
    {#if report.folder}<button class="primary" onclick={app.openFolder}>{t('openFolder')}</button>{/if}
  </header>
  {#if report.folder}
    <div class="summary">
      <ShieldCheck size={22} />
      <div class="grow">
        {#if app.job === 'backup'}
          <b>{count('verifiedOne', 'verifiedMany', saved)}</b>
          <div class="small muted cut selectable">{t('shrank', { size: size(report.bytes), archived: size(report.archived), folder: report.folder })}</div>
          {#if report.noApp}<div class="small warn">{t('noApp')}</div>{/if}
        {:else}
          <b>{app.job === 'check' ? count('checkedOne', 'checkedMany', saved) : count('restoredOne', 'restoredMany', saved)}</b>
          {#if report.folder !== '~'}<div class="small muted cut selectable">{report.folder}</div>{/if}
          {#if report.brewfile}<div class="small">{t('brewHint')} <code class="selectable">brew bundle --file={app.elsewhere ? 'Brewfile' : '~/Brewfile'}</code></div>{/if}
        {/if}
      </div>
    </div>
  {/if}
  <ul class="card">
    {#each report.sections as one (one.id)}
      <li>
        {#if one.state === 'warned' || one.kept.length || one.leftOut}
          <details>
            <summary>{@render line(one)}<span class="arrow"><ChevronRight size={16} /></span></summary>
            <div class="notes small">
              {#if one.noBrewfile}<p>{t('noBrewfile')}</p>{/if}
              {#if one.leftOut}<p>{count('leftOutOne', 'leftOutMany', one.leftOut)}</p>{/if}
              {#if one.kept.length}
                <p>{t('keptTitle')}</p>
                {#each one.kept as path (path)}<div class="muted selectable path">{path}</div>{/each}
              {/if}
              {#if one.noteCount}
                <p>{app.job === 'backup' ? count('unreadOne', 'unreadMany', one.noteCount) : count('unrestoredOne', 'unrestoredMany', one.noteCount)}</p>
                {#each one.notes as note, index (index)}<div class="muted selectable path">{note}</div>{/each}
                {#if one.noteCount > one.notes.length}<p>{t('more', { count: one.noteCount - one.notes.length })}</p>{/if}
              {/if}
            </div>
          </details>
        {:else}
          <div class="line" title={one.detail || undefined}>
            {@render line(one)}
            {#if one.reason === 'denied'}<button class="plain" onclick={() => app.openPage('disk_access')}>{t('allow')}</button>{/if}
          </div>
        {/if}
      </li>
    {/each}
  </ul>
</div>

<style>
  header .square { margin: 0 -4px 0 -8px; }
  .summary { display: flex; align-items: center; gap: 14px; min-height: 68px; padding: 12px 16px; border-radius: 12px; background: var(--block); }
  .summary :global(svg) { color: var(--good); }
  .summary b { color: var(--strong); }
  ul { margin: 0; padding: 0; list-style: none; overflow: hidden; }
  .line, summary { display: flex; align-items: center; gap: 13px; min-height: 46px; padding: 0 16px; }
  summary { list-style: none; cursor: pointer; }
  summary::-webkit-details-marker { display: none; }
  summary:hover { background: var(--block); }
  summary:focus-visible { outline-offset: -2px; }
  .arrow { display: flex; color: var(--muted); transition: rotate 0.12s; }
  details[open] .arrow { rotate: 90deg; }
  .notes { display: grid; gap: 4px; padding: 4px 16px 14px 47px; }
  code { white-space: nowrap; }
  .path { overflow-wrap: anywhere; }
  .icon { display: flex; }
  .skipped, .cancelled { color: var(--muted); }
  .warned { color: var(--accent-ink); }
  .verified, .restored, .good { color: var(--good); }
  .failed { color: var(--danger); }
  .line .plain { height: 30px; padding: 0 12px; font-size: 13px; }
</style>
