<script lang="ts">
  import { app } from '../lib/app.svelte';
  import { clock, count, duration, moment, size, t } from '../lib/i18n.svelte';
  import { ending } from '../lib/report';
  import type { Past } from '../lib/types';

  const about = (past: Past) =>
    [count('oneSection', 'sections', past.sections.length), past.job === 'backup' && past.archived ? size(past.archived) : '', duration(past.ended - past.started), past.folder && past.folder !== '~' ? past.folder : ''].filter(Boolean).join(' · ');
</script>

{#if app.history?.length}
  <ul class="card">
    {#each app.history as past, index (index)}
      {const end = $derived(ending(past))}
      <li>
        <div class="grow">
          <b>{t(`past.${past.job}`)} · {moment(past.ended)}, {clock(past.ended)}</b>
          <div class="small muted cut">{about(past)}</div>
        </div>
        <span class="small {end}">{t(`past.${end}`)}</span>
      </li>
    {/each}
  </ul>
{:else}
  <p class="muted">{t('noHistory')}</p>
{/if}

<style>
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 14px; min-height: 60px; padding: 10px 16px; }
  b { color: var(--strong); }
  .whole { color: var(--good); }
  .notes, .partial { color: var(--accent-ink); }
  .cancelled { color: var(--muted); }
  .nothing { color: var(--danger); }
</style>
