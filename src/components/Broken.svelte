<script lang="ts">
  import { app } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';
  import Hero from './Hero.svelte';
</script>

<Hero title={t('brokenTitle')}>
  <p class="muted">{t('brokenSub')}</p>
  <button class="primary" onclick={() => app.startOver()}>{t('startOver')}</button>
</Hero>

<style>
  p { margin: 12px 0 26px; font-size: 16px; }
</style>
