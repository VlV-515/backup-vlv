# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Qué es esto

Dos scripts bash para macOS (sin dependencias externas, no hay build, lint ni suite de tests):

- `respaldo-mac.sh`: respaldo de carpetas y configuración personal a `~/Downloads/DiaMesAño/` (ej. `03DIC2026`). Internamente y en `--help` se llama `respaldo.sh`; es el mismo archivo.
- `restaurar-brave.sh`: restaura el perfil de Brave desde un respaldo hecho con `respaldo-mac.sh --solo brave` (o `--full`). Nunca borra: mueve el perfil actual a `Brave-Browser.antes-FECHA-HORA`.

El usuario escribe y espera todo en español (mensajes, ayuda, comentarios). Mantenerlo así.

## Comandos

```bash
bash -n respaldo-mac.sh                      # chequeo de sintaxis (no hay linter)
./respaldo-mac.sh --help | --lista           # ayuda / secciones y si cada ruta existe
./respaldo-mac.sh [--full] [--solo a,b]      # por defecto: un .tar.gz por sección
./restaurar-brave.sh <Brave-FECHA.tar.gz|carpeta> [--si] [--dry-run]
```

El primer script lee datos reales (`~/Pictures`, `~/.ssh`, etc.) y escribe hasta decenas de GB en `~/Downloads`. **No lo corras con el `HOME` real para probar.** Prueba siempre con un `HOME` falso:

```bash
HOME=/ruta/fh PATH=/ruta/bin:/usr/bin:/bin ./respaldo-mac.sh --solo sites
```

con el árbol `fh/` armado a mano (incluye `Downloads/`) y, si hace falta, un `pgrep` falso en `bin/` para simular Brave abierto/cerrado (`pgrep -x "Brave Browser"`). Usa el directorio scratchpad de la sesión, no `/tmp`.

Para ver la barra de progreso hay que correr el script en un pseudo-terminal; `script -q /dev/null` falla a veces en este entorno, así que usa `pty.fork()` de `python3 -I` y quita escapes con `sed` antes de leer la salida. Sin TTY los colores se apagan solos (`[ -t 1 ]`).

## Arquitectura de `respaldo-mac.sh`

Flujo único: parsear banderas, resolver secciones, escanear tamaños, y luego uno de dos modos.

- **Modelo de secciones**: `SEC_KEYS`/`SEC_NOMS` (orden canónico, claves en minúscula y nombre de archivo) más tres funciones que hay que tocar juntas al agregar una sección: `items_de` (rutas, formato `ruta_en_HOME|destino_en_sección|nombre_a_mostrar|opcional`), `normaliza` (alias de `--solo`) y el texto de `mostrar_ayuda`. `excl_sec` declara patrones a excluir (hoy solo cachés de Brave). `opcional=1` omite en silencio lo que no exista; una sección cuyos items son todos opcionales se oculta en el respaldo completo y solo avisa si se pidió con `--solo`. La ruta especial `@brewfile` no se copia: se genera con `brew bundle dump` a `$TMPD/gen/Brewfile`.
- **Modo seccionado (default)**: sin copia intermedia. Por sección arma un staging de symlinks en `$TMPD/stage/<Nombre>-<FECHA>/` y corre `tar -cH` (el `-H` sigue los symlinks de la línea de comandos pero no los de adentro), así el archivo queda con la carpeta contenedora fechada. Las exclusiones van como `--exclude "*/patrón"` vía `TAR_EXTRA`.
- **Modo `--full`**: copia a `~/Downloads/<FECHA>/` (con `cp -R`, o `rsync -a --exclude` si la sección tiene exclusiones) y comprime todo en un solo `<FECHA>.tar.gz`; la carpeta copiada se conserva. La sección `claude` cae bajo `Claudio/`, el resto en la raíz con su ruta de destino.
- **Colisiones**: seccionado puede correr varias veces el mismo día y suma secciones a la misma carpeta; aborta antes de tocar nada si alguna ya existe. `--full` aborta si existe la carpeta o el `.tar.gz` del día.
- **Brave abierto**: en el respaldo completo la sección se omite con aviso; con `--solo brave` aborta. Se filtra al armar `SEL_KEYS`, antes de construir los items.
- **Archivos ilegibles**: no abortan. `cp`/`tar` con error no fatal dejan la sección como "listo con avisos" (estado 4) y el detalle va a `~/Downloads/<FECHA>-errores.log` (se acumula con fecha). Es fatal solo si `tar` no deja archivo o el error parece de escritura/espacio, y entonces borra el archivo parcial.

### Motor de progreso

- Estados por item/sección: 0 pendiente, 1 en curso, 2 listo, 3 omitido, 4 listo con avisos.
- `bloque`/`barra` redibujan N filas + barra + tiempos en su lugar con escapes ANSI (cursor arriba `\033[NA`) y `BLOQUE_L` guarda cuántas líneas ocupa; `fin` baja el cursor debajo. Si el terminal es más angosto que las líneas, el redibujado se rompe.
- El avance de `tar` sale de `-vv`: `lanzar_tar` manda stderr a un FIFO que lee un `awk` que suma el campo de tamaño (`$6`) de las líneas `a perms ...` y escribe el acumulado en `$PROG`. Asume que el grupo del archivo no tiene espacios. tar lista un archivo al empezarlo, por eso se reporta lo ya terminado y la barra se queda quieta con archivos enormes. `terminar_tar` recoge códigos de salida.
- Tamaños con `du -sAk` (tamaño aparente, comparable con lo que reporta `tar`); `tam_sin_excl` resta las carpetas excluidas con `find -prune`.

## Restricciones del entorno

- Debe correr con `/bin/bash` 3.2 de macOS: sin arrays asociativos, `mapfile`, `${var,,}`; con `set -u` los arrays vacíos exigen la forma `${arr[@]+"${arr[@]}"}`. Evitar `< <(...)`: usar `<<< "$(...)"`.
- Ambos scripts se relanzan en bash si los llaman con `sh script` (modo POSIX, donde la sintaxis de arriba falla). Mantener ese bloque inicial.
- Herramientas BSD de macOS: `stat -f %z`, `sed -i ''`, `xargs` que no corre con entrada vacía.
- Carpetas protegidas por macOS (Pictures, Music, Documents, `Library/...`): la Terminal necesita "Acceso total al disco". El script detecta lectura denegada con `ls` y avisa en vez de dejar un respaldo vacío.

## Datos sensibles

Los archivos de las secciones `ssh`, `gpg`, `claude` (incluye `~/.claude.json`), `home` (`.config/gh`, `.zsh_history`) y `brave` contienen llaves, tokens o sesiones sin cifrar. Nunca imprimas su contenido al verificar un respaldo (cuenta filas con `sqlite3 ... 'select count(*)'`, no el contenido). Brave cifra contraseñas y cookies con una llave del Keychain de cada Mac, por eso al restaurar en otro Mac no se descifran; el script lo avisa al final.
