/** Calls to the Rust side. In a plain browser (`npm run dev`) fictional data answers instead. */
import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { demo } from './demo';
import type { Destination, Measured, Page, Progress, Report, Section, Settings, Snapshot } from './types';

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
  isBraveOpen(): Promise<boolean>;
  quitBrave(): Promise<void>;
  /** Ends with the backup, also if it was cancelled. */
  backUp(ids: Section[]): Promise<Report>;
  stop(): Promise<void>;
  openBackup(): Promise<void>;
  openPage(page: Page): Promise<void>;
  /** Cancels what is running and closes the app. */
  quit(): Promise<void>;
  onMeasured(run: (measured: Measured) => void): Promise<unknown>;
  onProgress(run: (progress: Progress) => void): Promise<unknown>;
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
  isBraveOpen: () => invoke('is_brave_open'),
  quitBrave: () => invoke('quit_brave'),
  backUp: (ids) => invoke('back_up', { ids }),
  stop: () => invoke('stop'),
  openBackup: () => invoke('open_backup'),
  openPage: (page) => invoke('open_page', { page }),
  quit: () => invoke('quit'),
  onMeasured: (run) => listen<Measured>('measured', (event) => run(event.payload)),
  onProgress: (run) => listen<Progress>('progress', (event) => run(event.payload)),
  onGo: (run) => listen<'settings' | 'about' | 'leaving'>('go', (event) => run(event.payload)),
};

export const api: Api = isTauri() ? real : demo();
