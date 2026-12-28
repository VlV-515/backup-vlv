/** The same shapes as in Rust. */
export type Section = 'claude' | 'ssh' | 'gpg' | 'desktop' | 'brave' | 'pictures' | 'documents' | 'music' | 'sites' | 'home';
export type State = 'waiting' | 'packing' | 'verifying' | 'verified' | 'warned' | 'skipped' | 'failed' | 'cancelled';
export type Page = 'project' | 'sourceforge' | 'author' | 'license' | 'disk_access';

export interface Settings {
  language: 'en' | 'es';
  theme: 'system' | 'dark' | 'light';
  /** Sections that stay out of the backup. */
  unchecked: Section[];
  openWhenDone: boolean;
  welcomed: boolean;
}

export interface Snapshot {
  settings: Settings;
  /** What this Mac has. */
  sections: Section[];
  /** Unix time. */
  lastBackup: number | null;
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
  reason: string | null;
  detail: string;
  notes: string[];
  noteCount: number;
  noBrewfile: boolean;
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
}

export interface AppError {
  code: string;
  detail: string;
}
