<script lang="ts">
  import { app } from '../lib/app.svelte';
  import { count, t } from '../lib/i18n.svelte';
  import type { Existing } from '../lib/types';

  let { there }: { there: Existing[] } = $props();
  let dialog: HTMLDialogElement;
  $effect(() => dialog.showModal());
</script>

<dialog bind:this={dialog} aria-labelledby="confirming" onclose={() => (app.confirming = null)}>
  <h2 id="confirming">{app.files ? count('confirmFilesOne', 'confirmFilesMany', app.chosenFiles.length) : count('confirmOne', 'confirmMany', app.wanted.length)}</h2>
  <p class="muted">{t(!there.length ? 'confirmNew' : app.mode === 'merge' ? 'confirmMerge' : 'confirmReplace')}</p>
  {#if there.length}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <ul class="small selectable" tabindex="0" aria-labelledby="confirming">
      {#each there.flatMap((one) => one.paths) as path (path)}<li>{path}</li>{/each}
    </ul>
  {/if}
  <div class="buttons">
    <button class="plain" onclick={() => dialog.close()}>{t('cancel')}</button>
    <!-- svelte-ignore a11y_autofocus -->
    <button class="primary" autofocus onclick={() => app.restore()}>{t('restore')}</button>
  </div>
</dialog>

<style>
  ul { max-height: 190px; margin: 14px 0 0; padding: 10px 14px; overflow-y: auto; list-style: none; border-radius: 10px; background: var(--block); }
  li { overflow-wrap: anywhere; }
</style>
