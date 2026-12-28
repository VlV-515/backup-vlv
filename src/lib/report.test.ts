import { expect, test } from 'vitest';
import { ending, missing } from './report';
import type { Outcome, Report, State } from './types';

const report = (...states: State[]): Report => {
  const ids = ['ssh', 'desktop', 'brave'] as const;
  const sections = states.map((state, index): Outcome => ({ id: ids[index], state, archived: 0, reason: null, detail: '', notes: [], noteCount: 0, noBrewfile: false, files: 0, kept: [], leftOut: 0 }));
  const saved = states.some((state) => state === 'verified' || state === 'warned');
  return { sections, folder: saved ? 'nas › 27DIC2026' : null, started: 0, ended: 0, bytes: 0, archived: 0, noApp: false, brewfile: false };
};

test('never says that a backup is complete when something is missing', () => {
  expect(ending(report('verified', 'verified'))).toBe('whole');
  expect(ending(report('verified', 'warned'))).toBe('notes');
  expect(ending(report('verified', 'warned', 'failed'))).toBe('partial');
  expect(ending(report('verified', 'verified', 'skipped'))).toBe('partial');
  expect(ending(report('failed', 'failed'))).toBe('nothing');
  expect(ending(report('verified', 'cancelled'))).toBe('cancelled');
  expect(missing(report('verified', 'failed', 'skipped'))).toEqual(['desktop', 'brave']);
});
