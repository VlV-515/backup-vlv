<script lang="ts">
  import { app } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';
  import Hero from './Hero.svelte';

  // The user comes back from System Settings, and the permission may already be there.
  $effect(() => {
    const timer = setInterval(() => app.checkAccess(), 2000);
    return () => clearInterval(timer);
  });
</script>

<div class="screen">
  <div class="drag" data-tauri-drag-region></div>
  <Hero title={t('accessTitle')}>
    <p class="text muted">{t('accessText')}</p>
    <ol>
      <li>{t('accessOpen')}</li>
      <li>{t('accessTurnOn')}</li>
      <li>{t('accessBack')}</li>
    </ol>
    <div class="row">
      <button class="primary" onclick={() => app.openPage('disk_access')}>{t('openSettings')}</button>
      <button class="plain" onclick={app.skipAccess}>{t('notNow')}</button>
    </div>
    <p class="note muted">{t('accessNote')}</p>
  </Hero>
</div>

<style>
  .screen { position: relative; height: 100%; }
  .drag { position: absolute; inset: 0 0 auto; height: 54px; }
  .text { margin: 12px 0 24px; font-size: 17px; }
  ol { display: grid; gap: 10px; margin: 0 0 28px; padding-left: 22px; font-size: 16px; }
  .row { display: flex; gap: 12px; }
  button { height: 46px; padding: 0 22px; border-radius: 12px; }
  .note { margin-top: 18px; }
</style>
