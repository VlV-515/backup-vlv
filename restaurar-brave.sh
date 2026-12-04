#!/bin/bash
# restaurar-brave.sh — restaura un respaldo de Brave hecho con respaldo-mac.sh (--solo brave).
# Uso: ./restaurar-brave.sh <Brave-FECHA.tar.gz | carpeta> [--si] [--dry-run] [--help]

# Si lo lanzan con `sh restaurar-brave.sh` (modo POSIX), se relanza en bash.
case ":${SHELLOPTS:-}:" in
  *:posix:*) exec env -u POSIXLY_CORRECT -u SHELLOPTS /bin/bash "$0" "$@" ;;
esac
if [ -z "${BASH_VERSION:-}" ]; then exec /bin/bash "$0" "$@"; fi

set -euo pipefail

BRAVE_DIR="$HOME/Library/Application Support/BraveSoftware/Brave-Browser"

# --- Colores (solo si la salida es una terminal) ---
if [ -t 1 ]; then
  NC=$'\033[0m'; NEG=$'\033[1m'; CIAN=$'\033[36m'; VERDE=$'\033[32m'
  AMAR=$'\033[33m'; ROJO=$'\033[31m'; GRIS=$'\033[90m'; MAG=$'\033[35m'
else
  NC=''; NEG=''; CIAN=''; VERDE=''; AMAR=''; ROJO=''; GRIS=''; MAG=''
fi
aviso() { printf '%s⚠ %s%s\n' "$AMAR" "$1" "$NC"; }
error() { printf '%s✖ %s%s\n' "$ROJO" "$1" "$NC" >&2; }
fase()  { printf '%s%s%s%s\n' "$CIAN" "$NEG" "$1" "$NC"; }

mostrar_ayuda() {
  cat <<EOF
${NEG}restaurar-brave.sh${NC} — restaura un respaldo de Brave

${NEG}Uso:${NC}
  ./restaurar-brave.sh <respaldo> [opciones]

${NEG}<respaldo>${NC} puede ser:
  - el archivo Brave-DiaMesAño.tar.gz (modo seccionado de respaldo-mac.sh)
  - un DiaMesAño.tar.gz hecho con --full
  - una carpeta ya descomprimida que contenga BraveSoftware/Brave-Browser

${NEG}Opciones:${NC}
  --si           No pregunta confirmación
  --dry-run, -n  Solo muestra qué haría, sin tocar nada
  -h, --help     Muestra esta ayuda

${NEG}Qué hace:${NC}
  1. Verifica que Brave esté cerrado (Cmd+Q).
  2. Si ya existe un perfil de Brave, lo MUEVE a Brave-Browser.antes-FECHA-HORA (no borra nada).
  3. Copia el perfil del respaldo a ~/Library/Application Support/BraveSoftware/.

${NEG}Ejemplos:${NC}
  ./restaurar-brave.sh ~/Downloads/03DIC2026/Brave-03DIC2026.tar.gz
  ./restaurar-brave.sh ~/Desktop/Brave-03DIC2026 --dry-run

${NEG}Importante:${NC}
  En el mismo Mac se restaura todo, contraseñas incluidas. En otro Mac, las contraseñas guardadas
  y las sesiones (cookies) no se descifran porque su llave vive en el Keychain de cada Mac:
  importa tu CSV de contraseñas (brave://settings/passwords) y vuelve a iniciar sesión.
EOF
}

# --- Argumentos ---
ORIGEN=""
SI=0
DRY=0
while [ $# -gt 0 ]; do
  case "$1" in
    --si) SI=1 ;;
    --dry-run | -n) DRY=1 ;;
    -h | -help | --help | help) mostrar_ayuda; exit 0 ;;
    -*) error "Opción desconocida: $1"; echo "Usa --help para ver las opciones." >&2; exit 2 ;;
    *)
      if [ -n "$ORIGEN" ]; then error "Solo se acepta un respaldo a la vez."; exit 2; fi
      ORIGEN=$1 ;;
  esac
  shift
done
if [ -z "$ORIGEN" ]; then error "Falta el respaldo a restaurar."; echo "Usa --help para ver cómo." >&2; exit 2; fi
if [ ! -e "$ORIGEN" ]; then error "No existe: $ORIGEN"; exit 1; fi

TMPD=$(mktemp -d)
trap 'rm -rf "$TMPD"' EXIT
trap 'echo; error "Interrumpido."; kill $(jobs -p) 2>/dev/null || true; exit 130' INT TERM

# --- 1) Brave cerrado ---
fase "[1/4] 🔍 Verificando"
if pgrep -x "Brave Browser" >/dev/null 2>&1; then
  error "Brave está abierto. Ciérralo por completo (Cmd+Q) y vuelve a correr el script."
  exit 1
fi
printf '  %s✔%s Brave está cerrado\n' "$VERDE" "$NC"
if [ ! -d "/Applications/Brave Browser.app" ] && [ ! -d "$HOME/Applications/Brave Browser.app" ]; then
  aviso "No encontré Brave Browser.app. Instálalo primero (misma versión o más nueva)."
fi

# --- 2) Localizar el perfil dentro del respaldo ---
FUENTE=""
if [ -d "$ORIGEN" ]; then
  RAIZ_BUSQUEDA=$ORIGEN
else
  fase "[2/4] 📦 Descomprimiendo (temporal)"
  if ! tar -tzf "$ORIGEN" >/dev/null 2>&1; then error "No puedo leer $ORIGEN como .tar.gz."; exit 1; fi
  tar -xzf "$ORIGEN" -C "$TMPD"
  RAIZ_BUSQUEDA=$TMPD
fi
[ -d "$ORIGEN" ] && fase "[2/4] 📂 Buscando el perfil en la carpeta"
while IFS= read -r c; do
  if [ -d "$c/Default" ] || ls "$c"/Profile* >/dev/null 2>&1; then FUENTE=$c; break; fi
done < <(find "$RAIZ_BUSQUEDA" -type d -name "Brave-Browser" -path "*BraveSoftware/Brave-Browser" 2>/dev/null)
if [ -z "$FUENTE" ]; then
  error "No encontré BraveSoftware/Brave-Browser con perfiles dentro de ese respaldo."
  exit 1
fi

PERFILES=()
for d in "$FUENTE"/Default "$FUENTE"/Profile*; do
  [ -d "$d" ] && PERFILES+=("$(basename "$d")")
done
TAM=$(du -sh "$FUENTE" 2>/dev/null | awk '{print $1}')
printf '  %sPerfil encontrado:%s %s (%s)\n' "$GRIS" "$NC" "$TAM" "${PERFILES[*]}"
if [ ! -f "$FUENTE/Local State" ]; then
  aviso "El respaldo no trae 'Local State': Brave podría no mostrar todos los perfiles."
fi

# --- 3) Qué se va a hacer ---
fase "[3/4] 🗂  Plan"
DEST_PADRE=$(dirname "$BRAVE_DIR")
SELLO=$(date +%Y%m%d-%H%M%S)
ANTES="$BRAVE_DIR.antes-$SELLO"
n_extra=1
while [ -e "$ANTES" ]; do # nunca mover un perfil dentro de una copia "antes" ya existente
  ANTES="$BRAVE_DIR.antes-$SELLO-$n_extra"
  n_extra=$((n_extra + 1))
done
if [ -e "$BRAVE_DIR" ]; then
  printf '  %s•%s Se mueve tu perfil actual a: %s\n' "$MAG" "$NC" "${ANTES/#$HOME/~}"
fi
printf '  %s•%s Se copia el respaldo a: %s\n' "$MAG" "$NC" "${BRAVE_DIR/#$HOME/~}"
if [ "$DRY" -eq 1 ]; then
  aviso "Modo --dry-run: no se tocó nada."
  exit 0
fi
if [ "$SI" -eq 0 ]; then
  printf '%s¿Continuar? (s/N) %s' "$NEG" "$NC"
  read -r resp || resp=""
  case "$resp" in s | S | si | SI | sí | Sí) ;; *) echo "Cancelado, no se tocó nada."; exit 0 ;; esac
fi

# --- 4) Restaurar ---
fase "[4/4] ♻️  Restaurando"
mkdir -p "$DEST_PADRE"
if [ -e "$BRAVE_DIR" ]; then
  mv "$BRAVE_DIR" "$ANTES"
  printf '  %s✔%s Perfil anterior guardado en %s\n' "$VERDE" "$NC" "${ANTES/#$HOME/~}"
fi
INI=$(date +%s)
ditto "$FUENTE" "$BRAVE_DIR" &
pid=$!
GIRO='|/-\'
g=0
while kill -0 "$pid" 2>/dev/null; do
  g=$(((g + 1) % 4))
  printf '\r\033[K  %s%s%s copiando… %s%ds%s' "$CIAN" "${GIRO:$g:1}" "$NC" "$GRIS" $(($(date +%s) - INI)) "$NC"
  sleep 0.3
done
rc=0
wait "$pid" || rc=$?
printf '\r\033[K'
if [ "$rc" -ne 0 ]; then
  error "La copia falló (código $rc). Tu perfil anterior está en ${ANTES/#$HOME/~}."
  exit 1
fi
printf '  %s✔%s Copia lista\n' "$VERDE" "$NC"

# --- Verificación ---
FALTAN=0
for p in "${PERFILES[@]}"; do
  if [ -d "$BRAVE_DIR/$p" ]; then
    printf '  %s✔%s %s\n' "$VERDE" "$NC" "$p"
  else
    printf '  %s✖%s %s\n' "$ROJO" "$NC" "$p"
    FALTAN=1
  fi
done
if [ "$FALTAN" -eq 1 ]; then error "Faltan perfiles tras restaurar. Revisa $BRAVE_DIR."; exit 1; fi

echo
printf '%s%s✔ Listo.%s Abre Brave: deberías ver tus perfiles.\n' "$VERDE" "$NEG" "$NC"
aviso "Si restauraste en OTRO Mac: las contraseñas guardadas y las sesiones no se descifran."
printf '%s  Importa tu CSV en brave://settings/passwords y vuelve a iniciar sesión en los sitios.%s\n' "$GRIS" "$NC"
if [ -e "$ANTES" ]; then
  printf '%s  Cuando confirmes que todo está bien, puedes borrar:%s %s\n' "$GRIS" "$NC" "${ANTES/#$HOME/~}"
fi
