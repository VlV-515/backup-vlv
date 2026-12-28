<script lang="ts">
  import { app } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';

  let dialog: HTMLDialogElement;
  const job = $derived(app.running ? app.job : 'check');
  let going = $state(false);
  $effect(() => dialog.showModal());
  const leave = () => {
    going = true;
    void app.quit();
  };
</script>

<dialog bind:this={dialog} aria-labelledby="leaving" onclose={() => (app.leaving = false)}>
  <h2 id="leaving">{t(`leaving.${job}.title`)}</h2>
  <p class="muted">{t(`leaving.${job}.text`)}</p>
  <div class="buttons">
    <button class="danger" disabled={going} onclick={leave}>{t(going ? 'cancelling' : 'leave')}</button>
    <!-- svelte-ignore a11y_autofocus -->
    <button class="primary" autofocus onclick={() => dialog.close()}>{t(job === 'backup' ? 'keepGoing' : 'keepOpen')}</button>
  </div>
</dialog>
