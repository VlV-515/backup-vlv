/** The same shapes as in Rust. */
export type Known = 'claude' | 'ssh' | 'gpg' | 'tauri' | 'desktop' | 'brave' | 'pictures' | 'documents' | 'music' | 'sites' | 'home';
/** An own folder has its path in the home folder: `own:Work/Movies`. */
export type Section = Known | `own:${string}`;
export type State = 'waiting' | 'packing' | 'verifying' | 'verified' | 'unpacking' | 'restored' | 'checking' | 'good' | 'warned' | 'skipped' | 'failed' | 'cancelled';
/** What is running, or just ended. */
export type Job = 'backup' | 'restore' | 'check';
export type Mode = 'replace' | 'merge' | 'check';
export type Program = 'brave' | 'claude';
export type Page = 'project' | 'sourceforge' | 'author' | 'license' | 'disk_access';

export interface Settings {
  language: 'en' | 'es';
  theme: 'system' | 'dark' | 'light';
  /** Sections that stay out of the backup. */
  unchecked: Section[];
  openWhenDone: boolean;
  /** Says when it ends, if the user is in another app. */
  notifyWhenDone: boolean;
  /** Leaves out `node_modules` and `target`. */
  skipRebuildable: boolean;
  /** Looks for new versions of the app on its own. */
  autoUpdate: boolean;
  welcomed: boolean;
}

export interface Snapshot {
  settings: Settings;
  /** What this Mac has. */
  sections: Section[];
  /** Unix time. */
  lastBackup: number | null;
  /** New backups have a password. */
  encrypts: boolean;
}

export interface Destination {
  name: string;
  kind: 'network' | 'external' | 'mac';
  connected: boolean;
  free: number | null;
  canConnect: boolean;
}

export interface Measured {
  id: Section;
  bytes: number;
  denied: boolean;
}

export interface Outcome {
  id: Section;
  state: State;
  archived: number;
  /** Only if it was checked. */
  files: number;
  reason: string | null;
  detail: string;
  notes: string[];
  noteCount: number;
  noBrewfile: boolean;
  /** Where the restoration left what was there before. */
  kept: string[];
  /** Folders that stayed out because they can be built again. */
  leftOut: number;
}

export interface Progress {
  sections: Outcome[];
  part: number;
  overall: number;
  elapsed: number;
  remaining: number | null;
  rate: number | null;
}

export interface Report {
  sections: Outcome[];
  folder: string | null;
  started: number;
  ended: number;
  bytes: number;
  archived: number;
  /** The copy of the app is missing in the backup. */
  noApp: boolean;
  /** The restoration brought the list of Homebrew. */
  brewfile: boolean;
}

export interface Open {
  brave: boolean;
  claude: boolean;
  /** The one of the terminal. */
  claudeCode: boolean;
}

export interface Backup {
  id: string;
  /** `2026-12-27` */
  date: string;
  /** Which one of that day, from 2. */
  number: number | null;
  time: number;
  place: string;
  /** 0 if it is an unpacked folder. */
  bytes: number;
  /** It has a password. */
  encrypted: boolean;
  /** `null` if it has to be read to know. */
  sections: { id: Section; bytes: number | null }[] | null;
}

/** What is already where a section goes. */
export interface Existing {
  id: Section;
  paths: string[];
}

/** A version of the app newer than this one. */
export interface Release {
  version: string;
  /** Markdown. */
  notes: string;
}

export interface AppError {
  code: string;
  detail: string;
}

/** Something that the app did. */
export interface Past {
  job: Job;
  started: number;
  ended: number;
  archived: number;
  folder: string | null;
  sections: { id: Section; state: State }[];
}

/** A file or folder of a backup. `index` is how Rust knows it. */
export interface Entry {
  index: number;
  name: string;
  inside: string;
  folder: boolean;
}

export interface Files {
  entries: Entry[];
  more: number;
}

export interface Cleaned {
  moved: number;
  failed: AppError | null;
}
