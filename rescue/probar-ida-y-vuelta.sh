#!/bin/bash
# probar-ida-y-vuelta.sh — prueba de aceptación: respalda un HOME falso, restaura en otra carpeta y compara.
# No toca tu HOME real. Uso: ./probar-ida-y-vuelta.sh
set -euo pipefail
AQUI=$(cd "$(dirname "$0")" && pwd)
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
FH=$T/fh; BIN=$T/bin
mkdir -p "$BIN" "$FH/Downloads" "$FH/Sites/app/node_modules" "$FH/.ssh" "$FH/.claude" \
  "$FH/Library/Application Support/Claude" "$FH/Library/Application Support/BraveSoftware/Brave-Browser/Default" \
  "$FH/Library/Application Support/BraveSoftware/Brave-Browser/Default/Cache" "$FH/.config/x"
echo hola > "$FH/Sites/app/index.html"; echo m > "$FH/Sites/app/node_modules/m.js"
echo llave > "$FH/.ssh/id_ed25519"; echo pub > "$FH/.ssh/id_ed25519.pub"; chmod 644 "$FH/.ssh/id_ed25519"
echo z > "$FH/.zshrc"; echo g > "$FH/.gitconfig"; echo '{}' > "$FH/.claude.json"; echo c > "$FH/.claude/s.json"
echo a > "$FH/Library/Application Support/Claude/a"; echo h > "$FH/Library/Application Support/BraveSoftware/Brave-Browser/Default/History"
echo cache > "$FH/Library/Application Support/BraveSoftware/Brave-Browser/Default/Cache/c"; echo cf > "$FH/.config/x/y"
printf '#!/bin/sh\nexit 1\n' > "$BIN/pgrep"; chmod +x "$BIN/pgrep"
R() { env LC_ALL="${IDIOMA:-en_US.UTF-8}" HOME="$FH" PATH="$BIN:/usr/bin:/bin" "$AQUI/respaldo-mac.sh" "$@"; }

FALLAS=0
verifica() { # verifica <etiqueta> <carpeta_restaurada>
  local d=$2 r
  r=0
  for f in Sites .ssh .zshrc .gitconfig .claude .claude.json .config "Library/Application Support/Claude"; do
    diff -r "$FH/$f" "$d/$f" >/dev/null 2>&1 || { echo "  ✖ $1: difiere $f"; r=1; }
  done
  [ -f "$d/Library/Application Support/BraveSoftware/Brave-Browser/Default/History" ] || { echo "  ✖ $1: falta Brave/History"; r=1; }
  [ ! -e "$d/Library/Application Support/BraveSoftware/Brave-Browser/Default/Cache" ] || { echo "  ✖ $1: Brave trae caché"; r=1; }
  [ "$(stat -f %Lp "$d/.ssh/id_ed25519")" = 600 ] || { echo "  ✖ $1: permisos de la llave no son 600"; r=1; }
  if [ "$r" -eq 0 ]; then echo "  ✔ $1: todo coincide"; else FALLAS=1; fi
}

echo "== Seccionado =="
R respaldar >/dev/null 2>&1
R restaurar "$FH/Downloads"/* --destino "$T/d1" --si >/dev/null 2>&1
verifica seccionado "$T/d1"
echo "== --full (archivo) =="
rm -rf "$FH/Downloads"/*
R respaldar --full >/dev/null 2>&1
R restaurar "$FH/Downloads"/*.tar.gz --destino "$T/d2" --si >/dev/null 2>&1
verifica "full .tar.gz" "$T/d2"
echo "== --full (carpeta) =="
R restaurar "$(ls -d "$FH/Downloads"/*/ | head -1)" --destino "$T/d3" --si >/dev/null 2>&1
verifica "full carpeta" "$T/d3"
echo "== Destino externo (--guardar-en) =="
mkdir -p "$T/nas con espacio"
R respaldar --guardar-en "$T/nas con espacio" >/dev/null 2>&1
R restaurar "$T/nas con espacio"/[0-9]* --destino "$T/d4" --si >/dev/null 2>&1
verifica "guardar-en" "$T/d4"
echo "== Reemplazar guarda .antes =="
echo otro > "$T/d3/.zshrc"
R restaurar "$(ls -d "$FH/Downloads"/*/ | head -1)" --solo home --destino "$T/d3" --si >/dev/null 2>&1
[ "$(cat "$T"/d3/.zshrc.antes-* | head -1)" = otro ] && echo "  ✔ .zshrc anterior conservado" || { echo "  ✖ falta .antes"; FALLAS=1; }
exit "$FALLAS"
