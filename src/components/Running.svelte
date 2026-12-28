<script lang="ts">
  import { ArrowUp, Check, Minus, TriangleAlert, X } from '@lucide/svelte';
  import { app } from '../lib/app.svelte';
  import { duration, size, t } from '../lib/i18n.svelte';
  import SectionIcon from './SectionIcon.svelte';

  const progress = $derived(app.progress);
  const percent = $derived(Math.floor((progress?.overall ?? 0) * 100));
  const times = $derived(
    progress
      ? [
          t('elapsed', { time: duration(progress.elapsed) }),
          progress.remaining === null ? '' : t('remaining', { time: duration(progress.remaining) }),
          progress.rate === null ? '' : `${size(progress.rate)}/s`,
        ].filter(Boolean).join(' · ')
      : ' ',
  );
</script>

<div class="page">
  <header>
    <div class="grow">
      <h1 class="number">{progress ? t('backingUp', { percent }) : t('preparing')}</h1>
      <p class="muted number">{times}</p>
    </div>
    <button class="plain" disabled={app.cancelling} onclick={app.cancel}>{t(app.cancelling ? 'cancelling' : 'cancel')}</button>
  </header>
  <div class="meter" role="progressbar" aria-label={t('nav.backup')} aria-valuenow={percent} aria-valuemin="0" aria-valuemax="100"><i style:width="{(progress?.overall ?? 0) * 100}%"></i></div>
  <ul class="card">
    {#each progress?.sections ?? [] as one (one.id)}
      {const busy = $derived(one.state === 'packing' || one.state === 'verifying')}
      <li class={{ busy }}>
        <span class="icon {one.state}">
          {#if busy}<ArrowUp size={18} />
          {:else if one.state === 'verified'}<Check size={18} />
          {:else if one.state === 'warned'}<TriangleAlert size={18} />
          {:else if one.state === 'failed'}<X size={18} />
          {:else if one.state === 'skipped'}<Minus size={18} />
          {:else}<SectionIcon of={one.id} />{/if}
        </span>
        <b class="grow cut">{t(`section.${one.id}`)}</b>
        <span class="small number {one.state}">{t(`state.${one.state}`, { percent: Math.floor((progress?.part ?? 0) * 100), size: size(one.archived) })}</span>
        <span class="size number muted">{size(app.sizes[one.id]?.bytes ?? 0)}</span>
      </li>
    {/each}
  </ul>
</div>

<style>
  .meter { height: 8px; flex: none; border-radius: 9px; background: var(--raised); overflow: hidden; }
  .meter i { display: block; height: 100%; border-radius: 9px; background: var(--accent); transition: width 0.2s linear; }
  @media (prefers-reduced-motion: reduce) { .meter i { transition: none; } }
  ul { margin: 0; padding: 0; list-style: none; overflow: hidden; }
  li { display: flex; align-items: center; gap: 13px; height: 46px; padding: 0 16px; }
  .busy { background: var(--block); }
  .icon { display: flex; }
  .waiting, .skipped, .cancelled { color: var(--muted); }
  .packing, .verifying, .warned { color: var(--accent-ink); }
  .verified { color: var(--good); }
  .failed { color: var(--danger); }
  .size { width: 76px; flex: none; text-align: right; }
</style>
