/** Fictional answers for `npm run dev`. The address changes them: see docs/commands.md. */
import type { Api } from './api';
import type { Destination, Measured, Outcome, Progress, Section, Settings, State } from './types';

const sizes: Record<Section, number> = {
  claude: 3.4e9, ssh: 9e3, gpg: 0, desktop: 0.9e9, brave: 1.1e9, pictures: 4.1e9, documents: 3.8e9, music: 0.7e9, sites: 17.2e9, home: 40e6,
};

export function demo(): Api {
  const query = new URLSearchParams(globalThis.location?.search ?? '');
  const has = (name: string) => query.has(name);
  let settings: Settings = {
    language: query.get('lang') === 'es' ? 'es' : 'en',
    theme: (query.get('theme') as Settings['theme'] | null) ?? 'dark',
    unchecked: [],
    openWhenDone: true,
    welcomed: !has('access'),
  };
  let broken = has('broken');
  let brave = has('brave');
  let stopped = false;
  let lastBackup: number | null = has('first') ? null : Date.now() / 1000 - 12 * 86_400;
  const spanish = settings.language === 'es';
  const nas: Destination = { name: spanish ? 'nas-casa › respaldos' : 'home-nas › backups', kind: 'network', connected: true, free: has('tight') ? 9e9 : 1.8e12, canConnect: true };
  let destination: Destination | null = has('first') ? null : has('off') ? { ...nas, connected: false, free: null } : nas;
  let measured = (_: Measured) => {};
  let progress = (_: Progress) => {};
  const wait = (time: number) => new Promise((done) => setTimeout(done, time));
  const sections = (Object.keys(sizes) as Section[]).filter((id) => sizes[id]);
  const load = async () => {
    if (broken) throw { code: 'settings', detail: 'expected value at line 1 column 1' };
    return { settings: { ...settings }, sections, lastBackup };
  };

  return {
    load,
    resetSettings: () => ((broken = false), load()),
    saveSettings: (next) => ((settings = next), load()),
    hasFullAccess: async () => !has('access') && !has('denied'),
    measure: async () => {
      for (const id of sections) {
        await wait(60);
        measured({ id, bytes: sizes[id], denied: has('denied') && (id === 'desktop' || id === 'documents') });
      }
    },
    destination: async () => destination,
    chooseDestination: async () => (destination = nas),
    connectDestination: async () => void setTimeout(() => (destination = nas), 1500),
    isBraveOpen: async () => brave,
    quitBrave: async () => void setTimeout(() => (brave = false), 600),
    stop: async () => void (stopped = true),
    openBackup: async () => {},
    openPage: async () => {},
    quit: async () => location.reload(),
    onMeasured: async (run) => (measured = run),
    onProgress: async (run) => (progress = run),
    onGo: async (run) => addEventListener('demo-go', (event) => run((event as CustomEvent).detail)),
    backUp: async (ids) => {
      stopped = false;
      const started = Date.now() / 1000;
      const list: Outcome[] = sections.filter((id) => ids.includes(id)).map((id) => ({ id, state: 'waiting', archived: 0, reason: null, detail: '', notes: [], noteCount: 0, noBrewfile: false }));
      const total = list.reduce((sum, one) => sum + sizes[one.id], 0);
      const full = +(query.get('time') ?? 12_000);
      let done = 0;
      let gone = false;
      const end = (one: Outcome, state: State, reason: string | null = null) => Object.assign(one, { state, reason });
      for (const one of list) {
        if (stopped) { end(one, 'cancelled'); continue; }
        if (gone) { end(one, 'failed', 'disconnected'); continue; }
        if (one.id === 'brave' && brave) { end(one, 'skipped', 'brave_open'); continue; }
        if (has('denied') && one.id === 'desktop') { end(one, 'failed', 'denied'); continue; }
        const steps = Math.max(2, Math.round((sizes[one.id] / total) * full / 100));
        for (let step = 0; step <= steps && !stopped; step++) {
          const part = step / steps;
          one.state = part < 0.8 ? 'packing' : 'verifying';
          const overall = (done + sizes[one.id] * part) / total;
          const elapsed = overall * 952;
          progress({ sections: structuredClone(list), part, overall, elapsed, remaining: overall > 0.02 ? 952 - elapsed : null, rate: overall > 0.02 ? 34e6 : null });
          await wait(100);
        }
        done += sizes[one.id];
        if (stopped) end(one, 'cancelled');
        else if (has('failure') && one.id === 'documents') { end(one, 'failed', 'disconnected'); gone = true; }
        else if (has('notes') && one.id === 'sites') Object.assign(one, { state: 'warned', archived: sizes.sites * 0.69, noteCount: 2, notes: ['~/Sites/orbit/db/data', '~/Sites/orbit/.env.local'] });
        else Object.assign(one, { state: 'verified', archived: sizes[one.id] * 0.69 });
      }
      const saved = list.filter((one) => one.archived);
      if (saved.length && !list.some((one) => one.state === 'failed' || one.state === 'cancelled')) lastBackup = Date.now() / 1000;
      return {
        sections: list, folder: saved.length ? `${nas.name} › 27DIC2026` : null, started, ended: started + 952 * (done / total),
        bytes: saved.reduce((sum, one) => sum + sizes[one.id], 0), archived: saved.reduce((sum, one) => sum + one.archived, 0),
      };
    },
  };
}
