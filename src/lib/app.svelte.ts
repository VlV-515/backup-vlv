/** The state of the interface. Components read it and call its methods. */
import { api } from './api';
import { coded, language } from './i18n.svelte';
import { ending } from './report';
import type { AppError, Destination, Measured, Page, Progress, Report, Section, Settings, Snapshot } from './types';

class App {
  settings = $state<Settings | null>(null);
  sections = $state<Section[]>([]);
  lastBackup = $state<number | null>(null);
  sizes = $state<Partial<Record<Section, Measured>>>({});
  /** `undefined` until it is known. */
  destination = $state<Destination | null | undefined>();
  connecting = $state(false);
  access = $state(true);
  braveOpen = $state(false);
  broken = $state(false);

  screen = $state<'backup' | 'settings'>('backup');
  tab = $state<'general' | 'about'>('general');
  running = $state(false);
  cancelling = $state(false);
  leaving = $state(false);
  progress = $state<Progress | null>(null);
  report = $state<Report | null>(null);
  error = $state<{ text: string; detail: string } | null>(null);

  chosen = $derived(this.sections.filter((id) => !this.settings?.unchecked.includes(id)));
  bytes = $derived(this.chosen.reduce((sum, id) => sum + (this.sizes[id]?.bytes ?? 0), 0));
  measuring = $derived(this.sections.some((id) => !this.sizes[id]));
  /** Compressed it takes less, but nobody knows how much before trying. */
  tight = $derived(this.destination?.free != null && this.destination.free < this.bytes);
  ready = $derived(!!this.destination?.connected && this.chosen.length > 0);
  welcoming = $derived(!!this.settings && !this.settings.welcomed && !this.access);

  start = async () => {
    await api.onMeasured((one) => (this.sizes[one.id] = one));
    await api.onProgress((progress) => (this.progress = progress));
    await api.onGo((to) => {
      if (to === 'leaving') this.leaving = this.running;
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
  };

  private take(snapshot: Snapshot) {
    this.settings = snapshot.settings;
    this.sections = snapshot.sections;
    this.lastBackup = snapshot.lastBackup;
    language.current = snapshot.settings.language;
  }

  /** Runs it and shows the error, if any. */
  private async attempt<T>(run: () => Promise<T>): Promise<T | undefined> {
    this.error = null;
    try {
      return await run();
    } catch (error) {
      const { code, detail } = typeof error === 'object' && error && 'code' in error ? (error as AppError) : { code: 'other', detail: String(error) };
      this.error = { text: coded(code), detail };
    }
  }

  /** The first reading of the folders. macOS can ask for permission here, not before. */
  private async look() {
    void this.refresh();
    await this.attempt(api.measure);
  }

  /** What can change while the user is in another app. */
  refresh = async () => {
    if (this.broken || this.welcoming || this.running) return;
    const [destination, brave, access] = await Promise.all([api.destination(), api.isBraveOpen(), api.hasFullAccess()]);
    if (access && !this.access) void this.attempt(api.measure);
    [this.destination, this.braveOpen, this.access] = [destination, brave, access];
    if (destination?.connected) this.connecting = false;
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
  quitBrave = async () => {
    await this.attempt(api.quitBrave);
    await this.until(() => !this.braveOpen, 15);
  };

  backUp = async (ids: Section[] = this.chosen) => {
    if (this.running) return;
    [this.running, this.cancelling, this.progress, this.report] = [true, false, null, null];
    const report = await this.attempt(() => api.backUp($state.snapshot(ids) as Section[]));
    [this.running, this.leaving] = [false, false];
    if (report) {
      this.report = report;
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
