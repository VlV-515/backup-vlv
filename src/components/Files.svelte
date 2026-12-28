<script lang="ts">
  import { ArrowLeft, Check, ChevronRight, File, Folder, Search } from '@lucide/svelte';
  import { app } from '../lib/app.svelte';
  import { count, nameOf, t } from '../lib/i18n.svelte';
  import type { Entry, Files, Section } from '../lib/types';
  import RestoreOptions from './RestoreOptions.svelte';

  let { files }: { files: { section: Section; page: Files; trail: Entry[]; words: string } } = $props();
  const chosen = $derived(new Set(app.chosenFiles.map((one) => one.index)));
  /** tar writes the accents apart from their letter. */
  const shown = (name: string) => name.normalize('NFC');
</script>

<div class="page">
  <header>
    <button class="square" aria-label={t('back')} title={t('back')} onclick={app.closeFiles}><ArrowLeft size={20} /></button>
    <div class="grow">
      <h1 class="cut">{t('filesOf', { name: nameOf(files.section) })}</h1>
      <p class="muted cut">{chosen.size ? `${count('filesOne', 'filesMany', chosen.size)}: ${app.chosenFiles.map((one) => shown(one.name)).join(', ')}` : t('noFiles')}</p>
    </div>
    <button class="primary" disabled={!chosen.size || !app.idle} onclick={app.askRestore}>{t('restore')}</button>
  </header>
  <RestoreOptions />
  <div class="bar">
    <nav class="grow">
      <button class="quiet" onclick={() => app.browse([])}>{nameOf(files.section)}</button>
      {#each files.trail as folder, index (folder.index)}
        <ChevronRight size={14} /><button class="quiet cut" onclick={() => app.browse(files.trail.slice(0, index + 1))}>{shown(folder.name)}</button>
      {/each}
    </nav>
    <label class="search">
      <Search size={16} />
      <input type="search" aria-label={t('search')} placeholder={t('search')} value={files.words} oninput={(event) => app.browse([], event.currentTarget.value)} />
    </label>
  </div>
  <ul class="card checks">
    {#each files.page.entries as entry (entry.index)}
      <li>
        <label>
          <input type="checkbox" checked={chosen.has(entry.index)} onchange={() => app.toggleFile(entry)} />
          <span class="box"><Check size={14} strokeWidth={3} /></span>
          <span class="icon">{#if entry.folder}<Folder size={18} />{:else}<File size={18} />{/if}</span>
          <b class="cut">{shown(entry.name)}</b>
        </label>
        <span class="small muted grow cut">{files.words ? shown(entry.inside) : ''}</span>
        {#if entry.folder}
          <button class="square" aria-label={t('openFolderOf', { name: shown(entry.name) })} title={t('openFolderOf', { name: shown(entry.name) })} onclick={() => app.browse(files.words ? [entry] : [...files.trail, entry])}><ChevronRight size={18} /></button>
        {/if}
      </li>
    {:else}
      <li class="muted">{t(files.words ? 'nothingFound' : 'emptyFolder')}</li>
    {/each}
  </ul>
  {#if files.page.more}<p class="small muted">{t('more', { count: files.page.more })}</p>{/if}
</div>

<style>
  header .square { margin: 0 -4px 0 -8px; }
  .bar, nav, .search { display: flex; align-items: center; }
  .bar { gap: 14px; }
  nav > :global(svg) { color: var(--muted); }
  .search { gap: 8px; width: 220px; flex: none; height: 36px; padding: 0 12px; border-radius: 9px; background: var(--raised); color: var(--muted); }
  .search:focus-within { outline: 2px solid var(--accent); }
  .search input { flex: 1; border: 0; outline: none; background: none; color: var(--ink); -webkit-appearance: none; appearance: none; }
  .search input::placeholder { color: var(--muted); }
  li label { flex: 0 1 auto; }
  li .square { position: relative; }
</style>
