/** Calls to the Rust side. In a plain browser (`npm run dev`) fictional data answers instead. */
import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { demo } from './demo';
import type { Backup, Destination, Existing, Measured, Mode, Open, Page, Program, Progress, Report, Section, Settings, Snapshot } from './types';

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
  existing(ids: Section[], elsewhere: boolean): Promise<Existing[]>;
  restore(id: string, ids: Section[], mode: Mode, elsewhere: boolean): Promise<Report>;
  openBackup(): Promise<void>;
  openPage(page: Page): Promise<void>;
  /** Cancels what is running and closes the app. */
  quit(): Promise<void>;
  onMeasured(run: (measured: Measured) => void): Promise<unknown>;
  onProgress(run: (progress: Progress) => void): Promise<unknown>;
  /** From 0 to 1. */
  onReading(run: (part: number) => void): Promise<unknown>;
  /** From the menu, or because the user wants to close the window during a backup. */
  onGo(run: (to: 'settings' | 'about' | 'leaving') => void): Promise<unknown>;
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
  existing: (ids, elsewhere) => invoke('existing', { ids, elsewhere }),
  restore: (id, ids, mode, elsewhere) => invoke('restore', { id, ids, mode, elsewhere }),
  openBackup: () => invoke('open_backup'),
  openPage: (page) => invoke('open_page', { page }),
  quit: () => invoke('quit'),
  onMeasured: (run) => listen<Measured>('measured', (event) => run(event.payload)),
  onProgress: (run) => listen<Progress>('progress', (event) => run(event.payload)),
  onReading: (run) => listen<number>('reading', (event) => run(event.payload)),
  onGo: (run) => listen<'settings' | 'about' | 'leaving'>('go', (event) => run(event.payload)),
};

export const api: Api = isTauri() ? real : demo();
