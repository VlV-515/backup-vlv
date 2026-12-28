<script lang="ts">
  import { ChevronRight, HardDrive, Laptop, Server } from '@lucide/svelte';
  import { app } from '../lib/app.svelte';
  import { size, t } from '../lib/i18n.svelte';
  import type { Destination } from '../lib/types';

  const icons = { network: Server, external: HardDrive, mac: Laptop };
  let { place }: { place: Destination } = $props();
  const Icon = $derived(icons[place.kind]);
  const about = $derived.by(() => {
    if (!place.connected) return t('notConnected');
    const free = place.free === null ? '' : t('free', { size: size(place.free) });
    return [free, app.tight ? t('mayNotFit') : place.kind === 'mac' ? t('sameMac') : t('connected')].filter(Boolean).join(' · ');
  });
</script>

<div class={['place', !place.connected && 'off']}>
  <Icon size={20} />
  <div class="grow">
    <!-- Its area is the whole card. -->
    <button class="opener cut" onclick={app.choose}>{place.name}</button>
    <div class={['small', !place.connected ? 'lost' : app.tight ? 'warn' : 'muted']}>{about}</div>
  </div>
  {#if !place.connected && place.canConnect}
    <button class="plain connect" disabled={app.connecting} onclick={app.connect}>{t(app.connecting ? 'connecting' : 'connect')}</button>
  {/if}
  <span class="small muted">{t('change')}</span><ChevronRight size={16} />
</div>

<style>
  .off > :global(svg:first-child) { color: var(--danger); }
  .lost { color: var(--danger); }
  .connect { position: relative; height: 34px; padding: 0 14px; font-size: 14px; background: var(--pressed); }
</style>
