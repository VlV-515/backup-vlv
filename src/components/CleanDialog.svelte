<script lang="ts">
  import { app } from '../lib/app.svelte';
  import { day, size, t } from '../lib/i18n.svelte';
  import type { Backup } from '../lib/types';
  import Segmented from './Segmented.svelte';

  let { old, keep }: { old: Backup[]; keep: number } = $props();
  let dialog: HTMLDialogElement;
  $effect(() => dialog.showModal());
  const total = $derived(old.reduce((sum, one) => sum + one.bytes, 0));
</script>

<dialog bind:this={dialog} aria-labelledby="cleaning" onclose={() => (app.cleaning = null)}>
  <h2 id="cleaning">{t('cleanTitle')}</h2>
  <div class="keep">
    <span class="grow">{t('cleanKeep')}</span>
    <Segmented label={t('cleanKeep')} value={keep} options={[1, 2, 3, 5].map((value) => ({ value, label: String(value) }))} onchange={app.askClean} />
  </div>
  <p class="muted">{old.length ? t('cleanText', { size: size(total) }) : t('cleanNothing')}</p>
  {#if old.length}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <ul class="small" tabindex="0" aria-labelledby="cleaning">
      {#each old as one (one.id)}
        <li><span class="grow cut">{one.number ? t('numbered', { date: day(one.date), number: one.number }) : day(one.date)} · {one.place}</span><span class="number muted">{size(one.bytes)}</span></li>
      {/each}
    </ul>
  {/if}
  <div class="buttons">
    <!-- svelte-ignore a11y_autofocus -->
    <button class="plain" autofocus onclick={() => dialog.close()}>{t(old.length ? 'cancel' : 'close')}</button>
    {#if old.length}<button class="danger" onclick={app.clean}>{t('toTrash')}</button>{/if}
  </div>
</dialog>

<style>
  .keep { display: flex; align-items: center; gap: 12px; margin: 14px 0; }
  ul { max-height: 170px; margin: 12px 0 0; padding: 10px 14px; overflow-y: auto; list-style: none; border-radius: 10px; background: var(--block); }
  li { display: flex; gap: 12px; }
</style>
