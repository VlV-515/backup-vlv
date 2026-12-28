/** How a backup ended, in one word. */
import type { Report, Section } from './types';

export type Ending = 'whole' | 'notes' | 'partial' | 'cancelled' | 'nothing';

export function ending({ sections, folder }: Report): Ending {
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
