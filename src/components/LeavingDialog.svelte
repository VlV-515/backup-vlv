<script lang="ts">
  import { app } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';

  let dialog: HTMLDialogElement;
  let going = $state(false);
  $effect(() => dialog.showModal());
  const leave = () => {
    going = true;
    void app.quit();
  };
</script>

<dialog bind:this={dialog} aria-labelledby="leaving" onclose={() => (app.leaving = false)}>
  <h2 id="leaving">{t('leavingTitle')}</h2>
  <p class="muted">{t('leavingText')}</p>
  <div class="buttons">
    <button class="danger" disabled={going} onclick={leave}>{t(going ? 'cancelling' : 'leave')}</button>
    <!-- svelte-ignore a11y_autofocus -->
    <button class="primary" autofocus onclick={() => dialog.close()}>{t('keepGoing')}</button>
  </div>
</dialog>

<style>
  dialog { width: 460px; padding: 26px 28px 22px; background: var(--panel); color: var(--ink); border: 1px solid var(--line); border-radius: 16px; box-shadow: 0 24px 70px #00000070; }
  dialog::backdrop { background: var(--scrim); }
  h2 { margin-bottom: 6px; font-size: 22px; letter-spacing: -0.015em; }
  .buttons { display: flex; justify-content: flex-end; gap: 10px; margin-top: 22px; }
</style>
