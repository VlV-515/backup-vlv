<script lang="ts">
  import { ChevronRight, HardDrive, Laptop, Server } from '@lucide/svelte';
  import { app } from '../lib/app.svelte';
  import { size, t } from '../lib/i18n.svelte';

  const icons = { network: Server, external: HardDrive, mac: Laptop };
  const place = $derived(app.destination);
  const Icon = $derived(place ? icons[place.kind] : Server);
  const about = $derived.by(() => {
    if (!place) return t('chooseText');
    if (!place.connected) return t('notConnected');
    const free = place.free === null ? '' : t('free', { size: size(place.free) });
    return [free, app.tight ? t('mayNotFit') : place.kind === 'mac' ? t('sameMac') : t('connected')].filter(Boolean).join(' · ');
  });
</script>

{#if place === undefined}
  <div class="place"></div>
{:else}
  <div class={['place', 'open', place && !place.connected && 'off']}>
    <Icon size={20} />
    <div class="grow">
      <!-- Its area is the whole card. -->
      <button class="opener cut" onclick={app.choose}>{place ? place.name : t('chooseTitle')}</button>
      <div class={['small', place && !place.connected ? 'lost' : app.tight ? 'warn' : 'muted']}>{about}</div>
    </div>
    {#if place && !place.connected && place.canConnect}
      <button class="plain connect" disabled={app.connecting} onclick={app.connect}>{t(app.connecting ? 'connecting' : 'connect')}</button>
    {/if}
    <span class="small muted">{t(place ? 'change' : 'choose')}</span><ChevronRight size={16} />
  </div>
{/if}

<style>
  .place { position: relative; display: flex; align-items: center; gap: 14px; min-height: 68px; padding: 12px 16px; border-radius: 12px; background: var(--block); transition: background 0.12s; }
  .open:hover { background: var(--raised); }
  .place > :global(svg) { color: var(--muted); }
  .place > :global(svg:first-child) { color: var(--accent-ink); }
  .off > :global(svg:first-child) { color: var(--danger); }
  .opener { display: block; max-width: 100%; padding: 0; font-weight: 650; color: var(--strong); text-align: left; }
  .opener::after { content: ''; position: absolute; inset: 0; border-radius: 12px; }
  .opener:focus-visible { outline: none; }
  .place:has(.opener:focus-visible) { outline: 2px solid var(--accent); outline-offset: 2px; }
  .lost { color: var(--danger); }
  .connect { position: relative; height: 34px; padding: 0 14px; font-size: 14px; background: var(--pressed); }
</style>
