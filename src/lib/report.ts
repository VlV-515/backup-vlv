/** How a backup or a restoration ended, in one word. */
import { count, size, t, type Key } from './i18n.svelte';
import type { Job, Outcome, Report, Section, State } from './types';

export type Ending = 'whole' | 'notes' | 'partial' | 'cancelled' | 'nothing';

export const isBusy = (state: State) => ['packing', 'verifying', 'unpacking', 'checking'].includes(state);
export const isDone = (state: State) => ['verified', 'restored', 'good', 'warned'].includes(state);

/** The state of a section, in words. `part` is how much of it is done. */
export function stateText(one: Outcome, job: Job, part = 0): string {
  if (one.state === 'good') return count('goodOne', 'goodMany', one.files);
  if (one.state === 'failed') return t(`failed.${job}`);
  if (one.state === 'warned' && !one.archived) return t('withNotes');
  return t(`state.${one.state}` as Key, { percent: Math.floor(part * 100), size: size(one.archived) });
}

export function ending({ sections, folder }: { sections: { state: State }[]; folder: string | null }): Ending {
  const has = (state: string) => sections.some((one) => one.state === state);
  if (has('cancelled')) return 'cancelled';
  if (!folder) return 'nothing';
  // Brave stays out if it is open, and the user has to notice.
  if (has('failed') || has('skipped')) return 'partial';
  return has('warned') ? 'notes' : 'whole';
}

/** What is worth trying again. */
export const missing = ({ sections }: Report): Section[] =>
  sections.filter((one) => ['failed', 'skipped', 'cancelled'].includes(one.state)).map((one) => one.id);
