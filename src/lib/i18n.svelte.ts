/** Interface texts: `key: [English, Spanish]`. */
export const messages = {
  'nav.backup': ['Back up', 'Respaldar'],
  'nav.settings': ['Settings', 'Ajustes'],

  'section.claude': ['Claude', 'Claude'],
  'about.claude': ['Settings and conversations', 'Ajustes y conversaciones'],
  'section.ssh': ['SSH keys', 'Llaves SSH'],
  'about.ssh': ['Your .ssh folder', 'Tu carpeta .ssh'],
  'section.gpg': ['GPG keys', 'Llaves GPG'],
  'about.gpg': ['Your .gnupg folder', 'Tu carpeta .gnupg'],
  'section.desktop': ['Desktop', 'Escritorio'],
  'about.desktop': ['', ''],
  'section.brave': ['Brave', 'Brave'],
  'about.brave': ['Whole profile, without caches', 'Perfil completo, sin cachés'],
  'section.pictures': ['Pictures', 'Imágenes'],
  'about.pictures': ['', ''],
  'section.documents': ['Documents', 'Documentos'],
  'about.documents': ['', ''],
  'section.music': ['Music', 'Música'],
  'about.music': ['', ''],
  'section.sites': ['Sites', 'Sites'],
  'about.sites': ['Your projects', 'Tus proyectos'],
  'section.home': ['Configuration', 'Configuración'],
  'about.home': ['Terminal, Git, .config and Homebrew list', 'Terminal, Git, .config y lista de Homebrew'],

  toBackUp: ['{size} to back up', '{size} por respaldar'],
  nothingSelected: ['Nothing selected', 'Nada seleccionado'],
  oneSection: ['1 section', '1 sección'],
  sections: ['{count} sections', '{count} secciones'],
  measuring: ['measuring…', 'midiendo…'],
  lastBackup: ['last backup {when}', 'último respaldo {when}'],
  noBackup: ['no backups yet', 'aún sin respaldos'],
  selectAll: ['Select all', 'Marcar todo'],
  selectNone: ['Deselect all', 'Desmarcar todo'],
  backUp: ['Back up', 'Respaldar'],

  chooseTitle: ['Choose where to save', 'Elige dónde guardar'],
  chooseText: ['Your NAS, an external disk or a folder', 'Tu NAS, un disco externo o una carpeta'],
  choose: ['Choose', 'Elegir'],
  change: ['Change', 'Cambiar'],
  connected: ['connected', 'conectado'],
  free: ['{size} free', '{size} libres'],
  notConnected: ['Not connected', 'Sin conexión'],
  connect: ['Connect', 'Conectar'],
  connecting: ['Connecting…', 'Conectando…'],
  mayNotFit: ['it may not fit', 'puede que no quepa'],
  sameMac: ['on this Mac, so it does not help if its disk fails', 'en este Mac, así que no ayuda si su disco falla'],

  braveOpen: ['Open: it will be skipped', 'Abierto: se omitirá'],
  quitBrave: ['Quit Brave', 'Cerrar Brave'],
  needsAccess: ['macOS does not let me read it', 'macOS no me deja leerla'],
  allow: ['Allow', 'Permitir'],

  preparing: ['Preparing…', 'Preparando…'],
  backingUp: ['Backing up {percent} %', 'Respaldando {percent} %'],
  elapsed: ['{time} so far', 'Lleva {time}'],
  remaining: ['{time} left', 'faltan {time}'],
  cancel: ['Cancel', 'Cancelar'],
  cancelling: ['Cancelling…', 'Cancelando…'],
  'state.waiting': ['Waiting', 'En espera'],
  'state.packing': ['{percent} % · compressing', '{percent} % · comprimiendo'],
  'state.verifying': ['{percent} % · verifying', '{percent} % · verificando'],
  'state.verified': ['Verified · {size}', 'Verificado · {size}'],
  'state.warned': ['With notes · {size}', 'Con avisos · {size}'],
  'state.skipped': ['Skipped', 'Omitido'],
  'state.failed': ['Not saved', 'No se guardó'],
  'state.cancelled': ['Cancelled', 'Cancelado'],

  'done.whole': ['Backup complete', 'Respaldo completo'],
  'done.notes': ['Backup complete, with notes', 'Respaldo completo, con avisos'],
  'done.partial': ['Some sections were not saved', 'Faltaron secciones'],
  'done.cancelled': ['Backup cancelled', 'Respaldo cancelado'],
  'done.nothing': ['Nothing was saved', 'No se guardó nada'],
  times: ['Started {start} · ended {end} · {time}', 'Inició {start} · terminó {end} · {time}'],
  openFolder: ['Open folder', 'Abrir carpeta'],
  back: ['Back', 'Volver'],
  retry: ['Retry what is missing', 'Reintentar lo que falta'],
  verifiedOne: ['1 file verified', '1 archivo verificado'],
  verifiedMany: ['{count} files verified', '{count} archivos verificados'],
  shrank: ['{size} became {archived} · {folder}', '{size} quedaron en {archived} · {folder}'],
  unreadOne: ['1 item could not be read, so it is not in the backup:', '1 elemento no se pudo leer y no está en el respaldo:'],
  unreadMany: ['{count} items could not be read, so they are not in the backup:', '{count} elementos no se pudieron leer y no están en el respaldo:'],
  more: ['and {count} more', 'y {count} más'],
  noBrewfile: ['Homebrew did not answer, so its list is missing.', 'Homebrew no respondió, así que falta su lista.'],

  leavingTitle: ['A backup is running', 'Hay un respaldo en curso'],
  leavingText: ['If you quit now, it is cancelled. The files already verified stay in the backup.', 'Si sales ahora, se cancela. Los archivos ya verificados se quedan en el respaldo.'],
  keepGoing: ['Keep backing up', 'Seguir respaldando'],
  leave: ['Cancel and quit', 'Cancelar y salir'],

  accessTitle: ['Let me read your folders', 'Déjame leer tus carpetas'],
  accessText: ['macOS protects Pictures, Music and other folders. Without Full Disk Access, the backup could be missing files.', 'macOS protege Imágenes, Música y otras carpetas. Sin Acceso total al disco, al respaldo le podrían faltar archivos.'],
  accessOpen: ['Open System Settings with the button', 'Abre Ajustes del Sistema con el botón'],
  accessTurnOn: ['Turn on Backup vlv in the list', 'Activa Backup vlv en la lista'],
  accessBack: ['Come back here. macOS may ask to reopen the app', 'Vuelve aquí. macOS puede pedir abrir de nuevo la app'],
  accessNote: ['Nothing leaves your Mac except to the place that you choose.', 'Nada sale de tu Mac, salvo al lugar que tú elijas.'],
  openSettings: ['Open System Settings', 'Abrir Ajustes del Sistema'],
  notNow: ['Not now', 'Ahora no'],

  'tab.general': ['General', 'General'],
  'tab.about': ['About', 'Acerca de'],
  language: ['Language', 'Idioma'],
  theme: ['Theme', 'Tema'],
  'theme.system': ['System', 'Sistema'],
  'theme.dark': ['Dark', 'Oscuro'],
  'theme.light': ['Light', 'Claro'],
  openWhenDone: ['Open the folder at the end', 'Abrir la carpeta al terminar'],
  openWhenDoneText: ['Shows the finished backup in Finder.', 'Muestra el respaldo terminado en Finder.'],
  access: ['Full Disk Access', 'Acceso total al disco'],
  accessOn: ['Allowed. The backup can read all your folders.', 'Permitido. El respaldo puede leer todas tus carpetas.'],
  accessOff: ['Not allowed. The backup could be missing files.', 'Sin permiso. Al respaldo le podrían faltar archivos.'],

  version: ['Version', 'Versión'],
  tagline: ['Your backup, when you want it.', 'Tu respaldo, cuando tú quieras.'],
  'link.author': ['Author', 'Autor'],
  'link.license': ['MIT License', 'Licencia MIT'],
  by: ['Made by VlV', 'Hecho por VlV'],

  brokenTitle: ['Your settings are damaged', 'Tus ajustes están dañados'],
  brokenSub: ['The file is kept aside, and the app starts over. Your backups are not touched.', 'El archivo se guarda aparte y la app empieza de cero. Tus respaldos no se tocan.'],
  startOver: ['Start over', 'Empezar de cero'],
  close: ['Close', 'Cerrar'],

  today: ['today', 'hoy'],
  yesterday: ['yesterday', 'ayer'],
  days: ['{count} days ago', 'hace {count} días'],
  months: ['{count} months ago', 'hace {count} meses'],

  'error.busy': ['A backup is already running', 'Ya hay un respaldo en curso'],
  'error.no_destination': ['Choose where to save first', 'Primero elige dónde guardar'],
  'error.disconnected': ['The destination is not connected', 'El destino no está conectado'],
  'error.nothing': ['Select at least one section', 'Marca al menos una sección'],
  'error.inside_source': ['That folder is part of the backup. Choose one outside it.', 'Esa carpeta es parte del respaldo. Elige una que esté fuera.'],
  'error.read_only': ['macOS cannot write in that folder', 'macOS no puede escribir en esa carpeta'],
  'error.settings': ['Your settings could not be read', 'No se pudieron leer tus ajustes'],
  'error.save': ['The change could not be saved', 'No se pudo guardar el cambio'],
  'error.denied': ['macOS did not allow it', 'macOS no lo permitió'],
  'error.no_space': ['There is no space left', 'Ya no hay espacio'],
  'error.too_big': ['That disk does not accept files this large', 'Ese disco no acepta archivos tan grandes'],
  'error.verify': ['The copy did not match, so it was deleted', 'La copia no coincidió, así que se borró'],
  'error.write': ['It could not be written', 'No se pudo escribir'],
  'error.tar': ['macOS could not pack it', 'macOS no pudo empaquetarla'],
  'error.brave_open': ['Brave was open', 'Brave estaba abierto'],
  'error.missing': ['It is no longer there', 'Ya no está'],
  'error.other': ['Something went wrong', 'Algo salió mal'],
} satisfies Record<string, [string, string]>;

export type Key = keyof typeof messages;

class Language {
  current = $state<'en' | 'es'>('en');
}
export const language = new Language();

export function t(key: Key, values: Record<string, string | number> = {}): string {
  const text = messages[key][language.current === 'es' ? 1 : 0];
  return text.replace(/\{(\w+)\}/g, (hole, name) => String(values[name] ?? hole));
}

/** Picks the text for one or for several. */
export const count = (one: Key, many: Key, amount: number) => t(amount === 1 ? one : many, { count: amount });

/** The text for a code that comes from Rust, or a general one. */
export function coded(code: string): string {
  const key = `error.${code}`;
  return t(key in messages ? (key as Key) : 'error.other');
}

export function size(bytes: number): string {
  if (bytes >= 0.95e12) return `${(bytes / 1e12).toFixed(1)} TB`;
  if (bytes >= 0.95e9) return `${(bytes / 1e9).toFixed(1)} GB`;
  if (bytes >= 0.95e6) return `${Math.round(bytes / 1e6)} MB`;
  return `${Math.ceil(bytes / 1e3)} KB`;
}

/** `6:12`, or `1:06:12` after an hour. */
export function duration(seconds: number): string {
  const whole = Math.max(0, Math.round(seconds));
  const two = (value: number) => String(value).padStart(2, '0');
  const [hours, minutes] = [Math.floor(whole / 3600), Math.floor(whole / 60) % 60];
  return hours ? `${hours}:${two(minutes)}:${two(whole % 60)}` : `${minutes}:${two(whole % 60)}`;
}

/** The hour of a Unix time, on this Mac. */
export const clock = (time: number) =>
  new Intl.DateTimeFormat(language.current === 'es' ? 'es-MX' : 'en-US', { hour: 'numeric', minute: '2-digit' }).format(new Date(time * 1000));

/** Days of the calendar: what happened last night was yesterday. */
export function ago(time: number, now = Date.now() / 1000): string {
  const midnight = (at: number) => new Date(at * 1000).setHours(0, 0, 0, 0);
  const days = Math.max(0, Math.round((midnight(now) - midnight(time)) / 86_400_000));
  if (days < 1) return t('today');
  if (days < 2) return t('yesterday');
  return days < 60 ? t('days', { count: days }) : t('months', { count: Math.round(days / 30) });
}
