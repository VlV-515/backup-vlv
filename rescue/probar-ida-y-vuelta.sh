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

revisa() { if [ "$1" = si ]; then echo "  ✔ $2"; else echo "  ✖ $2"; FALLAS=1; fi; }
echo "== Un archivo sin permiso no deja fuera a los demás =="
rm -rf "$FH/Downloads"/*
for n in a b y z; do echo "$n" > "$FH/Sites/app/$n.txt"; done; mkdir -p "$FH/Sites/zz"; echo z > "$FH/Sites/zz/z"
chmod 000 "$FH/Sites/app/b.txt"
R respaldar --solo sites >/dev/null 2>&1 || true
chmod 644 "$FH/Sites/app/b.txt"
LISTA=$(tar -tzf "$FH/Downloads"/[0-9]*/Sites-*.tar.gz); r=si
for n in app/a.txt app/y.txt app/z.txt app/index.html zz/z; do grep -q "/Sites/$n$" <<< "$LISTA" || r=no; done
revisa "$r" "está todo lo que sí se podía leer"
grep -q "No se pudo leer: .*b.txt" "$FH/Downloads"/*errores.log 2>/dev/null && r=si || r=no
revisa "$r" "dice cuál faltó"
echo "== Un archivo dañado no toca nada =="
rm -rf "$FH/Downloads"/*
R respaldar --solo sites,home >/dev/null 2>&1
F=$(ls "$FH/Downloads"/[0-9]*/Sites-*.tar.gz); head -c $(($(stat -f %z "$F") / 2)) "$F" > "$T/corto"; cat "$T/corto" > "$F"
mkdir -p "$T/d5/Sites"; echo mio > "$T/d5/Sites/mio"
R restaurar "$FH/Downloads"/[0-9]* --destino "$T/d5" --si >/dev/null 2>&1 && r=no || r=si
revisa "$r" "termina con error"
[ "$(cat "$T/d5/Sites/mio" 2>/dev/null)" = mio ] && [ -f "$T/d5/.zshrc" ] && r=si || r=no
revisa "$r" "lo que había sigue igual y las demás secciones se restauran"
echo "== Carpetas que macOS no deja mover =="
rm -rf "$FH/Downloads"/*
mkdir -p "$FH/Documents"; echo nuevo > "$FH/Documents/doc"
R respaldar --solo documents,sites >/dev/null 2>&1
mkdir -p "$T/d6/Documents"; echo viejo > "$T/d6/Documents/doc"; chmod +a "everyone deny delete" "$T/d6/Documents"
R restaurar "$FH/Downloads"/[0-9]* --destino "$T/d6" --si >/dev/null 2>&1 && r=si || r=no
revisa "$r" "termina bien"
[ "$(cat "$T/d6/Documents/doc")" = nuevo ] && [ "$(cat "$T"/d6/Documents.antes-*/doc)" = viejo ] && [ -f "$T/d6/Sites/zz/z" ] && r=si || r=no
revisa "$r" "guarda lo anterior y sigue con lo demás"
chmod -N "$T/d6/Documents"
echo "== Carpetas propias de la app, desde el menú =="
D=$(ls -d "$FH/Downloads"/[0-9]*); FE=$(basename "$D"); N="Carpeta-Mi trabajo›Películas-$FE"
mkdir -p "$T/p/$N/Mi trabajo/Películas"; echo peli > "$T/p/$N/Mi trabajo/Películas/ñ.txt"
tar -czf "$D/$N.tar.gz" -C "$T/p" "$N"
# Restaurar · Descargas · el primero · lo marcado · reemplazar · carpeta de prueba · simular · de verdad
printf '%s\n' 2 1 1 "" 1 2 "$T/d7" s s | R menu > "$T/menu.txt" 2>&1 && r=si || r=no
revisa "$r" "el menú termina bien"
[ "$(cat "$T/d7/Mi trabajo/Películas/ñ.txt" 2>/dev/null)" = peli ] && [ -f "$T/d7/Documents/doc" ] && r=si || r=no
revisa "$r" "restaura la carpeta propia y las secciones"
grep -q "Películas.*se crearía" "$T/menu.txt" && r=si || r=no
revisa "$r" "la simulación la anuncia"
# Solo la carpeta propia: es la 12
printf '%s\n' 2 1 1 12 1 2 "$T/d8" n s | R menu >/dev/null 2>&1 || true
[ -f "$T/d8/Mi trabajo/Películas/ñ.txt" ] && [ ! -e "$T/d8/Documents" ] && r=si || r=no
revisa "$r" "se puede elegir sola"
exit "$FALLAS"
