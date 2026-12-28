<script lang="ts">
  import { app } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';

  let { kind, wrong }: { kind: 'new' | 'open'; wrong: string } = $props();
  let dialog: HTMLDialogElement;
  $effect(() => dialog.showModal());
  let text = $state('');
  let again = $state('');
  let shown = $state(false);
  let busy = $state(false);
  const type = $derived(shown ? 'text' : 'password');
  const good = $derived(kind === 'open' ? text.length > 0 : [...text].length >= 8 && text === again);
  // Only when the second one is already as long as the first.
  const message = $derived(kind === 'new' && again.length >= text.length && again && again !== text ? t('notSame') : wrong);

  const submit = async (event: SubmitEvent) => {
    event.preventDefault();
    if (!good || busy) return;
    busy = true;
    await app.givePassword(text);
    busy = false;
  };
</script>

<dialog bind:this={dialog} aria-labelledby="password" onclose={() => (app.password = null)}>
  <form onsubmit={submit}>
    <h2 id="password">{t(kind === 'new' ? 'newPassword' : 'openPassword')}</h2>
    <p class="muted">{t(kind === 'new' ? 'newPasswordText' : 'openPasswordText')}</p>
    <label class="field"><span class="small">{t(kind === 'new' ? 'passwordField' : 'oldPassword')}</span>
      <!-- svelte-ignore a11y_autofocus -->
      <input {type} bind:value={text} autofocus autocomplete="off" autocapitalize="off" spellcheck="false" aria-describedby="wrong" />
    </label>
    {#if kind === 'new'}
      <label class="field"><span class="small">{t('repeatField')}</span>
        <input {type} bind:value={again} autocomplete="off" autocapitalize="off" spellcheck="false" aria-describedby="wrong" />
      </label>
    {/if}
    <div class="under small">
      <span id="wrong" class="grow wrong" role="status">{message}</span>
      <label class="show"><input type="checkbox" bind:checked={shown} />{t('showPassword')}</label>
    </div>
    <div class="buttons">
      <button type="button" class="plain" onclick={() => dialog.close()}>{t('cancel')}</button>
      <button class="primary" disabled={!good || busy}>{t(kind === 'new' ? 'usePassword' : 'unlock')}</button>
    </div>
  </form>
</dialog>

<style>
  .field { display: grid; gap: 6px; margin-top: 14px; }
  .field input { height: 40px; padding: 0 12px; border: 1px solid var(--line); border-radius: 9px; background: var(--raised); color: var(--ink); }
  .field input:focus-visible { outline: 2px solid var(--accent); outline-offset: 0; }
  .under { display: flex; align-items: center; gap: 12px; min-height: 22px; margin-top: 10px; }
  .wrong { color: var(--danger); }
  .show { display: flex; align-items: center; gap: 7px; cursor: pointer; }
  .show input { width: 15px; height: 15px; accent-color: var(--accent); }
</style>
