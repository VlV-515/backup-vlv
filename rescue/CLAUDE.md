# Herramienta de rescate

Notas para trabajar en `respaldo-mac.sh`. La app restaura sus respaldos y desde la 0.2.0 ya no lo copia dentro de los suyos, pero los archivos usan el mismo formato: si cambias nombres, rutas o la forma de restaurar, cambia también `src-tauri/src/sections.rs` y corre las pruebas de Rust, que restauran con este script.

## Qué es esto

Un solo script bash para macOS (sin dependencias externas, no hay build ni linter), del que nació la app: `respaldo-mac.sh` respalda carpetas y configuración personal a `~/Downloads/DiaMesAño/` (ej. `03DIC2026`) y también las restaura. Sin argumentos abre un menú interactivo (si hay TTY; si no, muestra la ayuda). `probar-ida-y-vuelta.sh` es la prueba de aceptación. `restaurar-brave.sh` se retiró: su lógica vive en `cmd_restaurar`.

El usuario escribe y espera todo en español (mensajes, ayuda, comentarios). Mantenerlo así.

## Comandos

```bash
bash -n respaldo-mac.sh                      # chequeo de sintaxis (no hay linter)
./probar-ida-y-vuelta.sh                     # respaldo + restauración con HOME falso y comparación (seguro)
./respaldo-mac.sh                            # menú interactivo
./respaldo-mac.sh respaldar [--full] [--solo a,b] [--guardar-en /ruta]
./respaldo-mac.sh restaurar <carpeta|.tar.gz> [--solo a,b] [--mezclar] [--destino /ruta] [--dry-run] [--si] [--con-brew]
./respaldo-mac.sh lista | ayuda
```

Las banderas sueltas `--full`/`--solo` sin subcomando equivalen a `respaldar`.

`respaldar` lee datos reales (`~/Pictures`, `~/.ssh`, etc.) y escribe hasta decenas de GB en `~/Downloads`. **No lo corras con el `HOME` real para probar.** Prueba siempre con un `HOME` falso (o usa `probar-ida-y-vuelta.sh`):

```bash
HOME=/ruta/fh PATH=/ruta/bin:/usr/bin:/bin ./respaldo-mac.sh respaldar --solo sites
```

con el árbol `fh/` armado a mano (incluye `Downloads/`) y, si hace falta, un `pgrep` falso en `bin/` para simular Brave/Claude abiertos o cerrados. Restaura de prueba siempre con `--destino`. Usa el directorio scratchpad de la sesión, no `/tmp`.

Para ver barra de progreso o menú con flechas hay que correr el script en un pseudo-terminal; `script -q /dev/null` falla a veces, así que usa `pty.fork()` de `python3 -I` (envía `\x1b[B` para ↓) y quita escapes con `sed` antes de leer la salida. Sin TTY los colores se apagan solos y el menú cae a modo numerado.

## Arquitectura de `respaldo-mac.sh`

Orden del archivo: re-exec → datos de secciones → pantalla/progreso → motor tar + `iniciar_sesion` → ayuda → `cmd_respaldar` → `cmd_restaurar` → menú → `main` (despachador). Cada subcomando llama a `iniciar_sesion` (temporales, log de errores, traps); el menú los invoca en subshell `( cmd_… )` para sobrevivir a sus `exit`. Al terminar un respaldo o una restauración real desde el menú el programa se cierra sin preguntar (así el prompt de la terminal marca la hora de fin; el respaldo además abre la carpeta); ver respaldos, ayuda y cancelar vuelven al menú. Con `set -e`, las funciones cuyo último comando es un `[ … ] && …` deben terminar en `return 0`.

Flujo único: parsear banderas, resolver secciones, escanear tamaños, y luego uno de dos modos.

- **Modelo de secciones**: `SEC_KEYS`/`SEC_NOMS` (orden canónico, claves en minúscula y nombre de archivo) más tres funciones que hay que tocar juntas al agregar una sección: `items_de` (rutas, formato `ruta_en_HOME|destino_en_sección|nombre_a_mostrar|opcional`), `normaliza` (alias de `--solo`) y el texto de `mostrar_ayuda`. `excl_sec` declara patrones a excluir (hoy solo cachés de Brave). `opcional=1` omite en silencio lo que no exista; una sección cuyos items son todos opcionales se oculta en el respaldo completo y solo avisa si se pidió con `--solo`. La ruta especial `@brewfile` no se copia: se genera con `brew bundle dump` a `$TMPD/gen/Brewfile`.
- **Modo seccionado (default)**: sin copia intermedia. Por sección arma un staging de symlinks en `$TMPD/stage/<Nombre>-<FECHA>/` y corre `tar -cH` (el `-H` sigue los symlinks de la línea de comandos pero no los de adentro), así el archivo queda con la carpeta contenedora fechada. Las exclusiones van como `--exclude "*/patrón"` vía `TAR_EXTRA`.
- **Modo `--full`**: copia a `~/Downloads/<FECHA>/` (con `cp -R`, o `rsync -a --exclude` si la sección tiene exclusiones) y comprime todo en un solo `<FECHA>.tar.gz`; la carpeta copiada se conserva. La sección `claude` cae bajo `Claudio/`, el resto en la raíz con su ruta de destino.
- **Destino externo (`--guardar-en`, NAS/disco)**: solo modo seccionado. La carpeta debe existir (un NAS desconectado no debe llenar el disco local). Cada sección se comprime con `tar` directo al destino como `*.parcial`, se verifica con `gzip -t` y se renombra; no hay copia local. Si falla `tar` o la verificación, borra el parcial y `pista_faltan` muestra el comando `--solo` con lo que falta. No probar contra volúmenes reales: usa una carpeta del scratchpad.
- **Segundo respaldo del día**: lo crea la app como `27DIC2026-2`; los archivos de adentro conservan la fecha sin sufijo, y `listar_respaldos` también lo muestra.
- **Colisiones**: seccionado puede correr varias veces el mismo día y suma secciones a la misma carpeta; aborta antes de tocar nada si alguna ya existe. `--full` aborta si existe la carpeta o el `.tar.gz` del día.
- **Brave abierto**: en el respaldo completo la sección se omite con aviso; con `--solo brave` aborta. Se filtra al armar `SEL_KEYS`, antes de construir los items.
- **Archivos ilegibles**: no abortan. `cp`/`tar` con error no fatal dejan la sección como "listo con avisos" (estado 4) y el detalle va a `~/Downloads/<FECHA>-errores.log` (se acumula con fecha). Es fatal solo si `tar` no deja archivo o el error parece de escritura/espacio, y entonces borra el archivo parcial.

### Motor de progreso

- Estados por item/sección: 0 pendiente, 1 en curso, 2 listo, 3 omitido, 4 listo con avisos.
- `bloque`/`barra` redibujan N filas + barra + tiempos en su lugar con escapes ANSI (cursor arriba `\033[NA`) y `BLOQUE_L` guarda cuántas líneas ocupa; `fin` baja el cursor debajo. Si el terminal es más angosto que las líneas, el redibujado se rompe.
- El avance de `tar` sale de `-vv`: `lanzar_tar` manda stderr a un FIFO que lee un `awk` que suma el campo de tamaño (`$6`) de las líneas `a perms ...` y escribe el acumulado en `$PROG`. Asume que el grupo del archivo no tiene espacios. tar lista un archivo al empezarlo, por eso se reporta lo ya terminado y la barra se queda quieta con archivos enormes. `terminar_tar` recoge códigos de salida.
- `apartar_ilegibles` excluye antes lo que no se puede leer y lo anota: si `tar` no puede abrir un archivo, abandona el resto de esa carpeta sin decirlo.
- Tamaños con `du -sAk` (tamaño aparente, comparable con lo que reporta `tar`); `tam_sin_excl` resta las carpetas excluidas con `find -prune`.

### Restaurar

- Detecta tres formatos: carpeta seccionada (`<Nombre>-FECHA.tar.gz` por sección, que adentro traen `<Nombre>-FECHA/<dest>`), `FECHA.tar.gz` de `--full` (se extrae entero a un temporal; `claude` va bajo `Claudio/`) o la carpeta `--full` ya descomprimida.
- Orden fijo `ORDEN_REST`: home, ssh, gpg, tauri, desktop, pictures, documents, music, sites, brave, claude (siempre al final). Brave y Claude/Claude Code abiertos bloquean (salvo `--destino`).
- Reemplazar (default) mueve lo existente a `<ruta>.antes-FECHA-HORA[-n]` y copia con `ditto`; mezclar usa `rsync -a --update` / `cp` si es más nuevo. Nunca borra. Tras ssh/gpg/tauri ajusta permisos (700 carpetas, 600 llaves, 644 `.pub`). El Brewfile va a `~/Brewfile` y al final se imprime `brew bundle install --file="$HOME/Brewfile"` (o se corre con `--con-brew`).
- `descomprimir` revisa el archivo con `gzip -t` antes de usarlo. Si está dañado o no hay espacio, esa sección falla y no se toca nada de ella; las demás siguen y el código de salida no es 0.
- `apartar` mueve lo que había. macOS no deja mover Escritorio, Documentos, Imágenes ni Música: ahí mueve lo de adentro.
- `respaldar` copia el propio script dentro de cada carpeta de respaldo (`copiar_herramienta`) para restaurar en otro Mac.

## Restricciones del entorno

- Debe correr con `/bin/bash` 3.2 de macOS: sin arrays asociativos, `mapfile`, `${var,,}`; con `set -u` los arrays vacíos exigen la forma `${arr[@]+"${arr[@]}"}`. Evitar `< <(...)`: usar `<<< "$(...)"`.
- `restaurar` también entiende las carpetas propias de la app: `Carpeta-Trabajo›Videos-FECHA.tar.gz` va en `~/Trabajo/Videos`. `agregar_carpetas` las suma a las secciones; el menú las muestra y se pueden elegir ahí, pero no con `--solo`.
- `restaurar` abre los respaldos con contraseña de la app (`.tar.gz.age`) con la copia de la app que viene dentro (`Backup vlv.app.zip`), o la de `/Applications`. Cada archivo se descifra completo en la carpeta temporal antes de usarlo. Lo prueba `src-tauri/tests/rescue.rs`.
- El script se relanza en bash si los llaman con `sh script` (modo POSIX, donde la sintaxis de arriba falla). Mantener ese bloque inicial.
- En una terminal UTF-8, `$variable…` (variable pegada a un carácter no ASCII) se lee como otra variable y detiene el script. Escribir `${variable}…`.
- Herramientas BSD de macOS: `stat -f %z`, `sed -i ''`, `xargs` que no corre con entrada vacía.
- Carpetas protegidas por macOS (Pictures, Music, Documents, `Library/...`): la Terminal necesita "Acceso total al disco". El script detecta lectura denegada con `ls` y avisa en vez de dejar un respaldo vacío.

## Datos sensibles

Los archivos de las secciones `ssh`, `gpg`, `tauri`, `claude` (incluye `~/.claude.json`), `home` (`.config/gh`, `.zsh_history`) y `brave` contienen llaves, tokens o sesiones sin cifrar. Nunca imprimas su contenido al verificar un respaldo (cuenta filas con `sqlite3 ... 'select count(*)'`, no el contenido). Brave cifra contraseñas y cookies con una llave del Keychain de cada Mac, por eso al restaurar en otro Mac no se descifran; el script lo avisa al final.
