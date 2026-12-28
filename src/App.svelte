<script lang="ts">
  import { MediaQuery } from 'svelte/reactivity';
  import Access from './components/Access.svelte';
  import Broken from './components/Broken.svelte';
  import Done from './components/Done.svelte';
  import ErrorNotice from './components/ErrorNotice.svelte';
  import LeavingDialog from './components/LeavingDialog.svelte';
  import Ready from './components/Ready.svelte';
  import Running from './components/Running.svelte';
  import Settings from './components/Settings.svelte';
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
        {:else if app.running}<Running />
        {:else if app.report}<Done report={app.report} />
        {:else}<Ready />{/if}
      </main>
    </div>
  {/if}
  {#if app.leaving}<LeavingDialog />{/if}
  {#if app.error}<ErrorNotice error={app.error} />{/if}
{/await}

<style>
  .window { display: flex; height: 100%; }
  main { position: relative; flex: 1 1 0; height: 100%; }
  .drag { position: absolute; inset: 0 0 auto; height: 26px; z-index: 1; }
</style>
