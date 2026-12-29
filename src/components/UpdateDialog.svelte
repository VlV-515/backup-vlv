<script lang="ts">
  import { version } from '../../package.json';
  import { app, type Update } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';

  let { update }: { update: Update } = $props();
  let dialog: HTMLDialogElement;
  $effect(() => dialog.showModal());
  /** The notes are Markdown, and are shown as plain text. */
  const notes = $derived(update.notes.replace(/^#+ /gm, '').replaceAll('**', ''));
  const message = $derived(
    update.phase === 'downloading' ? t('updateDownloading', { percent: update.percent })
    : update.phase === 'installing' ? t('updateInstalling')
    : t(app.idle ? 'updateRestart' : 'updateWait'),
  );
</script>

<dialog bind:this={dialog} aria-labelledby="updating" onclose={() => (app.updating = false)}>
  <h2 id="updating">{t('updateTitle', { version: update.version })}</h2>
  <p class="muted">{t('youHave', { version })}</p>
  {#if notes}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div class="notes small selectable" tabindex="0" role="region" aria-labelledby="updating">{notes}</div>
  {/if}
  {#if update.phase === 'downloading'}<progress max="100" value={update.percent} aria-label={message}></progress>{/if}
  <p class="message small muted">{message}</p>
  {#if update.error}
    <div class="small" role="alert">
      <p class="wrong">{update.error.text}</p>
      {#if update.error.detail}<p class="detail muted selectable">{update.error.detail}</p>{/if}
    </div>
  {/if}
  <div class="buttons">
    <button class="plain" disabled={update.phase === 'installing'} onclick={() => dialog.close()}>{t('later')}</button>
    <!-- svelte-ignore a11y_autofocus -->
    <button class="primary" autofocus disabled={update.phase !== 'found' || !app.idle} onclick={app.installUpdate}>{t('updateNow')}</button>
  </div>
</dialog>

<style>
  .notes { max-height: 230px; margin-top: 14px; padding: 10px 14px; overflow-y: auto; border-radius: 10px; background: var(--block); white-space: pre-wrap; overflow-wrap: anywhere; }
  progress { width: 100%; margin-top: 14px; accent-color: var(--accent); }
  .message { margin-top: 14px; }
  .wrong { margin-top: 8px; color: var(--danger); }
  .detail { max-height: 80px; overflow-y: auto; overflow-wrap: anywhere; }
</style>
