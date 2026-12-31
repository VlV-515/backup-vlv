/** Fictional answers for `npm run dev`. The address changes them: see docs/commands.md. */
import type { Api } from './api';
import type { Backup, Destination, Entry, Known, Past, Measured, Outcome, Progress, Section, Settings, State } from './types';

const known: Record<Known, number> = {
  claude: 3.4e9, ssh: 9e3, gpg: 0, tauri: 2e3, desktop: 0.9e9, brave: 1.1e9, pictures: 4.1e9, documents: 3.8e9, music: 0.7e9, sites: 17.2e9, home: 40e6,
};

const own: Section = 'own:Work/Client videos';
const sizes: Record<Section, number> = { ...known, [own]: 6.2e9 };

export function demo(): Api {
  const query = new URLSearchParams(globalThis.location?.search ?? '');
  const has = (name: string) => query.has(name);
  let settings: Settings = {
    language: query.get('lang') === 'es' ? 'es' : 'en',
    theme: (query.get('theme') as Settings['theme'] | null) ?? 'dark',
    unchecked: [],
    openWhenDone: true,
    notifyWhenDone: true,
    skipRebuildable: false,
    autoUpdate: true,
    welcomed: !has('access'),
  };
  let broken = has('broken');
  const open = { brave: has('brave'), claude: has('claude'), claudeCode: has('claude') };
  const blank = { archived: 0, files: 0, reason: null, detail: '', notes: [], noteCount: 0, noBrewfile: false, kept: [], leftOut: 0 };
  let stopped = false;
  let encrypts = has('password');
  let locked = has('locked');
  const check = () => {
    if (locked) throw { code: 'locked', detail: '' };
  };
  let lastBackup: number | null = has('first') ? null : Date.now() / 1000 - 12 * 86_400;
  const spanish = settings.language === 'es';
  const nas: Destination = { name: spanish ? 'nas-casa › respaldos' : 'home-nas › backups', kind: 'network', connected: true, free: has('tight') ? 9e9 : 1.8e12, canConnect: true };
  let destination: Destination | null = has('first') ? null : has('off') ? { ...nas, connected: false, free: null } : nas;
  let measured = (_: Measured) => {};
  let progress = (_: Progress) => {};
  let reading = (_: number) => {};
  const wait = (time: number) => new Promise((done) => setTimeout(done, time));
  let sections = (Object.keys(sizes) as Section[]).filter((id) => sizes[id] && (id !== own || has('own')));
  const parts = (ids: Section[]) => ids.map((id) => ({ id, bytes: sizes[id] * 0.69 }));
  const total = (list: Section[]) => list.reduce((sum, id) => sum + sizes[id] * 0.69, 0);
  const few: Section[] = ['ssh', 'home'];
  let backups: Backup[] = has('first') || has('empty') ? [] : [
    { id: 'a', date: '2026-12-15', number: 2, time: Date.now() / 1000 - 12 * 86_400, place: nas.name, bytes: total(few), encrypted: has('password') || has('locked'), sections: parts(few) },
    { id: 'b', date: '2026-12-15', number: null, time: Date.now() / 1000 - 12 * 86_400 - 9000, place: nas.name, bytes: total(sections), encrypted: has('password') || has('locked'), sections: parts(sections) },
    { id: 'c', date: '2026-09-02', number: null, time: Date.now() / 1000 - 116 * 86_400, place: '~/Downloads', bytes: 19.3e9, encrypted: false, sections: null },
  ];
  if (has('full')) backups = backups.slice(1);
  if (has('single')) backups = backups.slice(-1);
  const past = (job: Past['job'], days: number, ...states: State[]): Past => ({ job, started: Date.now() / 1000 - days * 86_400 - 952, ended: Date.now() / 1000 - days * 86_400, archived: 21.6e9, folder: states[0] === 'failed' ? null : job === 'restore' ? '~' : nas.name, sections: states.map((state, index) => ({ id: sections[index], state })) });
  const tree: Record<string, string[]> = { '': ['orbit-notes/', 'pixel-garden/', 'ideas.md'], 'orbit-notes': ['src/', 'package.json', 'readme.md'], 'orbit-notes/src': ['main.ts', 'canción.ts'], 'pixel-garden': [] };
  const names = Object.entries(tree).flatMap(([inside, all]) => all.map((name) => ({ inside, name: name.replace('/', ''), folder: name.endsWith('/') })));
  const entries: Entry[] = names.map((one, index) => ({ ...one, index }));
  const read = async () => {
    stopped = false;
    for (let part = 0; part < 1; part += 0.1) {
      if (stopped) throw { code: 'stopped', detail: '' };
      reading(part);
      await wait(100);
    }
  };
  const load = async () => {
    if (broken) throw { code: 'settings', detail: 'expected value at line 1 column 1' };
    return { settings: { ...settings }, sections, lastBackup, encrypts };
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
    openPrograms: async () => ({ ...open }),
    quitProgram: async (program) => void setTimeout(() => (open[program] = false), 600),
    backups: async () => (await wait(200), destination?.connected || has('first') ? backups : []),
    lookElsewhere: async () => backups,
    readBackup: async (id) => {
      stopped = false;
      for (let part = 0; part < 1; part += 0.04) {
        if (stopped) throw { code: 'stopped', detail: '' };
        reading(part);
        await wait(100);
      }
      const read = { ...backups.find((one) => one.id === id)!, sections: sections.map((one) => ({ id: one, bytes: null })) };
      backups = backups.map((one) => (one.id === id ? read : one));
      return read;
    },
    showBackup: async () => {},
    chooseTarget: async () => '~/Desktop/restored',
    existing: async (_, ids, picks, elsewhere) => (check(), elsewhere ? [] : picks ? [{ id: 'sites', paths: picks.map((index) => `~/Sites/${[entries[index].inside, entries[index].name].filter(Boolean).join('/')}`) }] : ids.map((id) => ({ id, paths: id === 'home' ? ['~/.zshrc', '~/.gitconfig', '~/.config'] : [`~/${id === 'ssh' ? '.ssh' : id === 'claude' ? '.claude' : id[0].toUpperCase() + id.slice(1)}`] }))),
    openFiles: async () => (check(), await read(), { entries: entries.filter((one) => !one.inside), more: 0 }),
    browse: async (folder, words) => {
      const at = folder === null ? '' : [entries[folder].inside, entries[folder].name].filter(Boolean).join('/');
      return { entries: entries.filter((one) => (words ? one.name.normalize('NFD').includes(words) : one.inside === at)), more: 0 };
    },
    closeFiles: async () => {},
    history: async () => (has('first') ? [] : [past('restore', 2, 'restored'), past('backup', 12, 'verified', 'verified', 'verified'), past('check', 40, 'good', 'failed'), past('backup', 41, 'verified', 'cancelled'), past('backup', 90, 'failed')]),
    oldBackups: async (keep) => (keep < 3 ? backups.filter((one) => one.sections).slice(1) : []),
    cleanBackups: async (_, ids) => {
      if (has('notrash')) return { moved: 0, failed: { code: 'no_trash', detail: '' } };
      backups = backups.filter((one) => !ids.includes(one.id));
      return { moved: ids.length, failed: null };
    },
    addFolder: async () => ((sections = [...sections.filter((id) => id !== own), own]), load()),
    removeFolder: async (id) => ((sections = sections.filter((one) => one !== id)), load()),
    setPassword: async () => ((encrypts = true), load()),
    removePassword: async () => ((encrypts = false), load()),
    unlock: async (_, __, password) => {
      await wait(500);
      if (password !== 'demo1234') throw { code: 'wrong_password', detail: '' };
      locked = false;
    },
    askToNotify: async () => {},
    notify: async () => {},
    restore: async (_, all, picks, mode, elsewhere) => {
      check();
      const ids: Section[] = picks ? ['sites'] : all;
      stopped = false;
      const started = Date.now() / 1000;
      const list: Outcome[] = ids.map((id) => ({ ...blank, id, state: 'waiting' }));
      const full = +(query.get('time') ?? 6000);
      for (const [index, one] of list.entries()) {
        if (one.id === 'claude' && open.claude && mode !== 'check') { Object.assign(one, { state: 'skipped', reason: 'claude_open' }); continue; }
        for (let part = 0; part < 1 && !stopped; part += 0.1) {
          one.state = mode === 'check' ? 'checking' : 'unpacking';
          const overall = (index + part) / list.length;
          progress({ sections: structuredClone(list), part, overall, elapsed: overall * 300, remaining: 300 - overall * 300, rate: 88e6 });
          await wait(full / list.length / 10);
        }
        if (stopped) one.state = 'cancelled';
        else if (has('failure') && index === 1) Object.assign(one, { state: 'failed', reason: 'damaged' });
        else if (mode === 'check') Object.assign(one, { state: 'good', files: 1240 });
        else Object.assign(one, { state: 'restored', archived: 1, kept: elsewhere || mode === 'merge' ? [] : [`~/${one.id}.antes-20261227-101500`] });
      }
      const done = list.some((one) => one.state === 'restored' || one.state === 'good');
      return { sections: list, folder: done ? (mode === 'check' ? nas.name : elsewhere ? '~/Desktop/restored' : '~') : null, started, ended: started + 300, bytes: 0, archived: 0, noApp: false, brewfile: mode !== 'check' && ids.includes('home') };
    },
    stop: async () => void (stopped = true),
    openBackup: async () => {},
    openPage: async () => {},
    checkUpdate: async () => {
      await wait(400);
      if (has('nogithub')) throw { code: 'update_network', detail: 'error sending request' };
      return has('update') ? { version: '9.0.0', notes: '## New\n\n- **Fictional feature:** only to see this window.\n\n## Fixed\n\n- Nothing real.' } : null;
    },
    downloadUpdate: async (tell) => {
      for (let percent = 0; percent <= 100; percent += 5) {
        tell(percent);
        await wait(80);
      }
      if (query.get('update') === 'fail') throw { code: 'update_signature', detail: 'The signature verification failed' };
    },
    installUpdate: async () => {},
    quit: async () => location.reload(),
    onMeasured: async (run) => (measured = run),
    onProgress: async (run) => (progress = run),
    onReading: async (run) => (reading = run),
    onGo: async (run) => addEventListener('demo-go', (event) => run((event as CustomEvent).detail)),
    backUp: async (ids) => {
      stopped = false;
      const started = Date.now() / 1000;
      const list: Outcome[] = sections.filter((id) => ids.includes(id)).map((id) => ({ ...blank, id, state: 'waiting' }));
      const total = list.reduce((sum, one) => sum + sizes[one.id], 0);
      const full = +(query.get('time') ?? 12_000);
      let done = 0;
      let gone = false;
      const end = (one: Outcome, state: State, reason: string | null = null) => Object.assign(one, { state, reason });
      for (const one of list) {
        if (stopped) { end(one, 'cancelled'); continue; }
        if (gone) { end(one, 'failed', 'disconnected'); continue; }
        if (one.id === 'brave' && open.brave) { end(one, 'skipped', 'brave_open'); continue; }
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
        else Object.assign(one, { state: 'verified', archived: sizes[one.id] * 0.69, leftOut: settings.skipRebuildable && one.id === 'sites' ? 14 : 0 });
      }
      const saved = list.filter((one) => one.archived);
      if (saved.length && !list.some((one) => one.state === 'failed' || one.state === 'cancelled')) lastBackup = Date.now() / 1000;
      return {
        sections: list, folder: saved.length ? `${nas.name} › 27DIC2026` : null, started, ended: started + 952 * (done / total),
        bytes: saved.reduce((sum, one) => sum + sizes[one.id], 0), archived: saved.reduce((sum, one) => sum + one.archived, 0), noApp: has('notes'), brewfile: false,
      };
    },
  };
}
