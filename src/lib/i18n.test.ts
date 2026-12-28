import { afterEach, expect, test } from 'vitest';
import { ago, coded, duration, language, messages, size, t } from './i18n.svelte';

afterEach(() => void (language.current = 'en'));

test('both languages have every text, with the same values', () => {
  const holes = (text: string) => [...text.matchAll(/\{\w+\}/g)].map(String).sort();
  for (const [key, [english, spanish]] of Object.entries(messages)) {
    expect(!!english, key).toBe(!!spanish);
    // Some sections need no explanation.
    if (!key.startsWith('about.')) expect(english, key).toBeTruthy();
    expect(holes(spanish), key).toEqual(holes(english));
  }
});

test('sizes, times and dates', () => {
  expect([0, 9, 4200, 420e6, 960e6, 28.44e9, 1.8e12].map(size)).toEqual(['0 KB', '1 KB', '5 KB', '420 MB', '1.0 GB', '28.4 GB', '1.8 TB']);
  expect([0, 9.4, 372, 3972].map(duration)).toEqual(['0:00 min', '0:09 min', '6:12 min', '1:06:12 h']);
  const at = (day: number, hour: number) => new Date(2026, 11, day, hour).getTime() / 1000;
  expect([at(27, 1), at(26, 23), at(15, 12)].map((time) => ago(time, at(27, 12)))).toEqual(['today', 'yesterday', '12 days ago']);
  language.current = 'es';
  expect(t('lastBackup', { when: ago(at(15, 12), at(27, 12)) })).toBe('último respaldo hace 12 días');
  expect(coded('a code of a later version')).toBe('Algo salió mal');
});
