<script lang="ts">
  import { app } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';
  import Segmented from './Segmented.svelte';
</script>

<div class="card">
  <div class="row">
    <div class="grow"><b>{t('whereTitle')}</b><div class="small muted cut">{app.elsewhere ? app.target : t('whereHome')}</div></div>
    <Segmented label={t('whereTitle')} value={app.elsewhere ? 'other' : 'home'} options={[{ value: 'home', label: t('thisMac') }, { value: 'other', label: t('anotherFolder') }]} onchange={(where) => app.setElsewhere(where === 'other')} />
  </div>
  <div class="row">
    <div class="grow"><b>{t('existingTitle')}</b><div class="small muted">{t(`modeText.${app.mode}`)}</div></div>
    <Segmented label={t('existingTitle')} value={app.mode} options={(['replace', 'merge'] as const).map((value) => ({ value, label: t(`mode.${value}`) }))} onchange={(mode) => (app.mode = mode)} />
  </div>
</div>

<style>
  .row { display: flex; align-items: center; gap: 12px; min-height: 64px; padding: 10px 16px; }
  .row b { color: var(--strong); }
</style>
