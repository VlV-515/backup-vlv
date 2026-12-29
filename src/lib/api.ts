/** Calls to the Rust side. In a plain browser (`npm run dev`) fictional data answers instead. */
import { Channel, invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { demo } from './demo';
import type { Backup, Cleaned, Destination, Existing, Files, Measured, Mode, Open, Page, Past, Program, Progress, Release, Report, Section, Settings, Snapshot } from './types';

export interface Api {
  load(): Promise<Snapshot>;
  resetSettings(): Promise<Snapshot>;
  saveSettings(settings: Settings): Promise<Snapshot>;
  hasFullAccess(): Promise<boolean>;
  /** Ends when every size arrived. Each one comes before, through `onMeasured`. */
  measure(): Promise<void>;
  destination(): Promise<Destination | null>;
  /** Asks for a folder. `null` if the user closed the dialog. */
  chooseDestination(): Promise<Destination | null>;
  connectDestination(): Promise<void>;
  openPrograms(): Promise<Open>;
  quitProgram(program: Program): Promise<void>;
  /** Ends with the backup, also if it was cancelled. */
  backUp(ids: Section[]): Promise<Report>;
  stop(): Promise<void>;
  /** The newest first. */
  backups(): Promise<Backup[]>;
  /** Asks for a folder with backups. `null` if the user closed the dialog. */
  lookElsewhere(): Promise<Backup[] | null>;
  /** Finds out what is in a backup with only one archive. Goes through `onReading`. */
  readBackup(id: string): Promise<Backup>;
  showBackup(id: string): Promise<void>;
  /** Asks where to restore, and returns how to show it. */
  chooseTarget(): Promise<string | null>;
  /** With `picks`, only those files of the open section. */
  existing(id: string, ids: Section[], picks: number[] | null, elsewhere: boolean): Promise<Existing[]>;
  /** Reads the names of the files of a section. Goes through `onReading`. */
  openFiles(id: string, section: Section): Promise<Files>;
  browse(folder: number | null, words: string): Promise<Files>;
  closeFiles(): Promise<void>;
  history(): Promise<Past[]>;
  /** What is not needed to have the last `keep` copies of every section. */
  oldBackups(keep: number): Promise<Backup[]>;
  cleanBackups(keep: number, ids: string[]): Promise<Cleaned>;
  /** Asks for a folder. `null` if the user closed the dialog. */
  addFolder(): Promise<Snapshot | null>;
  removeFolder(id: Section): Promise<Snapshot>;
  /** For every backup from now on. */
  setPassword(password: string): Promise<Snapshot>;
  removePassword(): Promise<Snapshot>;
  /** Tries the password of a backup. Rust remembers it until the app quits. */
  unlock(id: string, ids: Section[], password: string): Promise<void>;
  askToNotify(): Promise<void>;
  /** Does nothing if the user is looking at the app. */
  notify(title: string, text: string): Promise<void>;
  restore(id: string, ids: Section[], picks: number[] | null, mode: Mode, elsewhere: boolean): Promise<Report>;
  openBackup(): Promise<void>;
  openPage(page: Page): Promise<void>;
  /** `null` if this is the newest version. */
  checkUpdate(): Promise<Release | null>;
  /** Tells the percentage. Ends at once if it was already downloaded. */
  downloadUpdate(tell: (percent: number) => void): Promise<void>;
  /** Replaces the app and opens the new one. */
  installUpdate(): Promise<void>;
  /** Cancels what is running and closes the app. */
  quit(): Promise<void>;
  onMeasured(run: (measured: Measured) => void): Promise<unknown>;
  onProgress(run: (progress: Progress) => void): Promise<unknown>;
  /** From 0 to 1. */
  onReading(run: (part: number) => void): Promise<unknown>;
  /** From the menu, or because the user wants to close the window during a backup. */
  onGo(run: (to: 'settings' | 'about' | 'update' | 'leaving') => void): Promise<unknown>;
}

const real: Api = {
  load: () => invoke('load'),
  resetSettings: () => invoke('reset_settings'),
  saveSettings: (settings) => invoke('save_settings', { settings }),
  hasFullAccess: () => invoke('has_full_access'),
  measure: () => invoke('measure'),
  destination: () => invoke('destination'),
  chooseDestination: () => invoke('choose_destination'),
  connectDestination: () => invoke('connect_destination'),
  openPrograms: () => invoke('open_programs'),
  quitProgram: (program) => invoke('quit_program', { program }),
  backUp: (ids) => invoke('back_up', { ids }),
  stop: () => invoke('stop'),
  backups: () => invoke('backups'),
  lookElsewhere: () => invoke('look_elsewhere'),
  readBackup: (id) => invoke('read_backup', { id }),
  showBackup: (id) => invoke('show_backup', { id }),
  chooseTarget: () => invoke('choose_target'),
  existing: (id, ids, picks, elsewhere) => invoke('existing', { id, ids, picks, elsewhere }),
  openFiles: (id, section) => invoke('open_files', { id, section }),
  browse: (folder, words) => invoke('browse', { folder, words }),
  closeFiles: () => invoke('close_files'),
  history: () => invoke('history'),
  oldBackups: (keep) => invoke('old_backups', { keep }),
  cleanBackups: (keep, ids) => invoke('clean_backups', { keep, ids }),
  addFolder: () => invoke('add_folder'),
  removeFolder: (id) => invoke('remove_folder', { id }),
  setPassword: (password) => invoke('set_password', { password }),
  removePassword: () => invoke('remove_password'),
  unlock: (id, ids, password) => invoke('unlock', { id, ids, password }),
  askToNotify: () => invoke('ask_to_notify'),
  notify: (title, text) => invoke('notify', { title, text }),
  restore: (id, ids, picks, mode, elsewhere) => invoke('restore', { id, ids, picks, mode, elsewhere }),
  openBackup: () => invoke('open_backup'),
  openPage: (page) => invoke('open_page', { page }),
  checkUpdate: () => invoke('check_update'),
  downloadUpdate: (tell) => invoke('download_update', { progress: new Channel<number>(tell) }),
  installUpdate: () => invoke('install_update'),
  quit: () => invoke('quit'),
  onMeasured: (run) => listen<Measured>('measured', (event) => run(event.payload)),
  onProgress: (run) => listen<Progress>('progress', (event) => run(event.payload)),
  onReading: (run) => listen<number>('reading', (event) => run(event.payload)),
  onGo: (run) => listen<'settings' | 'about' | 'update' | 'leaving'>('go', (event) => run(event.payload)),
};

export const api: Api = isTauri() ? real : demo();
