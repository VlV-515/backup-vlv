<script lang="ts">
  import { version } from '../../package.json';
  import { app } from '../lib/app.svelte';
  import { t } from '../lib/i18n.svelte';
  import About from './About.svelte';
  import Flag from './Flag.svelte';
  import Segmented from './Segmented.svelte';
  import Switch from './Switch.svelte';

  const tabs = ['general', 'about'] as const;
  const languages = [['en', 'English'], ['es', 'Español']] as const;
  const themes = ['system', 'dark', 'light'] as const;
</script>

{#if app.settings}
  {const settings = $derived(app.settings)}
  <div class="page">
    <header>
      <h1 class="grow">{t('nav.settings')}</h1>
      <Segmented label={t('nav.settings')} value={app.tab} options={tabs.map((value) => ({ value, label: t(`tab.${value}`) }))} onchange={(tab) => (app.tab = tab)} />
    </header>
    {#if app.tab === 'about'}<About />
    {:else}
      <div class="card">
        <div class="row">
          <div class="title grow">{t('language')}</div>
          {#each languages as [id, name] (id)}
            <button class="language" lang={id} aria-pressed={settings.language === id} onclick={() => app.change({ language: id })}><Flag of={id} />{name}</button>
          {/each}
        </div>
        <div class="row">
          <div class="title grow">{t('theme')}</div>
          <Segmented label={t('theme')} value={settings.theme} options={themes.map((value) => ({ value, label: t(`theme.${value}`) }))} onchange={(theme) => app.change({ theme })} />
        </div>
        <div class="row">
          <div class="grow"><div class="title">{t('openWhenDone')}</div><div class="small muted">{t('openWhenDoneText')}</div></div>
          <Switch label={t('openWhenDone')} on={settings.openWhenDone} onchange={(openWhenDone) => app.change({ openWhenDone })} />
        </div>
        <div class="row">
          <div class="grow"><div class="title">{t('notifyWhenDone')}</div><div class="small muted">{t('notifyWhenDoneText')}</div></div>
          <Switch label={t('notifyWhenDone')} on={settings.notifyWhenDone} onchange={(notifyWhenDone) => app.change({ notifyWhenDone })} />
        </div>
        <div class="row">
          <div class="grow"><div class="title">{t('skipRebuildable')}</div><div class="small muted">{t('skipRebuildableText')}</div></div>
          <Switch label={t('skipRebuildable')} on={settings.skipRebuildable} onchange={app.skipRebuildable} />
        </div>
        <div class="row">
          <div class="grow"><div class="title">{t('password')}</div><div class="small muted">{t(app.encrypts ? 'passwordOn' : 'passwordOff')}</div></div>
          {#if app.encrypts}<button class="plain" onclick={app.askPassword}>{t('changePassword')}</button>{/if}
          <Switch label={t('password')} on={app.encrypts} onchange={app.encrypts ? app.removePassword : app.askPassword} />
        </div>
        <div class="row">
          <div class="grow">
            <div class="title">{t('autoUpdate')}</div><div class="small muted">{t('autoUpdateText')}</div>
            <div class="small muted" role="status">{t('youHave', { version })}{#if app.newest}{' '}{t('updateNone')}{/if}</div>
          </div>
          <button class="plain" disabled={app.lookingForUpdate} onclick={app.checkUpdate}>{t(app.lookingForUpdate ? 'updateLooking' : 'updateCheck')}</button>
          <Switch label={t('autoUpdate')} on={settings.autoUpdate} onchange={(autoUpdate) => app.change({ autoUpdate })} />
        </div>
        <div class="row">
          <div class="grow"><div class="title">{t('access')}</div><div class="small muted">{t(app.access ? 'accessOn' : 'accessOff')}</div></div>
          {#if !app.access}<button class="plain" onclick={() => app.openPage('disk_access')}>{t('openSettings')}</button>{/if}
        </div>
      </div>
    {/if}
  </div>
{/if}

<style>
  .row { display: flex; align-items: center; gap: 8px; min-height: 68px; padding: 12px 18px; }
  .title { font-size: 15px; font-weight: 600; }
  .language { display: flex; align-items: center; gap: 9px; height: 40px; padding: 0 14px; border: 2px solid transparent; border-radius: 10px; background: var(--raised); }
  .language[aria-pressed='true'] { border-color: var(--accent); }
  .plain { height: 34px; padding: 0 14px; font-size: 14px; }
</style>
