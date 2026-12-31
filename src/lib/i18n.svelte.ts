import type { Known, Section } from './types';

/** Interface texts: `key: [English, Spanish]`. */
export const messages = {
  'nav.backup': ['Back up', 'Respaldar'],
  'nav.restore': ['Restore', 'Restaurar'],
  'nav.backups': ['My backups', 'Mis respaldos'],
  'nav.settings': ['Settings', 'Ajustes'],

  appName: ['Backup vlv', 'Backup vlv'],

  'section.claude': ['Claude', 'Claude'],
  'about.claude': ['Settings and conversations', 'Ajustes y conversaciones'],
  'section.ssh': ['SSH keys', 'Llaves SSH'],
  'about.ssh': ['Your .ssh folder', 'Tu carpeta .ssh'],
  'section.gpg': ['GPG keys', 'Llaves GPG'],
  'about.gpg': ['Your .gnupg folder', 'Tu carpeta .gnupg'],
  'section.tauri': ['Tauri keys', 'Llaves Tauri'],
  'about.tauri': ['Your .tauri folder', 'Tu carpeta .tauri'],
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

  addFolder: ['Add a folder', 'Agregar carpeta'],
  addFolderText: ['Another one of your home folder', 'Otra de tu carpeta de inicio'],
  removeFolder: ['Remove from the list. The folder stays', 'Quitar de la lista. La carpeta se queda'],
  leftOutOne: ['1 folder left out, node_modules or target', '1 carpeta fuera, node_modules o target'],
  leftOutMany: ['{count} folders left out, node_modules or target', '{count} carpetas fuera, node_modules o target'],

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

  claudeOpen: ['Open: it will be skipped', 'Abierto: se omitirá'],
  claudeCodeOpen: ['Open in a terminal: it will be skipped', 'Abierto en una terminal: se omitirá'],
  quitClaude: ['Quit Claude', 'Cerrar Claude'],

  restore: ['Restore', 'Restaurar'],
  onlyCheck: ['Only check', 'Solo revisar'],
  onlyCheckTitle: ['Reads the backup and changes nothing', 'Lee el respaldo sin cambiar nada'],
  existingTitle: ['What is there now', 'Lo que ya tienes'],
  'mode.replace': ['Replace', 'Reemplazar'],
  'mode.merge': ['Merge', 'Mezclar'],
  'modeText.replace': ['It is set aside with another name. Nothing is deleted.', 'Se aparta con otro nombre. No se borra nada.'],
  'modeText.merge': ['Adds what is missing and updates what is older.', 'Agrega lo que falta y actualiza lo más viejo.'],
  whereTitle: ['Where', 'Dónde'],
  whereHome: ['In its place on this Mac', 'En su lugar en este Mac'],
  thisMac: ['This Mac', 'Este Mac'],
  anotherFolder: ['Another folder…', 'Otra carpeta…'],
  oneFileTitle: ['This backup is a single file', 'Este respaldo es un solo archivo'],
  oneFileText: ['It has to be read whole to know what it has. It can take a few minutes.', 'Hay que leerlo completo para saber qué trae. Puede tardar unos minutos.'],
  readIt: ['Read it', 'Leerlo'],
  readingIt: ['Reading… {percent} %', 'Leyendo… {percent} %'],

  chooseFiles: ['Choose files', 'Elegir archivos'],
  filesOf: ['Files of {name}', 'Archivos de {name}'],
  filesOne: ['1 chosen', '1 elegido'],
  filesMany: ['{count} chosen', '{count} elegidos'],
  noFiles: ['Check files or folders', 'Marca archivos o carpetas'],
  search: ['Search by name', 'Buscar por nombre'],
  nothingFound: ['Nothing has that name', 'Nada tiene ese nombre'],
  emptyFolder: ['This folder is empty', 'Esta carpeta está vacía'],
  openFolderOf: ['Open {name}', 'Abrir {name}'],
  confirmFilesOne: ['Restore 1 item?', '¿Restaurar 1 elemento?'],
  confirmFilesMany: ['Restore {count} items?', '¿Restaurar {count} elementos?'],

  'list.backups': ['Backups', 'Respaldos'],
  'list.history': ['History', 'Historial'],
  noHistory: ['What the app does from now on appears here.', 'Aquí aparece lo que haga la app desde ahora.'],
  'past.backup': ['Backup', 'Respaldo'],
  'past.restore': ['Restoration', 'Restauración'],
  'past.check': ['Check', 'Revisión'],
  'past.whole': ['Complete', 'Completo'],
  'past.notes': ['With notes', 'Con avisos'],
  'past.partial': ['Something was missing', 'Faltó algo'],
  'past.cancelled': ['Cancelled', 'Cancelado'],
  'past.nothing': ['Nothing was done', 'No se hizo nada'],

  clean: ['Clean up…', 'Limpiar…'],
  cleanTitle: ['Clean up old backups', 'Limpiar respaldos viejos'],
  cleanKeep: ['Copies to keep of each section', 'Copias que se quedan de cada sección'],
  cleanText: ['These are no longer needed for that. They go to the Trash, {size} in total:', 'Estos ya no hacen falta para eso. Se van a la Papelera, {size} en total:'],
  cleanNothing: ['There is nothing to clean: every backup is needed for that.', 'No hay nada que limpiar: todos hacen falta para eso.'],
  toTrash: ['Move to the Trash', 'Mover a la Papelera'],
  cleanedOne: ['1 backup is in the Trash. The space is free when you empty it.', '1 respaldo está en la Papelera. El espacio se libera al vaciarla.'],
  cleanedMany: ['{count} backups are in the Trash. The space is free when you empty it.', '{count} respaldos están en la Papelera. El espacio se libera al vaciarla.'],

  backupsOne: ['1 backup', '1 respaldo'],
  backupsMany: ['{count} backups', '{count} respaldos'],
  lookElsewhere: ['Look in another folder', 'Buscar en otra carpeta'],
  looking: ['Looking for backups…', 'Buscando respaldos…'],
  noBackups: ['No backups here', 'Aquí no hay respaldos'],
  noBackupsText: ['Choose the folder of your NAS or disk that has them.', 'Elige la carpeta de tu NAS o disco donde están.'],
  destinationOff: ['{name} is not connected, so its backups are missing.', '{name} no está conectado, así que faltan sus respaldos.'],
  numbered: ['{date} · no. {number}', '{date} · n.º {number}'],
  singleFile: ['a single file', 'un solo archivo'],
  show: ['Show', 'Mostrar'],

  confirmOne: ['Restore 1 section?', '¿Restaurar 1 sección?'],
  confirmMany: ['Restore {count} sections?', '¿Restaurar {count} secciones?'],
  confirmNew: ['Nothing there yet: only new files are added.', 'Ahí no hay nada todavía: solo se agregan archivos.'],
  confirmReplace: ['This is already there. It stays next to the restored one, with “.antes-” and the date in its name:', 'Esto ya existe. Se queda junto a lo restaurado, con «.antes-» y la fecha en su nombre:'],
  confirmMerge: ['This is already there. Newer files stay; the older ones that are updated are set aside with “.antes-”:', 'Esto ya existe. Lo más nuevo se queda; lo viejo que se actualice se aparta con «.antes-»:'],

  preparing: ['Preparing…', 'Preparando…'],
  'percent.backup': ['Backing up {percent} %', 'Respaldando {percent} %'],
  'percent.restore': ['Restoring {percent} %', 'Restaurando {percent} %'],
  'percent.check': ['Checking {percent} %', 'Revisando {percent} %'],
  elapsed: ['Time elapsed: {time}', 'Tiempo transcurrido: {time}'],
  remaining: ['time left: {time}', 'tiempo faltante: {time}'],
  cancel: ['Cancel', 'Cancelar'],
  cancelling: ['Cancelling…', 'Cancelando…'],
  'state.waiting': ['Waiting', 'En espera'],
  'state.packing': ['{percent} % · compressing', '{percent} % · comprimiendo'],
  'state.verifying': ['{percent} % · verifying', '{percent} % · verificando'],
  'state.verified': ['Verified · {size}', 'Verificado · {size}'],
  'state.warned': ['With notes · {size}', 'Con avisos · {size}'],
  'state.skipped': ['Skipped', 'Omitido'],
  'state.unpacking': ['{percent} % · unpacking', '{percent} % · descomprimiendo'],
  'state.restored': ['Restored', 'Restaurado'],
  'state.checking': ['{percent} % · checking', '{percent} % · revisando'],
  withNotes: ['With notes', 'Con avisos'],
  goodOne: ['Good · 1 file', 'En buen estado · 1 archivo'],
  goodMany: ['Good · {count} files', 'En buen estado · {count} archivos'],
  'failed.backup': ['Not saved', 'No se guardó'],
  'failed.restore': ['Not restored', 'No se restauró'],
  'failed.check': ['Not good', 'Con fallas'],
  'state.cancelled': ['Cancelled', 'Cancelado'],

  'done.backup.whole': ['Backup complete', 'Respaldo completo'],
  'done.backup.notes': ['Backup complete, with notes', 'Respaldo completo, con avisos'],
  'done.backup.partial': ['Some sections were not saved', 'Faltaron secciones'],
  'done.backup.cancelled': ['Backup cancelled', 'Respaldo cancelado'],
  'done.backup.nothing': ['Nothing was saved', 'No se guardó nada'],
  'done.restore.whole': ['Everything is restored', 'Todo restaurado'],
  'done.restore.notes': ['Restored, with notes', 'Restaurado, con avisos'],
  'done.restore.partial': ['Some sections are missing', 'Faltaron secciones'],
  'done.restore.cancelled': ['Restoration cancelled', 'Restauración cancelada'],
  'done.restore.nothing': ['Nothing was restored', 'No se restauró nada'],
  'done.check.whole': ['The backup is good', 'El respaldo está bien'],
  'done.check.notes': ['The backup is good, with notes', 'El respaldo está bien, con avisos'],
  'done.check.partial': ['Some sections are not good', 'Hay secciones con fallas'],
  'done.check.cancelled': ['Check cancelled', 'Revisión cancelada'],
  'done.check.nothing': ['Nothing could be read', 'No se pudo leer nada'],
  restoredOne: ['1 section restored', '1 sección restaurada'],
  restoredMany: ['{count} sections restored', '{count} secciones restauradas'],
  checkedOne: ['1 section read whole. Nothing changed on this Mac.', '1 sección leída completa. Nada cambió en este Mac.'],
  checkedMany: ['{count} sections read whole. Nothing changed on this Mac.', '{count} secciones leídas completas. Nada cambió en este Mac.'],
  keptTitle: ['What was there before is here. Delete it when you no longer need it:', 'Lo que había antes está aquí. Bórralo cuando ya no lo necesites:'],
  setAside: ['previous one kept', 'se guardó lo anterior'],
  unrestoredOne: ['1 item could not be restored:', '1 elemento no se pudo restaurar:'],
  unrestoredMany: ['{count} items could not be restored:', '{count} elementos no se pudieron restaurar:'],
  brewHint: ['To install what Homebrew had, run this in Terminal:', 'Para instalar lo que tenía Homebrew, corre esto en Terminal:'],
  noApp: ['The copy of the app could not be saved in the backup. Your files are fine.', 'No se pudo guardar la copia de la app en el respaldo. Tus archivos están bien.'],
  times: ['Time to complete: {time} · from {start} to {end}', 'Tiempo en completar: {time} · de {start} a {end}'],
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

  'leaving.backup.title': ['A backup is running', 'Hay un respaldo en curso'],
  'leaving.backup.text': ['If you quit now, it is cancelled. The files already verified stay in the backup.', 'Si sales ahora, se cancela. Los archivos ya verificados se quedan en el respaldo.'],
  keepGoing: ['Keep backing up', 'Seguir respaldando'],
  leave: ['Cancel and quit', 'Cancelar y salir'],

  'leaving.restore.title': ['A restoration is running', 'Hay una restauración en curso'],
  'leaving.restore.text': ['If you quit now, it is cancelled. The sections already restored stay, and the current one stays as it was.', 'Si sales ahora, se cancela. Lo ya restaurado se queda y la sección en curso queda como estaba.'],
  'leaving.check.title': ['The backup is being read', 'Se está leyendo el respaldo'],
  'leaving.check.text': ['If you quit now, it is cancelled. Nothing changes.', 'Si sales ahora, se cancela. Nada cambia.'],
  keepOpen: ['Stay here', 'Quedarme aquí'],

  accessTitle: ['Let me read your folders', 'Déjame leer tus carpetas'],
  accessText: ['macOS protects Pictures, Music and other folders. Without Full Disk Access, the backup could be missing files.', 'macOS protege Imágenes, Música y otras carpetas. Sin Acceso total al disco, al respaldo le podrían faltar archivos.'],
  accessOpen: ['Open System Settings with the button', 'Abre Ajustes del Sistema con el botón'],
  accessTurnOn: ['Turn on Backup vlv in the list', 'Activa Backup vlv en la lista'],
  accessBack: ['Come back here. macOS may ask to reopen the app', 'Vuelve aquí. macOS puede pedir abrir de nuevo la app'],
  accessNote: ['Your files only go to the place that you choose.', 'Tus archivos solo van al lugar que tú elijas.'],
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
  notifyWhenDone: ['Tell me when it ends', 'Avisarme al terminar'],
  notifyWhenDoneText: ['A notification, only if you are in another app.', 'Una notificación, solo si estás en otra app.'],
  skipRebuildable: ['Leave out what can be built again', 'Dejar fuera lo que se puede regenerar'],
  skipRebuildableText: ['The node_modules and target folders of your projects.', 'Las carpetas node_modules y target de tus proyectos.'],
  password: ['Protect with a password', 'Proteger con contraseña'],
  passwordOff: ['New backups can be opened by anyone who has the disk.', 'Quien tenga el disco puede abrir los respaldos nuevos.'],
  passwordOn: ['New backups need it. This Mac remembers it for you.', 'Los respaldos nuevos la piden. Este Mac la recuerda por ti.'],
  changePassword: ['Change…', 'Cambiar…'],
  newPassword: ['Choose a password', 'Elige una contraseña'],
  newPasswordText: ['It is needed to restore on another Mac. If you lose it, nobody can open these backups: write it down somewhere else, not only on this Mac.', 'Hará falta para restaurar en otro Mac. Si la pierdes, nadie podrá abrir estos respaldos: anótala en otro lugar, no solo en este Mac.'],
  passwordField: ['Password, 8 characters or more', 'Contraseña, 8 caracteres o más'],
  repeatField: ['Write it again', 'Escríbela otra vez'],
  notSame: ['They are not the same', 'No son iguales'],
  showPassword: ['Show', 'Mostrar'],
  usePassword: ['Use this password', 'Usar esta contraseña'],
  openPassword: ['This backup has a password', 'Este respaldo tiene contraseña'],
  openPasswordText: ['Write the one that you chose when it was made.', 'Escribe la que elegiste cuando se hizo.'],
  oldPassword: ['Password', 'Contraseña'],
  unlock: ['Open', 'Abrir'],
  withPassword: ['with password', 'con contraseña'],
  access: ['Full Disk Access', 'Acceso total al disco'],
  accessOn: ['Allowed. The backup can read all your folders.', 'Permitido. El respaldo puede leer todas tus carpetas.'],
  accessOff: ['Not allowed. The backup could be missing files.', 'Sin permiso. Al respaldo le podrían faltar archivos.'],

  autoUpdate: ['Look for updates', 'Buscar actualizaciones'],
  autoUpdateText: ['On opening the app and every 6 hours, in GitHub. It sends nothing of yours and installs nothing on its own.', 'Al abrir la app y cada 6 horas, en GitHub. No envía nada tuyo ni instala nada por su cuenta.'],
  updateCheck: ['Check now', 'Buscar ahora'],
  updateLooking: ['Checking…', 'Buscando…'],
  youHave: ['You have version {version}.', 'Tienes la versión {version}.'],
  updateNone: ['It is the newest one.', 'Es la más reciente.'],
  updateTo: ['Update to {version}', 'Actualizar a {version}'],
  updateTitle: ['Version {version} is available', 'Ya está la versión {version}'],
  updateRestart: ['The app restarts. Your backups and settings stay.', 'La app se reinicia. Tus respaldos y ajustes se quedan.'],
  updateWait: ['Something is running. You can update when it ends.', 'Hay algo en curso. Podrás actualizar cuando termine.'],
  updateDownloading: ['Downloading: {percent} %', 'Descargando: {percent} %'],
  updateInstalling: ['Installing…', 'Instalando…'],
  updateNow: ['Update and restart', 'Actualizar y reiniciar'],
  later: ['Later', 'Más tarde'],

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

  'error.busy': ['Something is already running', 'Ya hay algo en curso'],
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
  'error.unfinished': ['Something changed while it was read. Try again', 'Algo cambió mientras se leía. Intenta de nuevo'],
  'error.locked': ['It has another password', 'Tiene otra contraseña'],
  'error.wrong_password': ['That is not the password', 'Esa no es la contraseña'],
  'error.short_password': ['It needs 8 characters or more', 'Necesita 8 caracteres o más'],
  'error.no_password': ['The password is no longer in this Mac', 'La contraseña ya no está en este Mac'],
  'error.keychain': ['The Keychain of macOS could not be used', 'No se pudo usar el Llavero de macOS'],
  'error.no_trash': ['That disk has no Trash, so nothing was deleted. Use Show and delete it in Finder', 'Ese disco no tiene Papelera, así que no se borró nada. Usa Mostrar y bórralo en Finder'],
  'error.outside_home': ['Choose a folder inside your home folder', 'Elige una carpeta dentro de tu carpeta de inicio'],
  'error.already_saved': ['That folder is already in the list, or has one that is', 'Esa carpeta ya está en la lista o contiene una que ya está'],
  'error.holds_destination': ['Your backups are saved in that folder', 'En esa carpeta se guardan tus respaldos'],
  'error.bad_name': ['That name cannot be used for a file. Rename the folder', 'Ese nombre no sirve para un archivo. Cambia el nombre de la carpeta'],
  'error.claude_open': ['Claude was open', 'Claude estaba abierto'],
  'error.damaged': ['The file of the backup is damaged', 'El archivo del respaldo está dañado'],
  'error.holds_backup': ['The backup is inside that folder. Move it somewhere else, or merge', 'El respaldo está dentro de esa carpeta. Muévelo a otro lugar o usa Mezclar'],
  'error.no_backups': ['There are no backups in that folder', 'En esa carpeta no hay respaldos'],
  'error.gone': ['That backup is no longer there', 'Ese respaldo ya no está'],
  'error.no_target': ['Choose the folder again', 'Elige de nuevo la carpeta'],
  'error.unread': ['The backup has to be read first', 'Primero hay que leer el respaldo'],
  'error.update_off': ['This build does not update itself. Download new versions from GitHub', 'Esta compilación no se actualiza sola. Descarga las versiones nuevas desde GitHub'],
  'error.update_network': ['GitHub could not be reached for the update', 'No se pudo consultar la actualización en GitHub'],
  'error.update_signature': ['The update does not have a valid signature from the author, so it was not installed', 'La actualización no tiene una firma válida del autor, así que no se instaló'],
  'error.update': ['The update could not be installed. Check that the app is in Applications', 'No se pudo instalar la actualización. Revisa que la app esté en Aplicaciones'],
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

/** How to call a section, and what it is. An own folder is its name and its path. */
export const nameOf = (id: Section) => (id.startsWith('own:') ? id.slice(id.lastIndexOf('/') + 1 || 4) : t(`section.${id as Known}`));
export const aboutOf = (id: Section) => (id.startsWith('own:') ? `~/${id.slice(4)}` : t(`about.${id as Known}`));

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

/** `6:12 min`, or `1:06:12 h` after an hour. */
export function duration(seconds: number): string {
  const whole = Math.max(0, Math.round(seconds));
  const two = (value: number) => String(value).padStart(2, '0');
  const [hours, minutes] = [Math.floor(whole / 3600), Math.floor(whole / 60) % 60];
  return hours ? `${hours}:${two(minutes)}:${two(whole % 60)} h` : `${minutes}:${two(whole % 60)} min`;
}

/** The hour of a Unix time, on this Mac. */
export const clock = (time: number) =>
  new Intl.DateTimeFormat(language.current === 'es' ? 'es-MX' : 'en-US', { hour: 'numeric', minute: '2-digit' }).format(new Date(time * 1000));

/** The day of a Unix time, in words. */
export const moment = (time: number) => day(new Intl.DateTimeFormat('en-CA', { year: 'numeric', month: '2-digit', day: '2-digit' }).format(new Date(time * 1000)));

/** `2026-12-27` in words. */
export const day = (date: string) =>
  new Intl.DateTimeFormat(language.current === 'es' ? 'es-MX' : 'en-US', { day: 'numeric', month: 'long', year: 'numeric' }).format(new Date(`${date}T12:00`));

/** Days of the calendar: what happened last night was yesterday. */
export function ago(time: number, now = Date.now() / 1000): string {
  const midnight = (at: number) => new Date(at * 1000).setHours(0, 0, 0, 0);
  const days = Math.max(0, Math.round((midnight(now) - midnight(time)) / 86_400_000));
  if (days < 1) return t('today');
  if (days < 2) return t('yesterday');
  return days < 60 ? t('days', { count: days }) : t('months', { count: Math.round(days / 30) });
}
