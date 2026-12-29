<script lang="ts">
  import { MediaQuery } from 'svelte/reactivity';
  import Access from './components/Access.svelte';
  import Backups from './components/Backups.svelte';
  import Broken from './components/Broken.svelte';
  import ConfirmDialog from './components/ConfirmDialog.svelte';
  import CleanDialog from './components/CleanDialog.svelte';
  import Done from './components/Done.svelte';
  import ErrorNotice from './components/ErrorNotice.svelte';
  import Files from './components/Files.svelte';
  import LeavingDialog from './components/LeavingDialog.svelte';
  import PasswordDialog from './components/PasswordDialog.svelte';
  import Ready from './components/Ready.svelte';
  import Restore from './components/Restore.svelte';
  import Running from './components/Running.svelte';
  import Settings from './components/Settings.svelte';
  import UpdateDialog from './components/UpdateDialog.svelte';
  import Sidebar from './components/Sidebar.svelte';
  import { app } from './lib/app.svelte';
  import { language } from './lib/i18n.svelte';

  const ready = app.start();
  const light = new MediaQuery('prefers-color-scheme: light');
  $effect.pre(() => {
    const theme = app.settings?.theme ?? 'system';
    document.documentElement.dataset.theme = theme === 'system' ? (light.current ? 'light' : 'dark') : theme;
    document.documentElement.lang = language.current;
  });
</script>

<svelte:window onfocus={app.refresh} />

{#await ready then}
  {#if app.broken}<Broken />
  {:else if app.welcoming}<Access />
  {:else}
    <div class="window">
      <Sidebar />
      <main>
        <div class="drag" data-tauri-drag-region></div>
        {#if app.screen === 'settings'}<Settings />
        {:else if app.screen === 'backups'}<Backups />
        {:else if app.screen === app.home && app.running}<Running />
        {:else if app.screen === app.home && app.report}<Done report={app.report} />
        {:else if app.screen === 'restore' && app.files}<Files files={app.files} />
        {:else if app.screen === 'restore'}<Restore />
        {:else}<Ready />{/if}
      </main>
    </div>
  {/if}
  {#if app.confirming}<ConfirmDialog there={app.confirming} />{/if}
  {#if app.cleaning}<CleanDialog old={app.cleaning.old} keep={app.cleaning.keep} />{/if}
  {#if app.password}<PasswordDialog kind={app.password.kind} wrong={app.password.wrong} />{/if}
  {#if app.updating && app.update}<UpdateDialog update={app.update} />{/if}
  {#if app.leaving}<LeavingDialog />{/if}
  {#if app.error}<ErrorNotice error={app.error} />{/if}
{/await}

<style>
  .window { display: flex; height: 100%; }
  main { position: relative; flex: 1 1 0; height: 100%; }
  .drag { position: absolute; inset: 0 0 auto; height: 26px; z-index: 1; }
</style>
