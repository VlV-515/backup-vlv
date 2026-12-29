/** The state of the interface. Components read it and call its methods. */
import { api } from './api';
import { coded, language, t } from './i18n.svelte';
import { ending } from './report';
import type { AppError, Backup, Destination, Entry, Existing, Files, Job, Measured, Mode, Open, Page, Past, Program, Progress, Release, Report, Section, Settings, Snapshot } from './types';

/** How often it looks for a new version, and how often it sees whether it is time. */
const LOOK_EVERY = 6 * 3_600_000;
const TICK = 5 * 60_000;

/** A new version of the app. `error` is why it could not be installed. */
export interface Update extends Release {
  phase: 'found' | 'downloading' | 'installing';
  percent: number;
  error: { text: string; detail: string } | null;
}

export type Screen = 'backup' | 'restore' | 'backups' | 'settings';

class App {
  settings = $state<Settings | null>(null);
  sections = $state<Section[]>([]);
  lastBackup = $state<number | null>(null);
  encrypts = $state(false);
  /** The password that the user has to write: a new one, or that of a backup. `again` is what was waiting for it. */
  password = $state<{ kind: 'new' | 'open'; again: () => unknown; wrong: string } | null>(null);
  sizes = $state<Partial<Record<Section, Measured>>>({});
  /** `undefined` until it is known. */
  destination = $state<Destination | null | undefined>();
  connecting = $state(false);
  access = $state(true);
  open = $state<Open>({ brave: false, claude: false, claudeCode: false });
  broken = $state(false);

  screen = $state<Screen>('backup');
  tab = $state<'general' | 'about'>('general');
  /** What is running, or what `report` is about. */
  job = $state<Job>('backup');
  running = $state(false);
  cancelling = $state(false);
  leaving = $state(false);
  progress = $state<Progress | null>(null);
  report = $state<Report | null>(null);
  error = $state<{ text: string; detail: string } | null>(null);
  update = $state<Update | null>(null);
  /** The window of the new version. */
  updating = $state(false);
  /** Looking for a new version because the user asked. */
  lookingForUpdate = $state(false);
  /** The user asked, and there is nothing newer. */
  newest = $state(false);

  /** `undefined` until they are known. */
  backups = $state<Backup[] | undefined>();
  private pickedId = $state<string | null>(null);
  /** The newest one, unless the user picks another. */
  picked = $derived(this.backups?.find((one) => one.id === this.pickedId) ?? this.backups?.[0] ?? null);
  private wantedIds = $state<Section[]>([]);
  wanted = $derived((this.picked?.sections ?? []).map((one) => one.id).filter((id) => this.wantedIds.includes(id)));
  mode = $state<'replace' | 'merge'>('replace');
  /** Another folder where to restore. */
  target = $state<string | null>(null);
  elsewhere = $state(false);
  /** How much was read of a backup to know what it has. */
  reading = $state<number | null>(null);
  /** What the user has to confirm before restoring. */
  confirming = $state<Existing[] | null>(null);

  /** The section where the user is choosing files. */
  files = $state<{ section: Section; page: Files; trail: Entry[]; words: string } | null>(null);
  chosenFiles = $state<Entry[]>([]);
  history = $state<Past[] | null>(null);
  /** What the user has to confirm before cleaning. */
  cleaning = $state<{ keep: number; old: Backup[] } | null>(null);
  /** Backups that went to the Trash just now. */
  cleaned = $state<number | null>(null);

  /** The screen of what is running or just ended. */
  home = $derived<Screen>(this.job === 'backup' ? 'backup' : 'restore');
  idle = $derived(!this.running && this.reading === null);
  chosen = $derived(this.sections.filter((id) => !this.settings?.unchecked.includes(id)));
  bytes = $derived(this.chosen.reduce((sum, id) => sum + (this.sizes[id]?.bytes ?? 0), 0));
  measuring = $derived(this.sections.some((id) => !this.sizes[id]));
  /** Compressed it takes less, but nobody knows how much before trying. */
  tight = $derived(this.destination?.free != null && this.destination.free < this.bytes);
  ready = $derived(!!this.destination?.connected && this.idle && this.chosen.length > 0);
  welcoming = $derived(!!this.settings && !this.settings.welcomed && !this.access);

  start = async () => {
    await api.onMeasured((one) => (this.sizes[one.id] = one));
    await api.onProgress((progress) => (this.progress = progress));
    await api.onReading((part) => (this.reading = this.reading === null ? null : part));
    await api.onGo((to) => {
      if (to === 'leaving') this.leaving = !this.idle;
      else if (to === 'update') this.askForUpdate();
      else [this.screen, this.tab] = ['settings', to === 'about' ? 'about' : 'general'];
    });
    this.access = await api.hasFullAccess();
    try {
      this.take(await api.load());
    } catch (error) {
      if ((error as AppError).code !== 'settings') throw error;
      this.broken = true;
      return;
    }
    if (!this.welcoming) void this.look();
    this.updateIfTime();
    setInterval(this.updateIfTime, TICK);
  };

  private take(snapshot: Snapshot) {
    this.settings = snapshot.settings;
    this.sections = snapshot.sections;
    this.lastBackup = snapshot.lastBackup;
    this.encrypts = snapshot.encrypts;
    language.current = snapshot.settings.language;
  }

  /** Runs it and shows the error, if any. If a password is missing, asks for it and then does `again`. */
  private async attempt<T>(run: () => Promise<T>, again?: () => unknown): Promise<T | undefined> {
    this.error = null;
    try {
      return await run();
    } catch (error) {
      const { code, detail } = typeof error === 'object' && error && 'code' in error ? (error as AppError) : { code: 'other', detail: String(error) };
      if (again && (code === 'locked' || code === 'no_password')) this.password = { kind: code === 'locked' ? 'open' : 'new', again, wrong: '' };
      else this.error = { text: coded(code), detail };
    }
  }

  /** The first reading of the folders. macOS can ask for permission here, not before. */
  private async look() {
    void this.refresh();
    await this.attempt(api.measure);
  }

  /** What can change while the user is in another app. */
  refresh = async () => {
    if (this.broken || this.welcoming || !this.idle) return;
    const [destination, open, access] = await Promise.all([api.destination(), api.openPrograms(), api.hasFullAccess()]);
    if (access && !this.access) void this.attempt(api.measure);
    const arrived = destination?.connected && !this.destination?.connected;
    [this.destination, this.open, this.access] = [destination, open, access];
    if (destination?.connected) this.connecting = false;
    if (arrived && this.backups) void this.findBackups();
  };

  /** Looks again until it is true, for what macOS does on its own. */
  private async until(done: () => boolean, seconds: number) {
    for (let turn = 0; turn < seconds && !done(); turn++) {
      await new Promise((next) => setTimeout(next, 1000));
      await this.refresh();
    }
  }

  checkAccess = async () => {
    this.access = await api.hasFullAccess();
    if (this.access) await this.skipAccess();
  };
  skipAccess = async () => {
    await this.change({ welcomed: true });
    void this.look();
  };

  change = async (change: Partial<Settings>) => {
    if (!this.settings) return;
    const next = { ...$state.snapshot(this.settings), ...change } as Settings;
    const saved = await this.attempt(() => api.saveSettings(next));
    if (saved) this.take(saved);
    if (change.autoUpdate || change.welcomed) this.updateIfTime();
  };
  toggle = (id: Section) => {
    const out = this.settings?.unchecked ?? [];
    return this.change({ unchecked: out.includes(id) ? out.filter((one) => one !== id) : [...out, id] });
  };
  toggleAll = () => this.change({ unchecked: this.chosen.length === this.sections.length ? [...this.sections] : [] });

  choose = async () => {
    const chosen = await this.attempt(api.chooseDestination);
    if (chosen) this.destination = chosen;
  };
  connect = async () => {
    this.connecting = true;
    await this.attempt(api.connectDestination);
    await this.until(() => !!this.destination?.connected, 40);
    this.connecting = false;
  };
  quitProgram = async (program: Program) => {
    await this.attempt(() => api.quitProgram(program));
    await this.until(() => !this.open[program], 15);
  };

  go = (screen: Screen) => {
    this.cleaned = null;
    this.screen = screen;
    if (screen === 'restore' || screen === 'backups') void this.findBackups();
  };
  private findBackups = async () => {
    if (!this.idle) return;
    void api.history().then((past) => (this.history = past));
    this.backups = (await this.attempt(api.backups)) ?? this.backups ?? [];
  };
  lookElsewhere = async () => {
    const found = await this.attempt(api.lookElsewhere);
    if (found) this.backups = found;
  };
  showBackup = (id: string) => this.attempt(() => api.showBackup(id));
  /** Goes to restore this one. */
  pick = (id: string) => {
    if (this.picked?.id !== id) this.wantedIds = [];
    void this.closeFiles();
    this.pickedId = id;
    if (!this.running && this.job !== 'backup') this.report = null;
    this.screen = 'restore';
  };
  readBackup = async () => {
    const id = this.picked?.id;
    if (!id || !this.idle) return;
    [this.reading, this.cancelling] = [0, false];
    try {
      const read = await api.readBackup(id);
      this.backups = this.backups?.map((one) => (one.id === id ? read : one));
    } catch (error) {
      if ((error as AppError).code !== 'stopped') await this.attempt(() => Promise.reject(error));
    }
    [this.reading, this.leaving] = [null, false];
  };
  toggleWanted = (id: Section) => (this.wantedIds = this.wanted.includes(id) ? this.wanted.filter((one) => one !== id) : [...this.wanted, id]);
  toggleAllWanted = () => {
    const all = (this.picked?.sections ?? []).map((one) => one.id);
    this.wantedIds = this.wanted.length === all.length ? [] : all;
  };
  /** Another folder is always asked again, so that it can change. */
  setElsewhere = async (elsewhere: boolean) => {
    if (elsewhere) {
      const target = await this.attempt(api.chooseTarget);
      if (!target) return;
      this.target = target;
    }
    this.elsewhere = elsewhere;
  };
  openFiles = async (section: Section) => {
    const id = this.picked?.id;
    if (!id || !this.idle) return;
    [this.reading, this.cancelling, this.chosenFiles] = [0, false, []];
    try {
      this.files = { section, page: await api.openFiles(id, section), trail: [], words: '' };
    } catch (error) {
      this.locked = [section];
      if ((error as AppError).code !== 'stopped') await this.attempt(() => Promise.reject(error), () => this.openFiles(section));
    }
    [this.reading, this.leaving] = [null, false];
  };
  closeFiles = async () => {
    this.asked++;
    if (!this.files) return;
    [this.files, this.chosenFiles] = [null, []];
    await api.closeFiles();
  };
  private asked = 0;
  /** Shows a folder, the start (`[]`), or what has these words. */
  browse = async (trail: Entry[], words = '') => {
    if (!this.files) return;
    const turn = ++this.asked;
    [this.files.trail, this.files.words] = [trail, words];
    const page = await this.attempt(() => api.browse(trail.at(-1)?.index ?? null, words.normalize('NFD')));
    // Another one could have been asked meanwhile.
    if (page && this.files && turn === this.asked) this.files.page = page;
  };
  toggleFile = (entry: Entry) => {
    const has = this.chosenFiles.some((one) => one.index === entry.index);
    this.chosenFiles = has ? this.chosenFiles.filter((one) => one.index !== entry.index) : [...this.chosenFiles, $state.snapshot(entry)];
  };
  private get picks() {
    return this.files ? this.chosenFiles.map((one) => one.index) : null;
  }

  /** The sections that wait for a password. */
  private locked: Section[] = [];
  askPassword = () => (this.password = { kind: 'new', again: () => {}, wrong: '' });
  removePassword = async () => {
    const saved = await this.attempt(api.removePassword);
    if (saved) this.take(saved);
  };
  givePassword = async (text: string) => {
    const asked = this.password;
    const id = this.picked?.id;
    if (!asked) return;
    // The same letter can be written in two ways.
    const password = text.normalize('NFC');
    try {
      if (asked.kind === 'new') this.take(await api.setPassword(password));
      else if (id) await api.unlock(id, $state.snapshot(this.locked) as Section[], password);
    } catch (error) {
      if (this.password) this.password.wrong = coded((error as AppError).code);
      return;
    }
    this.password = null;
    await asked.again();
  };

  askClean = async (keep = 2) => {
    const old = await this.attempt(() => api.oldBackups(keep));
    if (old) this.cleaning = { keep, old };
  };
  clean = async () => {
    if (!this.cleaning) return;
    const { keep, old } = $state.snapshot(this.cleaning) as { keep: number; old: Backup[] };
    this.cleaning = null;
    const done = await this.attempt(() => api.cleanBackups(keep, old.map((one) => one.id)));
    if (!done) return;
    this.cleaned = done.moved || null;
    if (done.failed) await this.attempt(() => Promise.reject(done.failed));
    const { error } = this;
    await this.findBackups();
    this.error = error;
  };

  addFolder = async () => {
    const added = await this.attempt(api.addFolder);
    if (added) this.take(added);
    if (added) await this.attempt(api.measure);
  };
  removeFolder = async (id: Section) => {
    const removed = await this.attempt(() => api.removeFolder(id));
    if (removed) this.take(removed);
  };
  skipRebuildable = async (skipRebuildable: boolean) => {
    await this.change({ skipRebuildable });
    this.sizes = {};
    await this.attempt(api.measure);
  };

  /** Shows what is going to happen before anything changes. */
  askRestore = async () => {
    const id = this.picked?.id;
    if (!id) return;
    this.locked = this.files ? [this.files.section] : this.wanted;
    const there = await this.attempt(() => api.existing(id, $state.snapshot(this.wanted) as Section[], this.picks, this.elsewhere), this.askRestore);
    if (there) this.confirming = there;
  };
  restore = async (mode: Mode = this.mode, ids: Section[] = this.wanted) => {
    const [id, picks] = [this.picked?.id, this.picks];
    this.confirming = null;
    if (!id) return;
    this.locked = this.files ? [this.files.section] : ids;
    const start = () => api.restore(id, $state.snapshot(ids) as Section[], picks, mode, this.elsewhere);
    const report = await this.run(mode === 'check' ? 'check' : 'restore', start, () => this.restore(mode, ids));
    if (report?.folder && mode !== 'check' && this.elsewhere && ending(report) !== 'cancelled' && this.settings?.openWhenDone) void this.attempt(api.openBackup);
    void this.refresh();
  };

  private async run(job: Job, start: () => Promise<Report>, again: () => unknown) {
    if (!this.idle) return;
    if (this.settings?.notifyWhenDone) void api.askToNotify();
    [this.job, this.running, this.cancelling, this.progress, this.report] = [job, true, false, null, null];
    const report = await this.attempt(start, again);
    [this.running, this.leaving] = [false, false];
    if (report) this.report = report;
    if (this.settings?.notifyWhenDone && report && ending(report) !== 'cancelled') {
      void api.notify(t(`done.${job}.${ending(report)}`), report.folder && report.folder !== '~' ? report.folder : t('appName'));
    }
    return report;
  }

  /** Again, only this. */
  retry = (ids: Section[]) => (this.job === 'backup' ? this.backUp(ids) : this.restore(this.job === 'check' ? 'check' : this.mode, ids));
  backUp = async (ids: Section[] = this.chosen) => {
    const report = await this.run('backup', () => api.backUp($state.snapshot(ids) as Section[]), () => this.backUp(ids));
    if (report) {
      if (report.folder && ending(report) !== 'cancelled' && this.settings?.openWhenDone) void this.attempt(api.openBackup);
      const saved = await this.attempt(api.load);
      if (saved) this.take(saved);
    }
    void this.refresh();
  };
  cancel = () => {
    this.cancelling = true;
    return this.attempt(api.stop);
  };
  /** Back to the list, with what changed meanwhile. */
  close = () => {
    this.report = null;
    void this.look();
    if (this.job !== 'backup') void this.findBackups();
  };

  private lookedForUpdate: number | null = null;
  /** On opening and every six hours, also after the Mac slept. Never before the first screen is answered. */
  private updateIfTime = () => {
    if (!this.settings?.autoUpdate || this.welcoming) return;
    const since = Date.now() - (this.lookedForUpdate ?? -Infinity);
    // A clock that was set back does not stop it.
    if (since >= 0 && since < LOOK_EVERY) return;
    this.lookedForUpdate = Date.now();
    void this.findUpdate(api.checkUpdate).catch(() => {});
  };
  private findUpdate = async (look: () => Promise<Release | null | undefined>) => {
    const found = await look();
    // `undefined` is an error, and one on its way stays.
    if (found === undefined || (this.update && this.update.phase !== 'found')) return;
    if (!found) this.update = null;
    else if (this.update?.version !== found.version) this.update = { ...found, phase: 'found', percent: 0, error: null };
    return found;
  };
  /** From the menu: Settings shows the answer. */
  private askForUpdate = () => {
    if (!this.updating) [this.screen, this.tab] = ['settings', 'general'];
    void this.checkUpdate();
  };
  checkUpdate = async () => {
    if (this.lookingForUpdate) return;
    [this.lookingForUpdate, this.newest] = [true, false];
    const found = await this.findUpdate(() => this.attempt(api.checkUpdate));
    [this.lookingForUpdate, this.newest] = [false, found === null];
    if (this.update && !this.error) this.updating = true;
  };
  /** Downloads the new version, replaces the app and opens it again. */
  installUpdate = async () => {
    const { update } = this;
    if (update?.phase !== 'found' || !this.idle) return;
    [update.phase, update.percent, update.error] = ['downloading', 0, null];
    try {
      await api.downloadUpdate((percent) => (update.percent = percent));
      // Closed meanwhile: restarting now would be a surprise. What was downloaded waits.
      if (this.updating) {
        update.phase = 'installing';
        await api.installUpdate();
        return;
      }
    } catch (error) {
      const { code, detail } = error as AppError;
      update.error = { text: coded(code), detail };
    }
    update.phase = 'found';
  };

  quit = () => api.quit();
  openFolder = () => this.attempt(api.openBackup);
  openPage = (page: Page) => this.attempt(() => api.openPage(page));
  startOver = async () => {
    const fresh = await this.attempt(api.resetSettings);
    if (!fresh) return;
    this.take(fresh);
    this.broken = false;
    if (!this.welcoming) void this.look();
  };
  dismiss = () => (this.error = null);
}

export const app = new App();
