<script lang="ts">
  import { app } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';
</script>

<!-- What to do when there are no backups, or the NAS that has them is off. -->
{#if app.destination && !app.destination.connected}
  <div class="card notice">
    <span class="grow">{t('destinationOff', { name: app.destination.name })}</span>
    {#if app.destination.canConnect}<button class="plain" disabled={app.connecting} onclick={app.connect}>{t(app.connecting ? 'connecting' : 'connect')}</button>{/if}
  </div>
{/if}
{#if app.backups?.length === 0}
  <div class="card notice">
    <div class="grow"><b>{t('noBackups')}</b><div class="small muted">{t('noBackupsText')}</div></div>
    {#if app.screen === 'restore'}<button class="primary" onclick={app.lookElsewhere}>{t('lookElsewhere')}</button>{/if}
  </div>
{/if}

<style>
  .notice { display: flex; align-items: center; gap: 14px; min-height: 68px; padding: 12px 16px; }
</style>
