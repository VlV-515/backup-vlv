#!/bin/bash
# respaldo-mac.sh — respaldo (y restauración) con fecha en ~/Downloads, por secciones o en un solo archivo.
# Uso: ./respaldo-mac.sh <subcomando> [opciones]   (ver --help)

# Si lo lanzan con `sh respaldo-mac.sh` (modo POSIX, sin muchas funciones de bash), se relanza en bash.
case ":${SHELLOPTS:-}:" in
  *:posix:*) exec env -u POSIXLY_CORRECT -u SHELLOPTS /bin/bash "$0" "$@" ;;
esac
if [ -z "${BASH_VERSION:-}" ]; then exec /bin/bash "$0" "$@"; fi

set -euo pipefail

DESTINO="$HOME/Downloads"

# --- Fecha: DiaMesAño pegado (ej: 02DIC2026), mes fijo para no depender del locale ---
MESES=(ENE FEB MAR ABR MAY JUN JUL AGO SEP OCT NOV DIC)
DIA=$(date +%d)
ANIO=$(date +%Y)
MES=${MESES[$((10#$(date +%m) - 1))]}
FECHA="${DIA}${MES}${ANIO}"

RAIZ="$DESTINO/$FECHA"
ARCHIVO="$RAIZ.tar.gz"

# ============================================================================================
# Datos: secciones disponibles
# ============================================================================================
SEC_KEYS=(claude ssh gpg tauri desktop brave pictures documents music sites home)
SEC_NOMS=(Claudio SSH GPG Tauri Desktop Brave Pictures Documents Music Sites home)

# excl_sec <clave>: patrones (uno por línea) de lo que NO se respalda dentro de esa sección.
# Solo cachés regenerables de Brave; todo lo demás del perfil (extensiones, historial,
# contraseñas, cookies, pestañas, ajustes) sí se respalda.
excl_sec() {
  case "$1" in
    brave)
      printf '%s\n' "Cache" "Code Cache" "GPUCache" "DawnWebGPUCache" "DawnGraphiteCache" \
        "GrShaderCache" "GraphiteDawnCache" "ShaderCache" "Service Worker/CacheStorage" \
        "Service Worker/ScriptCache" "component_crx_cache" "extensions_crx_cache" \
        "Crashpad" "BrowserMetrics" "Safe Browsing" "optimization_guide_model_store" ;;
  esac
}

# items_de <clave>: líneas "ruta_relativa_a_HOME|destino_dentro_de_la_sección|nombre_para_mostrar|opcional"
#   opcional=1: si no existe se omite sin avisar. La ruta especial "@brewfile" se genera con brew bundle dump.
items_de() {
  case "$1" in
    claude)
      printf '%s\n' ".claude|.claude|.claude|0" \
        ".claude.json|.claude.json|.claude.json|0" \
        "Library/Application Support/Claude|ApplicationSupport/Claude|Application Support/Claude|0" ;;
    ssh)       printf '%s\n' ".ssh|.ssh|.ssh|0" ;;
    gpg)       printf '%s\n' ".gnupg|.gnupg|.gnupg|1" ;;
    tauri)     printf '%s\n' ".tauri|.tauri|.tauri|1" ;;
    desktop)   printf '%s\n' "Desktop|Desktop|Desktop|0" ;;
    brave)     printf '%s\n' "Library/Application Support/BraveSoftware/Brave-Browser|BraveSoftware/Brave-Browser|Brave (perfil)|1" ;;
    pictures)  printf '%s\n' "Pictures|Pictures|Pictures|0" ;;
    documents) printf '%s\n' "Documents|Documents|Documents|0" ;;
    music)     printf '%s\n' "Music|Music|Music|0" ;;
    sites)     printf '%s\n' "Sites|Sites|Sites|0" ;;
    home)
      printf '%s\n' ".zshrc|.zshrc|.zshrc|0" \
        ".gitconfig|.gitconfig|.gitconfig|0" \
        ".zprofile|.zprofile|.zprofile|1" \
        ".zshenv|.zshenv|.zshenv|1" \
        ".gitignore_global|.gitignore_global|.gitignore_global|1" \
        ".vimrc|.vimrc|.vimrc|1" \
        ".tmux.conf|.tmux.conf|.tmux.conf|1" \
        ".zsh_history|.zsh_history|.zsh_history|1" \
        ".oh-my-zsh/custom|.oh-my-zsh/custom|.oh-my-zsh/custom|1" \
        ".config|.config|.config|1" \
        "@brewfile|Brewfile|Brewfile|1" ;;
    carpeta:*) printf '%s\n' "${1#carpeta:}|${1#carpeta:}|${1#carpeta:}|0" ;; # carpetas propias de la app
  esac
}

normaliza() { # alias -> clave canónica (falla si no existe)
  case "$1" in
    claude | claudio) echo claude ;;
    ssh) echo ssh ;;
    gpg | gnupg) echo gpg ;;
    tauri) echo tauri ;;
    desktop | escritorio) echo desktop ;;
    brave) echo brave ;;
    pictures | imagenes) echo pictures ;;
    documents | documentos) echo documents ;;
    music | musica) echo music ;;
    sites) echo sites ;;
    home) echo home ;;
    *) return 1 ;;
  esac
}

# ============================================================================================
# Pantalla: colores, mensajes, barra de progreso
# ============================================================================================
if [ -t 1 ]; then
  NC=$'\033[0m'; NEG=$'\033[1m'
  CIAN=$'\033[36m'; VERDE=$'\033[32m'; AMAR=$'\033[33m'
  MAG=$'\033[35m'; AZUL=$'\033[34m'; ROJO=$'\033[31m'; GRIS=$'\033[90m'
else
  NC=''; NEG=''; CIAN=''; VERDE=''; AMAR=''; MAG=''; AZUL=''; ROJO=''; GRIS=''
fi

aviso() { printf '%s⚠ %s%s\n' "$AMAR" "$1" "$NC"; }
error() { printf '%s✖ %s%s\n' "$ROJO" "$1" "$NC" >&2; }
fase()  { printf '%s%s%s%s\n' "$CIAN" "$NEG" "$1" "$NC"; }

COLS=$(tput cols 2>/dev/null || echo 80)
ARCHIVO_PARCIAL=0
ARCHIVO_ACTUAL=""
BLOQUE_L=3 # líneas que ocupa el bloque que se está redibujando
GLOBAL_INI=$(date +%s)

fmt_tam() { # KB -> "12.3 GB"
  local kb=$1
  if [ "$kb" -ge 1048576 ]; then
    printf '%d.%d GB' $((kb / 1048576)) $(((kb % 1048576) * 10 / 1048576))
  elif [ "$kb" -ge 1024 ]; then
    printf '%d.%d MB' $((kb / 1024)) $(((kb % 1024) * 10 / 1024))
  else
    printf '%d KB' "$kb"
  fi
}

fmt_t() { # segundos -> HH:MM:SS
  local s=$1
  printf '%02d:%02d:%02d' $((s / 3600)) $(((s % 3600) / 60)) $((s % 60))
}

tam_sin_excl() { # tam_sin_excl <ruta> [patrones...]: KB de la ruta menos las carpetas excluidas
  local p=$1 total sub=0 x
  local args=()
  shift
  total=$(du -sAk "$p" 2>/dev/null | awk '{print $1}')
  if [ $# -gt 0 ]; then
    for x in "$@"; do
      if [ ${#args[@]} -gt 0 ]; then args+=(-o); fi
      args+=(-path "*/$x")
    done
    sub=$(find "$p" \( "${args[@]}" \) -prune -print0 2>/dev/null | xargs -0 du -sAk 2>/dev/null | awk '{s+=$1} END{print s+0}')
  fi
  echo $((${total:-0} - ${sub:-0}))
}

kb_de() { # tamaño en KB (redondeado hacia arriba) de un archivo; 0 si no existe
  echo $((($(stat -f %z "$1" 2>/dev/null || echo 0) + 1023) / 1024))
}

linea_barra() { # linea_barra <pct> <datos>
  local pct=$1 datos=$2 ancho=20 i bl="" bv=""
  local lleno=$((pct * ancho / 100))
  for ((i = 0; i < ancho; i++)); do
    if [ "$i" -lt "$lleno" ]; then bl+="█"; else bv+="░"; fi
  done
  printf '%s[%s%s%s%s]%s %s%s%3d%%%s %s%s%s' \
    "$VERDE" "$bl" "$GRIS" "$bv" "$VERDE" "$NC" \
    "$AMAR" "$NEG" "$pct" "$NC" \
    "$CIAN" "$datos" "$NC"
}

# dibuja <pct> <titulo> <datos> <tiempos>  — bloque de 3 líneas (fase de revisión)
dibuja() {
  local titulo=${2:0:$((COLS - 1))}
  BLOQUE_L=3
  printf '\r\033[K%s%s%s%s\n\033[K%s\n\033[K%s\033[2A\r' \
    "$MAG" "$NEG" "$titulo" "$NC" "$(linea_barra "$1" "$3")" "$4"
}

# bloque <pct> <datos> <tiempos> <filas...> — lista de filas, línea en blanco, barra y tiempos
bloque() {
  local pct=$1 datos=$2 tiempos=$3 f salida=""
  shift 3
  BLOQUE_L=$(($# + 3))
  for f in "$@"; do salida+=$'\033[K'"  ${f}"$'\n'; done
  salida+=$'\033[K\n'
  salida+=$'\033[K'"$(linea_barra "$pct" "$datos")"$'\n'
  salida+=$'\033[K'"$tiempos"
  printf '\r%s\033[%dA\r' "$salida" $((BLOQUE_L - 1))
}

fin() { local k; for ((k = 0; k < BLOQUE_L; k++)); do printf '\n'; done; } # baja el cursor debajo del bloque

# barra <hecho_kb> <total_kb> <t_inicio> <filas...>
barra() {
  local hecho=$1 total=$2 ini=$3
  shift 3
  if [ "$total" -le 0 ]; then total=1; fi
  if [ "$hecho" -gt "$total" ]; then hecho=$total; fi
  local pct=$((hecho * 100 / total))
  local el=$(($(date +%s) - ini))
  local eta="calculando" vel="-- /s"
  if [ "$el" -ge 5 ] && [ "$pct" -ge 1 ]; then
    eta=$(fmt_t $(((total - hecho) * el / hecho)))
    vel="$(fmt_tam $((hecho / el)))/s"
  fi
  bloque "$pct" "$(fmt_tam "$hecho") / $(fmt_tam "$total")" \
    "${AZUL}⏱ transcurrido $(fmt_t "$el")${NC} ${GRIS}|${NC} ${MAG}⏳ faltan $eta${NC} ${GRIS}|${NC} ${VERDE}⚡ $vel${NC}" \
    "$@"
}

# --- Filas de la lista ---
# Estados: 0 pendiente, 1 en curso, 2 listo, 3 omitido (no existe), 4 listo con avisos
IT_ESTADO=()
SEC_ESTADO=()
SEC_OCULTA=() # 1 = sección opcional que no existe: no se muestra ni avisa
FILAS=()
ARCH_KB=()

construir_filas_items() { # <indice_en_curso> <kb_del_en_curso>  (fase de copia en --full)
  local j nom sz pc
  FILAS=()
  for ((j = 0; j < NI; j++)); do
    # los opcionales que no existen no se muestran
    if [ "${IT_ESTADO[$j]}" -eq 3 ] && [ "${IT_OPT[$j]}" -eq 1 ]; then continue; fi
    nom=$(printf '%-27s' "${IT_NOM[$j]}")
    sz=$(fmt_tam "${TAM[$j]}")
    case "${IT_ESTADO[$j]}" in
      2) FILAS+=("${VERDE}✔${NC} ${GRIS}${nom}${NC} $(printf '%9s' "$sz")  ${VERDE}listo${NC}") ;;
      4) FILAS+=("${AMAR}⚠ ${nom}${NC} $(printf '%9s' "$sz")  ${AMAR}listo con avisos${NC}") ;;
      1)
        pc=0
        if [ "${TAM[$j]}" -gt 0 ]; then pc=$(($2 * 100 / TAM[$j])); fi
        if [ "$pc" -gt 100 ]; then pc=100; fi
        FILAS+=("${MAG}${NEG}▶ ${nom}${NC} ${MAG}$(fmt_tam "$2") / ${sz}${NC}  ${AMAR}${NEG}${pc}%${NC}  ${MAG}copiando…${NC}") ;;
      3) FILAS+=("${AMAR}⚠ ${nom} no existe, se omitió${NC}") ;;
      *) FILAS+=("${GRIS}○ ${nom} $(printf '%9s' "$sz")  pendiente${NC}") ;;
    esac
  done
}

construir_filas_sec() { # <indice_en_curso> <kb_del_en_curso>  (modo seccionado)
  local j nom sz pc
  FILAS=()
  for ((j = 0; j < NS; j++)); do
    if [ "${SEC_OCULTA[$j]:-0}" -eq 1 ]; then continue; fi
    nom=$(printf '%-12s' "${SEL_NOM[$j]}")
    sz=$(fmt_tam "${SEC_TAM[$j]}")
    case "${SEC_ESTADO[$j]}" in
      2) FILAS+=("${VERDE}✔${NC} ${GRIS}${nom}${NC} $(printf '%9s → %9s' "$sz" "$(fmt_tam "${ARCH_KB[$j]}")")  ${VERDE}listo${NC}") ;;
      4) FILAS+=("${AMAR}⚠ ${nom}${NC} $(printf '%9s → %9s' "$sz" "$(fmt_tam "${ARCH_KB[$j]}")")  ${AMAR}listo con avisos${NC}") ;;
      1)
        pc=0
        if [ "${SEC_TAM[$j]}" -gt 0 ]; then pc=$(($2 * 100 / SEC_TAM[$j])); fi
        if [ "$pc" -gt 99 ]; then pc=99; fi
        FILAS+=("${MAG}${NEG}▶ ${nom}${NC} ${MAG}$(fmt_tam "$2") / ${sz}${NC}  ${AMAR}${NEG}${pc}%${NC}  ${MAG}comprimiendo…${NC}") ;;
      3) FILAS+=("${AMAR}⚠ ${nom} no existe, se omitió${NC}") ;;
      *) FILAS+=("${GRIS}○ ${nom} $(printf '%9s' "$sz")  pendiente${NC}") ;;
    esac
  done
}

# ============================================================================================
# Motor: tar con progreso, sesión (temporales, Ctrl+C)
# ============================================================================================
TAR_AVISOS=0
TAR_EXTRA=() # opciones extra para tar (exclusiones de la sección en curso)

# lanzar_tar arranca tar en segundo plano; terminar_tar recoge el resultado
lanzar_tar() { # lanzar_tar <archivo> <dir_base> <args...>
  local arch=$1 base=$2
  shift 2
  PROG="$TMPD/prog"
  TAR_ERR="$TMPD/tar_err.log"
  FIFO="$TMPD/fifo.$RANDOM"
  echo 0 > "$PROG"
  : > "$TAR_ERR"
  mkfifo "$FIFO"
  # awk suma los bytes que tar va listando (verbose) y deja el avance en $PROG
  awk -v f="$PROG" -v ef="$TAR_ERR" '
    /^a [-dlcbps][-rwxsStT]+ / {
      # tar lista el archivo al empezarlo: se reporta lo ya terminado (antes de sumar el actual)
      if (++n % 200 == 0 || $6 > 1048576) { printf "%d\n", s / 1024 > f; close(f) }
      s += $6; next
    }
    { print >> ef; fflush(ef) }
    END { printf "%d\n", s / 1024 > f; close(f) }
  ' < "$FIFO" &
  AWK_PID=$!
  ARCHIVO_ACTUAL=$arch
  ARCHIVO_PARCIAL=1
  # -H: sigue los symlinks puestos en la línea de comandos (staging), no los de adentro
  tar -cHvvzf "$arch" ${TAR_EXTRA[@]+"${TAR_EXTRA[@]}"} -C "$base" "$@" 2> "$FIFO" &
  TAR_PID=$!
}

apartar_ilegibles() { # apartar_ilegibles <carpeta base> <rutas...>: lo que no se puede leer queda fuera y se anota
  # Si tar no puede abrir un archivo, abandona el resto de esa carpeta sin decirlo
  local base=$1
  shift
  (cd "$base" && find -H "$@" \( -type f -o -type d \) -print0 2>/dev/null) | (cd "$base" && perl -0ne '
    chomp; next if -r $_ && (!-d _ || -x _);
    s/([*?\[\]\\])/\\$1/g; s/\n/?/g; print "^$_\n"') > "$TMPD/ilegibles" || true
  ILEGIBLES=0
  if [ -s "$TMPD/ilegibles" ]; then
    ILEGIBLES=1
    TAR_EXTRA+=(-X "$TMPD/ilegibles")
    sed 's|^^|No se pudo leer: |' "$TMPD/ilegibles" >> "$ERR_LOG"
  fi
}

terminar_tar() { # terminar_tar <etiqueta>
  local et=$1 rc=0
  wait "$TAR_PID" || rc=$?
  wait "$AWK_PID" || true
  rm -f "$FIFO"
  ARCHIVO_PARCIAL=0
  TAR_AVISOS=0
  if [ "$rc" -ne 0 ]; then
    if [ ! -s "$ARCHIVO_ACTUAL" ] || grep -qiE "write failed|no space|damaged|truncated|cannot write|can't open|couldn't open" "$TAR_ERR" 2>/dev/null; then
      fin
      error "tar falló en $et (código $rc):"
      head -5 "$TAR_ERR" >&2
      rm -f "$ARCHIVO_ACTUAL"
      if [ -n "${GUARDAR:-}" ]; then pista_faltan; fi
      exit 1
    fi
    TAR_AVISOS=1
    sed "s|^|[$et] |" "$TAR_ERR" >> "$ERR_LOG"
    echo "[$et] tar terminó con código $rc (archivo creado, con avisos)" >> "$ERR_LOG"
  fi
}

# iniciar_sesion: temporales, log de errores y manejo de Ctrl+C. Se llama al empezar cada subcomando.
iniciar_sesion() {
  GLOBAL_INI=$(date +%s)
  HORA_INI=$(date +%H:%M:%S)
  TMPD=$(mktemp -d)
  ERR_LOG="$TMPD/errores.log"
  : > "$ERR_LOG"
  trap interrumpir INT TERM
  trap 'rm -rf "$TMPD"' EXIT
}

interrumpir() {
  fin
  error "Interrumpido por el usuario."
  kill $(jobs -p) 2>/dev/null || true
  if [ "$ARCHIVO_PARCIAL" -eq 1 ] && [ -n "$ARCHIVO_ACTUAL" ]; then rm -f "$ARCHIVO_ACTUAL"; fi
  error "Lo que ya estaba terminado en $RAIZ se conserva; el archivo en curso se borró."
  exit 130
}

# ============================================================================================
# Ayuda y lista
# ============================================================================================
mostrar_ayuda() {
  cat <<EOF
${NEG}respaldo-mac.sh${NC} — respaldo con fecha en ~/Downloads

${NEG}Uso:${NC}
  ./respaldo-mac.sh respaldar [opciones]
  ./respaldo-mac.sh restaurar <respaldo> [opciones]
  ./respaldo-mac.sh lista
  ./respaldo-mac.sh ayuda

${NEG}Subcomandos:${NC}
  respaldar         Crea el respaldo (opciones abajo). Las banderas sueltas (--full, --solo)
                    sin subcomando también funcionan, como antes.
  restaurar         Restaura un respaldo (carpeta DiaMesAño o .tar.gz). Opciones abajo.
                    Si la app lo cifró (.tar.gz.age), pide la contraseña.
  lista, --lista    Muestra las secciones disponibles y qué incluye cada una
  ayuda, -h, --help Muestra esta ayuda

${NEG}Opciones de respaldar:${NC}
  (sin opciones)    Seccionado: un .tar.gz por sección dentro de ~/Downloads/${FECHA}/
                    Ej: Sites-${FECHA}.tar.gz, Claudio-${FECHA}.tar.gz, home-${FECHA}.tar.gz
  --full            Un solo ~/Downloads/${FECHA}.tar.gz: copia todo a una carpeta y la comprime
                    (la carpeta sin comprimir se conserva)
  --solo a,b        Respalda solo esas secciones (separadas por coma, sin espacios)
  --guardar-en /ruta  Guarda en un NAS o disco externo (la carpeta debe existir). Cada sección
                    se comprime directo en el destino y se verifica: casi no ocupa espacio en
                    este Mac. No se combina con --full.

${NEG}Opciones de restaurar:${NC}
  --solo a,b        Restaura solo esas secciones
  --reemplazar      (por defecto) lo existente se MUEVE a <ruta>.antes-FECHA-HORA, nunca se borra
  --mezclar         Solo agrega lo que falta o es más viejo; no pisa lo más nuevo
  --destino /ruta   Restaura en esa carpeta en vez de tu HOME (para probar)
  --dry-run, -n     Muestra qué haría sin tocar nada
  --si              No pide confirmación
  --con-brew        Tras restaurar el Brewfile, corre brew bundle install
  Orden: home, ssh, gpg, tauri, desktop, pictures, documents, music, sites, brave, claude (siempre al final).
  Brave y Claude deben estar cerrados; restaura claude desde una Terminal normal.
  Tras ssh/gpg/tauri se ajustan permisos (carpetas 700, llaves 600).

${NEG}Secciones:${NC}
  claude, ssh, gpg, tauri, desktop, brave, pictures, documents, music, sites, home
  (alias: claudio, gnupg, escritorio, imagenes, documentos, musica)
  brave respalda todo el perfil (extensiones, historial, contraseñas, cookies, pestañas,
  ajustes) sin las cachés regenerables. Brave debe estar cerrado (Cmd+Q): si está abierto, en
  el respaldo completo se omite con un aviso, y con --solo brave el script se detiene.
  home incluye .zshrc, .gitconfig, .zprofile, .zsh_history (historial de la consola),
  .oh-my-zsh/custom, .config y un Brewfile generado con Homebrew.
  Lo opcional que no exista (.gnupg, .tauri, .vimrc, etc.) se omite sin avisar.

${NEG}Ejemplos:${NC}
  ./respaldo-mac.sh respaldar                       Todo, un archivo por sección
  ./respaldo-mac.sh respaldar --solo sites          Solo Sites
  ./respaldo-mac.sh respaldar --solo sites,ssh      Sites y llaves SSH
  ./respaldo-mac.sh respaldar --guardar-en /Volumes/MiNAS/respaldos   Todo, al NAS
  ./respaldo-mac.sh respaldar --full                Todo en un solo archivo
  ./respaldo-mac.sh respaldar --full --solo sites   Un solo archivo, solo con Sites

${NEG}Notas:${NC}
  - Si corres el modo seccionado varias veces el mismo día, las secciones nuevas se suman
    a la misma carpeta. Si una sección ya existe ese día, el script se detiene sin tocar nada.
  - Los archivos de ssh, gpg, tauri, claude y home (.config guarda tokens como el de gh y
    .zsh_history puede traer contraseñas o tokens escritos en comandos) contienen datos
    sensibles sin cifrar: no los subas a ninguna nube pública.
  - Archivos sin permiso de lectura se omiten y quedan en ~/Downloads/${FECHA}-errores.log.
  - Ctrl+C cancela y borra el archivo que se estaba escribiendo.
EOF
}

mostrar_lista() {
  local k i nom rel dest disp opt marca
  printf '%sSecciones disponibles:%s\n' "$NEG" "$NC"
  for ((i = 0; i < ${#SEC_KEYS[@]}; i++)); do
    k=${SEC_KEYS[$i]}
    nom=${SEC_NOMS[$i]}
    printf '\n  %s%s%s  %s→ %s-%s.tar.gz%s\n' "$CIAN" "$k" "$NC" "$GRIS" "$nom" "$FECHA" "$NC"
    while IFS='|' read -r rel dest disp opt; do
      if [ "$rel" = "@brewfile" ]; then
        if command -v brew >/dev/null 2>&1; then marca="${VERDE}✔${NC}"; else marca="${GRIS}· sin Homebrew (opcional)${NC}"; fi
        printf '      %s Brewfile %s(se genera con brew bundle dump)%s\n' "$marca" "$GRIS" "$NC"
        continue
      fi
      if [ -e "$HOME/$rel" ]; then
        marca="${VERDE}✔${NC}"
      elif [ "$opt" = 1 ]; then
        marca="${GRIS}· no existe (opcional)${NC}"
      else
        marca="${AMAR}⚠ no existe${NC}"
      fi
      printf '      %s ~/%s\n' "$marca" "$rel"
    done <<< "$(items_de "$k")"
  done
}

# ============================================================================================
# Subcomando: respaldar
# ============================================================================================
kb_libres() { # KB libres donde vive <ruta>; aguanta nombres de volumen con espacios
  df -Pk "$1" | awk 'NR==2 { for (i = 2; i <= NF; i++) if ($i ~ /%$/) { print $(i - 1); exit } }'
}

# pista_faltan: si falla el destino externo, dice cómo terminar las secciones que faltan.
# Usa las variables de cmd_respaldar (s, NS, SEC_ESTADO, SEL_KEYS, GUARDAR).
pista_faltan() {
  local faltan="" r
  for ((r = s; r < NS; r++)); do
    if [ "${SEC_ESTADO[$r]}" -ne 3 ]; then faltan="$faltan${faltan:+,}${SEL_KEYS[$r]}"; fi
  done
  error "No se pudo guardar en el destino (¿se desconectó o se llenó?)."
  error "Tus archivos originales están intactos. Para terminar lo que falta:"
  printf '  ./respaldo-mac.sh respaldar --solo %s --guardar-en "%s"\n' "$faltan" "$GUARDAR" >&2
}

# Deja una copia de esta herramienta dentro de la carpeta del respaldo, para poder restaurar en otro Mac.
copiar_herramienta() {
  if [ -f "$SCRIPT_PATH" ] && [ -d "$RAIZ" ]; then
    cp "$SCRIPT_PATH" "$RAIZ/respaldo-mac.sh" 2>/dev/null && chmod +x "$RAIZ/respaldo-mac.sh" || true
  fi
}

cmd_respaldar() {
  local MODO=seccionado SOLO_DADO=0 SOLO="" TOTF GUARDAR="" GUARDAR_DADO=0
  while [ $# -gt 0 ]; do
    case "$1" in
      --full) MODO=full ;;
      --solo)
        shift
        if [ $# -eq 0 ]; then error "--solo necesita una lista, ej: --solo sites,ssh"; exit 2; fi
        SOLO_DADO=1; SOLO=$1 ;;
      --solo=*) SOLO_DADO=1; SOLO=${1#--solo=} ;;
      --guardar-en)
        shift
        if [ $# -eq 0 ]; then error "--guardar-en necesita una carpeta, ej: --guardar-en /Volumes/MiNAS/respaldos"; exit 2; fi
        GUARDAR_DADO=1; GUARDAR=$1 ;;
      --guardar-en=*) GUARDAR_DADO=1; GUARDAR=${1#--guardar-en=} ;;
      --lista) mostrar_lista; exit 0 ;;
      -h | -help | --help | help) mostrar_ayuda; exit 0 ;;
      *) error "Opción desconocida: $1"; echo "Usa --help para ver las opciones." >&2; exit 2 ;;
    esac
    shift
  done

  # --- Destino externo (NAS, disco): la carpeta debe existir; así un NAS desconectado no llena este Mac ---
  if [ "$GUARDAR_DADO" -eq 1 ]; then
    if [ "$MODO" = full ]; then
      error "--full no se puede combinar con --guardar-en: necesita copiar todo en este Mac antes de comprimir."
      exit 2
    fi
    if [ -z "$GUARDAR" ] || [ ! -d "$GUARDAR" ]; then
      error "No encuentro la carpeta de destino: '$GUARDAR'. ¿Está conectado el NAS o disco?"
      exit 1
    fi
    GUARDAR=$(cd "$GUARDAR" && pwd)
    local prueba="$GUARDAR/.prueba-escritura.$$"
    if ! { : > "$prueba"; } 2>/dev/null; then error "No puedo escribir en $GUARDAR."; exit 1; fi
    rm -f "$prueba"
    RAIZ="$GUARDAR/$FECHA"
    ARCHIVO="$RAIZ.tar.gz"
  fi

  # --- Secciones elegidas (en orden canónico) ---
  local PEDIDAS=" " p k i s
  if [ "$SOLO_DADO" -eq 1 ]; then
    if [ -z "$SOLO" ]; then error "--solo recibió una lista vacía. Usa --lista para ver las secciones."; exit 2; fi
    IFS=',' read -ra LISTA_P <<< "$(printf '%s' "$SOLO" | tr 'A-Z' 'a-z')"
    for p in "${LISTA_P[@]}"; do
      p=${p// /}
      [ -n "$p" ] || continue
      if ! k=$(normaliza "$p"); then
        error "Sección desconocida: '$p'. Usa --lista para ver las disponibles."
        exit 2
      fi
      PEDIDAS="$PEDIDAS$k "
    done
  else
    for k in "${SEC_KEYS[@]}"; do PEDIDAS="$PEDIDAS$k "; done
  fi

  SEL_KEYS=()
  SEL_NOM=()
  for ((i = 0; i < ${#SEC_KEYS[@]}; i++)); do
    case "$PEDIDAS" in
      *" ${SEC_KEYS[$i]} "*)
        # Brave abierto = bases de datos en uso (History, Login Data...): la copia podría salir dañada
        if [ "${SEC_KEYS[$i]}" = brave ] && pgrep -x "Brave Browser" >/dev/null 2>&1; then
          if [ "$SOLO_DADO" -eq 1 ]; then
            error "Brave está abierto. Ciérralo por completo (Cmd+Q) y vuelve a correr el script."
            exit 1
          fi
          aviso "Brave está abierto: se omitió. Ciérralo (Cmd+Q) y corre ./respaldo-mac.sh respaldar --solo brave"
          continue
        fi
        SEL_KEYS+=("${SEC_KEYS[$i]}"); SEL_NOM+=("${SEC_NOMS[$i]}") ;;
    esac
  done
  NS=${#SEL_KEYS[@]}
  if [ "$NS" -eq 0 ]; then error "No hay secciones que respaldar. Usa --lista."; exit 2; fi

  iniciar_sesion

  # Items (rutas) de las secciones elegidas
  local rel dest disp opt orig
  IT_SEC=(); IT_ORIG=(); IT_DEST=(); IT_NOM=(); IT_OPT=()
  for ((s = 0; s < NS; s++)); do
    while IFS='|' read -r rel dest disp opt; do
      if [ "$rel" = "@brewfile" ]; then orig="$TMPD/gen/Brewfile"; else orig="$HOME/$rel"; fi
      IT_SEC+=("$s"); IT_ORIG+=("$orig"); IT_DEST+=("$dest"); IT_NOM+=("$disp"); IT_OPT+=("$opt")
    done <<< "$(items_de "${SEL_KEYS[$s]}")"
  done
  NI=${#IT_ORIG[@]}

  if [ "$MODO" = full ]; then TOTF=4; else TOTF=2; fi

  # --- Validaciones: nada se toca si ya existe lo mismo de hoy ---
  local choque
  mkdir -p "$DESTINO"
  if [ "$MODO" = full ]; then
    if [ -e "$RAIZ" ] || [ -e "$ARCHIVO" ]; then
      error "Ya existe un respaldo de hoy ($FECHA) en $DESTINO. Muévelo o bórralo y reintenta."
      exit 1
    fi
  else
    if [ -e "$RAIZ" ] && [ ! -d "$RAIZ" ]; then
      error "$RAIZ existe y no es una carpeta."
      exit 1
    fi
    choque=0
    for ((s = 0; s < NS; s++)); do
      if [ -e "$RAIZ/${SEL_NOM[$s]}-$FECHA.tar.gz" ]; then
        error "Ya existe ${SEL_NOM[$s]}-$FECHA.tar.gz en $RAIZ."
        choque=1
      fi
    done
    if [ "$choque" -eq 1 ]; then
      error "No se hizo nada. Muévelo o bórralo, o elige otras secciones con --solo."
      exit 1
    fi
  fi

  # --- 1) Revisar: tamaño de cada origen ---
  fase "[1/$TOTF] 🔍 Revisando qué hay que respaldar"

  # Brewfile: se genera al vuelo si la sección home está elegida y hay Homebrew
  for ((i = 0; i < NI; i++)); do
    if [ "${IT_ORIG[$i]}" = "$TMPD/gen/Brewfile" ] && command -v brew >/dev/null 2>&1; then
      printf '%s🍺 Generando Brewfile (brew bundle dump)…%s\n' "$GRIS" "$NC"
      mkdir -p "$TMPD/gen"
      if ! HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_ANALYTICS=1 \
        brew bundle dump --file="$TMPD/gen/Brewfile" --force >/dev/null 2>>"$ERR_LOG"; then
        echo "No se pudo generar el Brewfile (brew bundle dump falló)" >> "$ERR_LOG"
      fi
      break
    fi
  done

  local x o pid g kb INI GIRO='|/-\' PATRONES
  TAM=()
  TOTAL_KB=0
  INI=$(date +%s)
  for ((i = 0; i < NI; i++)); do
    o=${IT_ORIG[$i]}
    if [ ! -e "$o" ]; then
      TAM[$i]=0
      IT_ESTADO[$i]=3
      if [ "${IT_OPT[$i]}" -eq 0 ]; then
        printf '\r\033[K'
        aviso "No existe, se omitirá: $o"
      fi
      continue
    fi
    if [ -d "$o" ] && ! ls "$o" >/dev/null 2>&1; then
      TAM[$i]=0
      IT_ESTADO[$i]=3
      printf '\r\033[K'
      aviso "Sin permiso para leer: $o (dale Acceso total al disco a tu Terminal)"
      continue
    fi
    IT_ESTADO[$i]=0
    PATRONES=()
    while IFS= read -r x; do
      if [ -n "$x" ]; then PATRONES+=("$x"); fi
    done <<< "$(excl_sec "${SEL_KEYS[${IT_SEC[$i]}]}")"
    ( tam_sin_excl "$o" ${PATRONES[@]+"${PATRONES[@]}"} > "$TMPD/tam.$i" ) &
    pid=$!
    g=0
    while kill -0 "$pid" 2>/dev/null; do
      g=$(((g + 1) % 4))
      dibuja $((i * 100 / NI)) "📁 Revisando $((i + 1))/$NI: ${IT_NOM[$i]}" "${GIRO:$g:1} midiendo tamaño..." \
        "${AZUL}⏱ transcurrido $(fmt_t $(($(date +%s) - INI)))${NC}"
      sleep 0.3
    done
    wait "$pid" || true
    kb=$(cat "$TMPD/tam.$i" 2>/dev/null || echo 0)
    TAM[$i]=${kb:-0}
    TOTAL_KB=$((TOTAL_KB + TAM[$i]))
  done
  dibuja 100 "✔ Revisión lista" "$(fmt_tam "$TOTAL_KB") en total" \
    "${AZUL}⏱ transcurrido $(fmt_t $(($(date +%s) - INI)))${NC}"
  fin

  # Tamaño y existencia por sección
  SEC_TAM=(); SEC_HAY=()
  for ((s = 0; s < NS; s++)); do SEC_TAM[$s]=0; SEC_HAY[$s]=0; done
  for ((i = 0; i < NI; i++)); do
    s=${IT_SEC[$i]}
    SEC_TAM[$s]=$((SEC_TAM[$s] + TAM[$i]))
    if [ "${IT_ESTADO[$i]}" -ne 3 ]; then SEC_HAY[$s]=$((SEC_HAY[$s] + 1)); fi
  done
  local HAY_ALGO=0 SEC_NOOPT=()
  for ((s = 0; s < NS; s++)); do SEC_NOOPT[$s]=0; SEC_OCULTA[$s]=0; done
  for ((i = 0; i < NI; i++)); do
    if [ "${IT_OPT[$i]}" -eq 0 ]; then SEC_NOOPT[${IT_SEC[$i]}]=$((SEC_NOOPT[${IT_SEC[$i]}] + 1)); fi
  done
  for ((s = 0; s < NS; s++)); do
    if [ "${SEC_HAY[$s]}" -gt 0 ]; then
      HAY_ALGO=1; SEC_ESTADO[$s]=0
    else
      SEC_ESTADO[$s]=3
      # sección totalmente opcional que no existe: en el respaldo completo se omite sin ruido
      if [ "$SOLO_DADO" -eq 0 ] && [ "${SEC_NOOPT[$s]}" -eq 0 ]; then SEC_OCULTA[$s]=1; fi
    fi
  done
  if [ "$HAY_ALGO" -eq 0 ]; then
    error "Ninguno de los orígenes elegidos existe. No hay nada que respaldar."
    exit 1
  fi

  # --- Espacio libre ---
  local LIBRE_KB
  LIBRE_KB=$(kb_libres "$DESTINO")
  printf '%sPor respaldar:%s %s%s%s · %sLibre en este Mac:%s %s%s%s\n' \
    "$GRIS" "$NC" "$CIAN" "$(fmt_tam "$TOTAL_KB")" "$NC" "$GRIS" "$NC" "$CIAN" "$(fmt_tam "$LIBRE_KB")" "$NC"
  if [ -n "$GUARDAR" ]; then
    local LIBRE_EXT
    LIBRE_EXT=$(kb_libres "$GUARDAR")
    printf '%sLibre en el destino:%s %s%s%s\n' "$GRIS" "$NC" "$CIAN" "$(fmt_tam "${LIBRE_EXT:-0}")" "$NC"
    if [ "${LIBRE_EXT:-0}" -lt "$TOTAL_KB" ]; then
      aviso "El destino puede quedarse sin espacio (depende de cuánto se comprima)."
    fi
  else
    if [ "$LIBRE_KB" -lt "$TOTAL_KB" ]; then
      error "Espacio insuficiente (peor caso: archivos incompresibles). Libera disco o usa --guardar-en."
      exit 1
    fi
    if [ "$MODO" = full ] && [ "$LIBRE_KB" -lt $((TOTAL_KB * 2)) ]; then
      aviso "Puede no alcanzar para copia + archivo comprimido a la vez."
    fi
  fi

  local ARCHIVOS_HECHOS=() HECHO_KB destino_item d act rc EXC nom STAGE_ARGS h pc tam_arch NOM_COPIA NOM_ARCH

  if [ "$MODO" = full ]; then
    # ============ MODO --full: copiar a carpeta y comprimir en un solo archivo ============
    fase "[2/4] 🗂  Creando $RAIZ"
    mkdir -p "$RAIZ"

    fase "[3/4] 📦 Copiando"
    HECHO_KB=0
    INI=$(date +%s)
    for ((i = 0; i < NI; i++)); do
      if [ "${IT_ESTADO[$i]}" -eq 3 ]; then continue; fi
      o=${IT_ORIG[$i]}
      if [ "${SEL_KEYS[${IT_SEC[$i]}]}" = claude ]; then
        destino_item="$RAIZ/Claudio/${IT_DEST[$i]}"
      else
        destino_item="$RAIZ/${IT_DEST[$i]}"
      fi
      d=$(dirname "$destino_item")
      mkdir -p "$d"
      IT_ESTADO[$i]=1
      EXC=()
      while IFS= read -r x; do
        if [ -n "$x" ]; then EXC+=(--exclude "$x"); fi
      done <<< "$(excl_sec "${SEL_KEYS[${IT_SEC[$i]}]}")"
      if [ ${#EXC[@]} -gt 0 ]; then
        mkdir -p "$destino_item"
        rsync -a "${EXC[@]}" "$o/" "$destino_item/" 2>>"$ERR_LOG" &
      else
        cp -R "$o" "$d/" 2>>"$ERR_LOG" &
      fi
      pid=$!
      act=0
      while kill -0 "$pid" 2>/dev/null; do
        construir_filas_items "$i" "$act"
        barra $((HECHO_KB + act)) "$TOTAL_KB" "$INI" "${FILAS[@]}"
        sleep 2
        act=$(du -sAk "$destino_item" 2>/dev/null | awk '{print $1}') || act=0
        act=${act:-0}
      done
      rc=0
      wait "$pid" || rc=$?
      if [ "$rc" -ne 0 ]; then
        echo "cp terminó con error ($rc) en: $o" >> "$ERR_LOG"
      fi
      IT_ESTADO[$i]=2
      HECHO_KB=$((HECHO_KB + TAM[$i]))
      construir_filas_items "$i" 0
      barra "$HECHO_KB" "$TOTAL_KB" "$INI" "${FILAS[@]}"
    done
    fin

    copiar_herramienta
    fase "[4/4] 🗜  Comprimiendo -> $ARCHIVO"
    INI=$(date +%s)
    lanzar_tar "$ARCHIVO" "$DESTINO" "$FECHA"
    NOM_COPIA=$(printf '%-27s' "Copia completa")
    NOM_ARCH=$(printf '%-27s' "$FECHA.tar.gz")
    while kill -0 "$TAR_PID" 2>/dev/null; do
      h=$(cat "$PROG" 2>/dev/null || echo 0)
      h=${h:-0}
      pc=$((h * 100 / (TOTAL_KB > 0 ? TOTAL_KB : 1)))
      if [ "$pc" -gt 99 ]; then pc=99; fi
      tam_arch=$(kb_de "$ARCHIVO")
      barra "$h" "$TOTAL_KB" "$INI" \
        "${VERDE}✔${NC} ${GRIS}${NOM_COPIA}${NC} $(printf '%9s' "$(fmt_tam "$TOTAL_KB")")  ${VERDE}listo${NC}" \
        "${MAG}${NEG}▶ ${NOM_ARCH}${NC} ${MAG}lleva $(fmt_tam "$tam_arch")${NC}  ${AMAR}${NEG}${pc}%${NC}  ${MAG}comprimiendo…${NC}"
      sleep 1
    done
    terminar_tar "full"
    tam_arch=$(kb_de "$ARCHIVO")
    barra "$TOTAL_KB" "$TOTAL_KB" "$INI" \
      "${VERDE}✔${NC} ${GRIS}${NOM_COPIA}${NC} $(printf '%9s' "$(fmt_tam "$TOTAL_KB")")  ${VERDE}listo${NC}" \
      "${VERDE}✔${NC} ${GRIS}${NOM_ARCH}${NC} $(printf '%9s' "$(fmt_tam "$tam_arch")")  ${VERDE}listo${NC}"
    fin
    ARCHIVOS_HECHOS+=("$ARCHIVO")
  else
    # ============ MODO seccionado: un .tar.gz por sección, directo desde el origen ============
    fase "[2/2] 🗜  Comprimiendo por secciones -> $RAIZ"
    mkdir -p "$RAIZ"
    HECHO_KB=0
    INI=$(date +%s)
    for ((s = 0; s < NS; s++)); do
      if [ "${SEC_ESTADO[$s]}" -eq 3 ]; then continue; fi
      nom="${SEL_NOM[$s]}-$FECHA"
      # Staging con symlinks: dentro del archivo todo queda bajo la carpeta "<Sección>-<fecha>/"
      rm -rf "$TMPD/stage"
      mkdir -p "$TMPD/stage/$nom"
      STAGE_ARGS=()
      for ((i = 0; i < NI; i++)); do
        if [ "${IT_SEC[$i]}" -ne "$s" ] || [ "${IT_ESTADO[$i]}" -eq 3 ]; then continue; fi
        mkdir -p "$TMPD/stage/$nom/$(dirname "${IT_DEST[$i]}")"
        ln -s "${IT_ORIG[$i]}" "$TMPD/stage/$nom/${IT_DEST[$i]}"
        STAGE_ARGS+=("$nom/${IT_DEST[$i]}")
      done
      SEC_ESTADO[$s]=1
      TAR_EXTRA=()
      while IFS= read -r x; do
        if [ -n "$x" ]; then TAR_EXTRA+=(--exclude "*/$x"); fi
      done <<< "$(excl_sec "${SEL_KEYS[$s]}")"
      # Con destino externo se comprime directo allá (sin copia local) como *.parcial;
      # solo toma el nombre final cuando se verifica.
      local final="$RAIZ/$nom.tar.gz" salida="$RAIZ/$nom.tar.gz"
      if [ -n "$GUARDAR" ]; then salida="$final.parcial"; fi
      apartar_ilegibles "$TMPD/stage" "${STAGE_ARGS[@]}"
      lanzar_tar "$salida" "$TMPD/stage" "${STAGE_ARGS[@]}"
      while kill -0 "$TAR_PID" 2>/dev/null; do
        h=$(cat "$PROG" 2>/dev/null || echo 0)
        h=${h:-0}
        construir_filas_sec "$s" "$h"
        barra $((HECHO_KB + h)) "$TOTAL_KB" "$INI" "${FILAS[@]}"
        sleep 1
      done
      terminar_tar "${SEL_NOM[$s]}"
      ARCH_KB[$s]=$(kb_de "$salida")
      if [ "$TAR_AVISOS" -eq 1 ] || [ "$ILEGIBLES" -eq 1 ]; then SEC_ESTADO[$s]=4; else SEC_ESTADO[$s]=2; fi
      HECHO_KB=$((HECHO_KB + SEC_TAM[$s]))
      construir_filas_sec "$s" 0
      barra "$HECHO_KB" "$TOTAL_KB" "$INI" "${FILAS[@]}"
      if [ -n "$GUARDAR" ]; then
        fin
        local envio=0
        ARCHIVO_ACTUAL=$salida; ARCHIVO_PARCIAL=1
        gzip -t "$salida" 2>>"$ERR_LOG" &
        con_giro $! "Verificando $nom.tar.gz en el destino…"
        if wait $!; then mv "$salida" "$final" || envio=1; else envio=1; rm -f "$salida"; fi
        ARCHIVO_PARCIAL=0
        if [ "$envio" -ne 0 ]; then pista_faltan; exit 1; fi
        printf '\033[%dA\r' "$BLOQUE_L" # vuelve arriba del bloque para seguir redibujando en su lugar
      fi
      ARCHIVOS_HECHOS+=("$final")
    done
    fin
    copiar_herramienta
  fi

  # --- Resumen ---
  local a LOG_FINAL
  printf '%s%s✔ Listo en %s.%s %sInició %s · terminó %s%s\n' "$VERDE" "$NEG" "$(fmt_t $(($(date +%s) - GLOBAL_INI)))" "$NC" \
    "$GRIS" "$HORA_INI" "$(date +%H:%M:%S)" "$NC"
  for a in "${ARCHIVOS_HECHOS[@]}"; do
    printf '  %s%8s%s  %s\n' "$CIAN" "$(fmt_tam "$(kb_de "$a")")" "$NC" "$a"
  done
  if [ "$MODO" = full ]; then
    printf '%sCarpeta sin comprimir conservada en:%s %s\n' "$GRIS" "$NC" "$RAIZ"
  fi
  printf '%sPara restaurar:%s ./respaldo-mac.sh restaurar "%s"  %s(el script viaja dentro de esa carpeta)%s\n' "$GRIS" "$NC" "${RAIZ/#$HOME/~}" "$GRIS" "$NC"
  for ((s = 0; s < NS; s++)); do
    if [ "${SEL_KEYS[$s]}" = brave ] && [ "${SEC_ESTADO[$s]}" -ne 3 ]; then
      aviso "Brave: contraseñas y cookies solo se descifran en este Mac (su llave vive en tu Keychain)."
      printf '%s  Para un Mac nuevo, exporta tus contraseñas a CSV desde brave://settings/passwords.%s\n' "$GRIS" "$NC"
    fi
  done
  if [ -s "$ERR_LOG" ]; then
    LOG_FINAL="$DESTINO/${FECHA}-errores.log"
    { echo "=== $(date '+%F %T') ==="; cat "$ERR_LOG"; } >> "$LOG_FINAL"
    aviso "Hubo avisos o errores de lectura (archivos sin permiso, etc.)."
    printf '%sDetalle en:%s %s\n' "$GRIS" "$NC" "$LOG_FINAL"
  fi
}

# ============================================================================================
# Subcomando: restaurar
# ============================================================================================
# Orden de restauración: lo ligero primero, Brave y Claude al final (Claude siempre último).
ORDEN_REST=(home ssh gpg tauri desktop pictures documents music sites brave claude)

idx_sec() { # idx_sec <clave> -> índice en SEC_KEYS
  local i
  for ((i = 0; i < ${#SEC_KEYS[@]}; i++)); do
    if [ "${SEC_KEYS[$i]}" = "$1" ]; then echo "$i"; return 0; fi
  done
  return 1
}

nombre_antes() { # nombre_antes <ruta> -> ruta.antes-FECHA-HORA sin colisión
  local base="$1.antes-$SELLO" n=1 r
  r=$base
  while [ -e "$r" ]; do r="$base-$n"; n=$((n + 1)); done
  echo "$r"
}

apartar() { # apartar <ruta> <ruta.antes>: mueve lo que había, o su contenido si macOS protege la carpeta
  if mv "$1" "$2" 2>/dev/null; then return 0; fi
  # Escritorio, Documentos, Imágenes y Música no se pueden mover, pero lo de adentro sí
  if [ ! -d "$1" ] || [ -L "$1" ] || ! mkdir "$2" 2>>"$ERR_LOG"; then return 1; fi
  find "$1" -mindepth 1 -maxdepth 1 -exec mv {} "$2"/ \; 2>>"$ERR_LOG"
  if [ -z "$(ls -A "$1")" ]; then return 0; fi
  find "$2" -mindepth 1 -maxdepth 1 -exec mv {} "$1"/ \; 2>>"$ERR_LOG"
  rmdir "$2" 2>/dev/null || true
  return 1
}

descomprimir() { # descomprimir <archivo> <carpeta> <texto>: 0 bien · 1 no sirve, no usar · 2 faltó algo
  local pid log="$TMPD/tar.log"
  gzip -t "$1" 2>>"$ERR_LOG" & pid=$!
  con_giro "$pid" "Comprobando ${3}…"
  if ! wait "$pid"; then return 1; fi
  tar -xzf "$1" -C "$2" 2>"$log" & pid=$!
  con_giro "$pid" "Descomprimiendo ${3}…"
  if wait "$pid"; then return 0; fi
  cat "$log" >> "$ERR_LOG"
  if grep -qiE 'no space|write failed|truncated|damaged' "$log" || [ -z "$(ls -A "$2")" ]; then return 1; fi
  return 2
}

agregar_carpetas() { # agregar_carpetas <respaldo>: las carpetas propias de la app pasan a ser secciones
  # Carpeta-Trabajo›Videos-FECHA.tar.gz va en ~/Trabajo/Videos
  local f nom
  for f in "$1"/Carpeta-*.tar.gz "$1"/Carpeta-*.tar.gz.age; do
    [ -f "$f" ] || continue
    nom=$(basename "${f%.age}" .tar.gz); nom=${nom%-*}; nom=${nom#Carpeta-}
    nom=$(printf '%s' "$nom" | sed 's|›|/|g')
    case "/$nom/" in *"/../"* | *"/./"* | *"//"*) continue ;; esac
    if ! idx_sec "carpeta:$nom" >/dev/null; then
      SEC_KEYS+=("carpeta:$nom"); SEC_NOMS+=("$nom"); ORDEN_REST+=("carpeta:$nom")
    fi
    CARPETA_ARCH[$(idx_sec "carpeta:$nom")]=$f
  done
}

con_giro() { # con_giro <pid> <texto>: spinner mientras corre el proceso
  local pid=$1 txt=$2 g=0 ini G='|/-\'
  ini=$(date +%s)
  while kill -0 "$pid" 2>/dev/null; do
    g=$(((g + 1) % 4))
    printf '\r\033[K  %s%s%s %s %s%ds%s' "$CIAN" "${G:$g:1}" "$NC" "$txt" "$GRIS" $(($(date +%s) - ini)) "$NC"
    sleep 0.3
  done
  printf '\r\033[K'
}

arreglar_permisos() { # arreglar_permisos <dir>: 700 carpetas, 600 llaves, 644 .pub; cuenta cambios
  local d=$1 f m want
  PERM_CAMBIOS=0
  [ -d "$d" ] || return 0
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    m=$(stat -f %Lp "$f" 2>/dev/null || echo 0)
    if [ -d "$f" ]; then want=700; else
      case "$f" in *.pub) want=644 ;; *) want=600 ;; esac
    fi
    if [ "$m" != "$want" ]; then chmod "$want" "$f" 2>/dev/null && PERM_CAMBIOS=$((PERM_CAMBIOS + 1)); fi
  done <<< "$(find "$d")"
}

# Respaldos con contraseña de la app Backup vlv: archivos .tar.gz.age, formato público de age.
# Los abre la copia de la app que va dentro del respaldo. La contraseña no se escribe en disco ni en argumentos.
DESCIFRADOR=""; CLAVE=""; ABIERTO=""
buscar_descifrador() { # buscar_descifrador <carpeta del respaldo>
  local a
  if [ -n "${BACKUP_VLV:-}" ]; then DESCIFRADOR=$BACKUP_VLV; return 0; fi
  if [ -f "$1/Backup vlv.app.zip" ]; then
    mkdir -p "$TMPD/app"
    ditto -x -k "$1/Backup vlv.app.zip" "$TMPD/app" 2>>"$ERR_LOG" || true
  fi
  for a in "$TMPD/app" /Applications; do
    a="$a/Backup vlv.app/Contents/MacOS/backup-vlv"
    if [ -x "$a" ]; then DESCIFRADOR=$a; return 0; fi
  done
  return 1
}

preparar_clave() { # preparar_clave <archivo.age>: pide la contraseña y la prueba
  local intento rc
  if ! buscar_descifrador "$(dirname "$1")"; then
    error "Este respaldo tiene contraseña y no encuentro la app Backup vlv para abrirlo."
    echo "Instálala, o abre cada archivo con la herramienta age: age -d -o Seccion.tar.gz Seccion.tar.gz.age" >&2
    exit 1
  fi
  for intento in 1 2 3; do
    printf '  🔑 Contraseña del respaldo: '
    IFS= read -rs CLAVE || true
    printf '\n'
    rc=0
    printf '%s\n' "$CLAVE" | "$DESCIFRADOR" --decrypt "$1" 2>>"$ERR_LOG" >/dev/null || rc=$?
    # Si está dañado, la contraseña ya sirvió: se avisa al llegar a esa sección
    if [ "$rc" -ne 1 ]; then return 0; fi
    aviso "Esa no es."
  done
  error "Contraseña incorrecta. No se tocó nada."
  exit 1
}

abrir_archivo() { # abrir_archivo <archivo>: deja en ABIERTO un .tar.gz que tar puede leer
  local pid
  ABIERTO=$1
  if [ "${1%.age}" = "$1" ]; then return 0; fi
  ABIERTO="$TMPD/descifrado.tar.gz"
  # Completo antes de usarlo: así un archivo alterado nunca llega a restaurarse
  (umask 077; printf '%s\n' "$CLAVE" | "$DESCIFRADOR" --decrypt "$1" > "$ABIERTO" 2>>"$ERR_LOG") & pid=$!
  con_giro "$pid" "Descifrando $(basename "$1")…"
  if wait "$pid"; then return 0; fi
  rm -f "$ABIERTO"
  return 1
}

cerrar_archivo() { rm -f "$TMPD/descifrado.tar.gz"; }

cmd_restaurar() {
  local ORIGEN="" SOLO_DADO=0 SOLO="" MEZCLAR=0 DEST_REST="" DRY=0 SI=0 CONBREW=0
  while [ $# -gt 0 ]; do
    case "$1" in
      --solo) shift; if [ $# -eq 0 ]; then error "--solo necesita una lista"; exit 2; fi; SOLO_DADO=1; SOLO=$1 ;;
      --solo=*) SOLO_DADO=1; SOLO=${1#--solo=} ;;
      --mezclar) MEZCLAR=1 ;;
      --reemplazar) MEZCLAR=0 ;;
      --destino) shift; if [ $# -eq 0 ]; then error "--destino necesita una ruta"; exit 2; fi; DEST_REST=$1 ;;
      --destino=*) DEST_REST=${1#--destino=} ;;
      --dry-run | -n) DRY=1 ;;
      --si) SI=1 ;;
      --con-brew) CONBREW=1 ;;
      -h | -help | --help | help) mostrar_ayuda; exit 0 ;;
      -*) error "Opción desconocida: $1"; echo "Usa --help para ver las opciones." >&2; exit 2 ;;
      *) if [ -n "$ORIGEN" ]; then error "Solo se acepta un respaldo a la vez."; exit 2; fi; ORIGEN=$1 ;;
    esac
    shift
  done
  if [ -z "$ORIGEN" ]; then error "Falta el respaldo a restaurar (carpeta DiaMesAño o archivo .tar.gz)."; exit 2; fi
  if [ ! -e "$ORIGEN" ]; then error "No existe: $ORIGEN"; exit 1; fi
  ORIGEN=$(cd "$(dirname "$ORIGEN")" && pwd)/$(basename "$ORIGEN")

  local DEST_HOME=$HOME REAL=1 i k s p
  if [ -n "$DEST_REST" ]; then
    mkdir -p "$DEST_REST"
    DEST_HOME=$(cd "$DEST_REST" && pwd)
    REAL=0
  fi

  iniciar_sesion
  SELLO=$(date +%Y%m%d-%H%M%S)

  # --- Detectar el formato del respaldo ---
  fase "[1/4] 🔍 Leyendo el respaldo"
  SRC_ARCH=(); SRC_LST=()
  for ((i = 0; i < ${#SEC_KEYS[@]}; i++)); do SRC_ARCH[$i]=""; done
  FULL_ARCH=""; FULL_DIR=""
  local f nom top a
  if [ -d "$ORIGEN" ]; then
    for f in "$ORIGEN"/*.tar.gz "$ORIGEN"/*.tar.gz.age; do
      [ -f "$f" ] || continue
      nom=$(basename "$f")
      for ((i = 0; i < ${#SEC_NOMS[@]}; i++)); do
        case "$nom" in "${SEC_NOMS[$i]}-"*) SRC_ARCH[$i]=$f ;; esac
      done
    done
    CARPETA_ARCH=()
    agregar_carpetas "$ORIGEN"
    for ((i = 0; i < ${#SEC_KEYS[@]}; i++)); do
      case "${SEC_KEYS[$i]}" in carpeta:*) SRC_ARCH[$i]=${CARPETA_ARCH[$i]:-} ;; esac
    done
    local hay=0
    for ((i = 0; i < ${#SEC_KEYS[@]}; i++)); do if [ -n "${SRC_ARCH[$i]}" ]; then hay=1; fi; done
    if [ "$hay" -eq 0 ]; then
      if [ -d "$ORIGEN/Claudio" ] || [ -d "$ORIGEN/Sites" ] || [ -e "$ORIGEN/.zshrc" ] || [ -d "$ORIGEN/.ssh" ]; then
        FULL_DIR=$ORIGEN
      else
        error "No reconozco ese respaldo: no hay archivos <Sección>-FECHA.tar.gz ni carpetas de un respaldo --full."
        exit 1
      fi
    fi
  elif [ "${ORIGEN%.age}" != "$ORIGEN" ]; then
    nom=$(basename "$ORIGEN")
    for ((i = 0; i < ${#SEC_NOMS[@]}; i++)); do
      case "$nom" in "${SEC_NOMS[$i]}-"*) SRC_ARCH[$i]=$ORIGEN ;; esac
    done
  else
    if ! tar -tzf "$ORIGEN" >/dev/null 2>&1; then error "No puedo leer $ORIGEN como .tar.gz."; exit 1; fi
    top=$(tar -tzf "$ORIGEN" 2>/dev/null | head -1 || true)
    top=${top#./}; top=${top%%/*}
    local casado=0
    for ((i = 0; i < ${#SEC_NOMS[@]}; i++)); do
      case "$top" in "${SEC_NOMS[$i]}-"*) SRC_ARCH[$i]=$ORIGEN; casado=1 ;; esac
    done
    if [ "$casado" -eq 0 ]; then FULL_ARCH=$ORIGEN; fi
  fi

  # --- Secciones pedidas ---
  # Separadas por saltos de línea: el nombre de una carpeta propia puede tener espacios
  local SALTO=$'\n' PEDIDAS=$'\n'
  if [ -n "${CARPETAS_PEDIDAS:-}" ]; then PEDIDAS="$SALTO$CARPETAS_PEDIDAS$SALTO"; fi
  if [ "$SOLO_DADO" -eq 1 ]; then
    if [ -z "$SOLO" ]; then error "--solo recibió una lista vacía."; exit 2; fi
    IFS=',' read -ra LISTA_P <<< "$(printf '%s' "$SOLO" | tr 'A-Z' 'a-z')"
    for p in "${LISTA_P[@]}"; do
      p=${p// /}; [ -n "$p" ] || continue
      if ! k=$(normaliza "$p"); then error "Sección desconocida: '$p'."; exit 2; fi
      PEDIDAS="$PEDIDAS$k$SALTO"
    done
  elif [ -z "${CARPETAS_PEDIDAS:-}" ]; then
    for k in "${SEC_KEYS[@]}"; do PEDIDAS="$PEDIDAS$k$SALTO"; done
  fi

  # Con un archivo --full, se necesita su lista (dry-run) o extraerlo completo (real)
  local FULL_PFX_ROOT=""
  if [ -n "$FULL_ARCH" ]; then
    tar -tzf "$FULL_ARCH" 2>/dev/null > "$TMPD/lst.full" || true
  fi

  # item_hay <índice_sec> <dest> <dir_fuente>
  # (en dry-run con archivos se consulta la lista; si no, se consulta el disco)
  RESTA_KEYS=()   # secciones a restaurar, en orden
  for k in "${ORDEN_REST[@]}"; do
    case "$PEDIDAS" in *"$SALTO$k$SALTO"*) ;; *) continue ;; esac
    i=$(idx_sec "$k")
    case "$k" in carpeta:*) if [ -z "${SRC_ARCH[$i]:-}" ]; then continue; fi ;; esac
    if [ -n "${SRC_ARCH[$i]:-}" ] || [ -n "$FULL_DIR" ] || [ -n "$FULL_ARCH" ]; then
      RESTA_KEYS+=("$k")
    else
      printf '  %s· %s: no viene en este respaldo%s\n' "$GRIS" "${SEC_NOMS[$i]}" "$NC"
    fi
  done
  if [ ${#RESTA_KEYS[@]} -eq 0 ]; then error "Nada que restaurar con esa selección."; exit 1; fi

  # --- Contraseña, si la app cifró el respaldo ---
  for k in "${RESTA_KEYS[@]}"; do
    f=${SRC_ARCH[$(idx_sec "$k")]:-}
    if [ "${f%.age}" != "$f" ]; then preparar_clave "$f"; break; fi
  done

  # --- Chequeos previos ---
  fase "[2/4] 🛡  Chequeos previos"
  local bloqueo=0
  for k in "${RESTA_KEYS[@]}"; do
    if [ "$REAL" -eq 1 ] && [ "$DRY" -eq 0 ]; then
      if [ "$k" = brave ] && pgrep -x "Brave Browser" >/dev/null 2>&1; then
        error "Brave está abierto. Ciérralo por completo (Cmd+Q)."; bloqueo=1
      fi
      if [ "$k" = claude ] && { pgrep -x "Claude" >/dev/null 2>&1 || pgrep -x "claude" >/dev/null 2>&1; }; then
        error "Claude (app o Claude Code) está abierto. Ciérralo y corre esto desde una Terminal normal: ./respaldo-mac.sh restaurar <respaldo> --solo claude"
        bloqueo=1
      fi
    fi
  done
  if [ "$bloqueo" -eq 1 ]; then exit 1; fi
  printf '  %s✔%s Nada bloquea la restauración\n' "$VERDE" "$NC"
  if [ "$REAL" -eq 0 ]; then printf '  %s•%s Destino de prueba: %s\n' "$MAG" "$NC" "$DEST_HOME"; fi

  # --- Plan ---
  fase "[3/4] 🗂  Plan"
  local est="reemplazar (lo existente se mueve a .antes-$SELLO, nunca se borra)"
  if [ "$MEZCLAR" -eq 1 ]; then est="mezclar (solo agrega lo que falta o es más viejo; no pisa lo más nuevo)"; fi
  printf '  %sEstrategia:%s %s\n' "$GRIS" "$NC" "$est"
  printf '  %sSecciones:%s ' "$GRIS" "$NC"
  for k in "${RESTA_KEYS[@]}"; do printf '%s ' "${SEC_NOMS[$(idx_sec "$k")]}"; done
  printf '\n'
  if [ "$DRY" -eq 1 ]; then
    local rel dest disp opt tgt
    local lst pre
    for k in "${RESTA_KEYS[@]}"; do
      i=$(idx_sec "$k")
      lst=""
      if [ -n "${SRC_ARCH[$i]}" ]; then
        if ! abrir_archivo "${SRC_ARCH[$i]}"; then error "No puedo descifrar $(basename "${SRC_ARCH[$i]}")."; exit 1; fi
        lst=$(tar -tzf "$ABIERTO" 2>/dev/null || true)
        cerrar_archivo
      elif [ -n "$FULL_ARCH" ]; then lst=$(cat "$TMPD/lst.full")
      fi
      while IFS='|' read -r rel dest disp opt; do
        if [ "$rel" = "@brewfile" ]; then tgt="$DEST_HOME/Brewfile"; else tgt="$DEST_HOME/$rel"; fi
        # ¿viene este elemento en el respaldo?
        if [ "${k#carpeta:}" != "$k" ]; then : # el archivo entero es esa carpeta; tar escribe los acentos de otra forma
        elif [ -n "$lst" ]; then
          if [ "$k" = claude ] && [ -n "$FULL_ARCH" ]; then pre="Claudio/"; else pre=""; fi
          if ! grep -qF "/$pre$dest" <<< "$lst"; then continue; fi
        elif [ -n "$FULL_DIR" ]; then
          if [ "$k" = claude ]; then [ -e "$FULL_DIR/Claudio/$dest" ] || continue; else [ -e "$FULL_DIR/$dest" ] || continue; fi
        fi
        if [ -e "$tgt" ]; then
          if [ "$MEZCLAR" -eq 1 ]; then p="se mezclaría en"; else p="se movería a .antes y se reemplazaría"; fi
        else p="se crearía"; fi
        printf '  %s•%s %s %s: %s\n' "$MAG" "$NC" "$disp" "$p" "${tgt/#$HOME/~}"
      done <<< "$(items_de "$k")"
    done
    aviso "Modo --dry-run: no se tocó nada."
    exit 0
  fi
  if [ "$SI" -eq 0 ]; then
    printf '%s¿Continuar? (s/N) %s' "$NEG" "$NC"
    read -r resp || resp=""
    case "$resp" in s | S | si | SI | sí | Sí) ;; *) echo "Cancelado, no se tocó nada."; exit 0 ;; esac
  fi

  # --- Restaurar ---
  fase "[4/4] ♻️  Restaurando"
  local rc INCOMPLETO=0
  if [ -n "$FULL_ARCH" ]; then
    mkdir -p "$TMPD/xfull"
    rc=0
    descomprimir "$FULL_ARCH" "$TMPD/xfull" "el archivo completo (temporal)" || rc=$?
    if [ "$rc" -eq 1 ]; then error "El archivo está dañado o no hay espacio para descomprimirlo. No se tocó nada."; exit 1; fi
    if [ "$rc" -eq 2 ]; then aviso "No se pudo descomprimir algo del respaldo."; INCOMPLETO=1; fi
    top=$(ls "$TMPD/xfull" | head -1)
    FULL_DIR="$TMPD/xfull/$top"
  fi
  local OKS=() OMIT=() ANTES_LIST=() FALLAS=$INCOMPLETO BREW_OK=0 PERMS_MSG="" src base rel dest disp opt tgt ant pid
  for k in "${RESTA_KEYS[@]}"; do
    i=$(idx_sec "$k")
    # directorio que contiene los destinos de esta sección
    if [ -n "${SRC_ARCH[$i]}" ]; then
      mkdir -p "$TMPD/x$i"
      if ! abrir_archivo "${SRC_ARCH[$i]}"; then
        printf '  %s✖ %s: no se pudo descifrar (está dañado o tiene otra contraseña). No se tocó nada de esa sección%s\n' "$ROJO" "${SEC_NOMS[$i]}" "$NC"
        FALLAS=$((FALLAS + 1))
        continue
      fi
      rc=0
      descomprimir "$ABIERTO" "$TMPD/x$i" "${SEC_NOMS[$i]}" || rc=$?
      cerrar_archivo
      if [ "$rc" -eq 1 ]; then
        printf '  %s✖ %s: el archivo está dañado o no hay espacio. No se tocó nada de esa sección%s\n' "$ROJO" "${SEC_NOMS[$i]}" "$NC"
        FALLAS=$((FALLAS + 1))
        rm -rf "$TMPD/x$i"
        continue
      fi
      if [ "$rc" -eq 2 ]; then
        printf '  %s⚠ %s: algo no se pudo descomprimir; se restaura lo demás%s\n' "$AMAR" "${SEC_NOMS[$i]}" "$NC"
        FALLAS=$((FALLAS + 1))
      fi
      base="$TMPD/x$i/$(ls "$TMPD/x$i" | head -1)"
    elif [ "$k" = claude ]; then base="$FULL_DIR/Claudio"
    else base=$FULL_DIR; fi
    while IFS='|' read -r rel dest disp opt; do
      src="$base/$dest"
      if [ "$rel" = "@brewfile" ]; then tgt="$DEST_HOME/Brewfile"; else tgt="$DEST_HOME/$rel"; fi
      if [ ! -e "$src" ]; then
        if [ "$opt" -eq 0 ]; then printf '  %s⚠ %s no venía en el respaldo%s\n' "$AMAR" "$disp" "$NC"; OMIT+=("$disp"); fi
        continue
      fi
      mkdir -p "$(dirname "$tgt")"
      rc=0
      if [ "$MEZCLAR" -eq 1 ] && [ -e "$tgt" ]; then
        if [ -d "$src" ]; then
          rsync -a --update "$src/" "$tgt/" 2>>"$ERR_LOG" & pid=$!
        else
          { [ "$src" -nt "$tgt" ] && cp -p "$src" "$tgt"; true; } 2>>"$ERR_LOG" & pid=$!
        fi
        con_giro "$pid" "Mezclando ${disp}…"
        wait "$pid" || rc=$?
      else
        if [ -e "$tgt" ] || [ -L "$tgt" ]; then
          ant=$(nombre_antes "$tgt")
          if ! apartar "$tgt" "$ant"; then
            printf '  %s✖ %s: no se pudo apartar lo que ya tienes; se deja como está%s\n' "$ROJO" "$disp" "$NC"
            FALLAS=$((FALLAS + 1))
            continue
          fi
          ANTES_LIST+=("$ant")
        fi
        ditto "$src" "$tgt" 2>>"$ERR_LOG" & pid=$!
        con_giro "$pid" "Copiando ${disp}…"
        wait "$pid" || rc=$?
      fi
      if [ "$rc" -eq 0 ]; then
        printf '  %s✔%s %s %s→ %s%s\n' "$VERDE" "$NC" "$disp" "$GRIS" "${tgt/#$HOME/~}" "$NC"
        OKS+=("$disp")
        if [ "$rel" = "@brewfile" ]; then BREW_OK=1; fi
      else
        printf '  %s✖ %s falló (código %s)%s\n' "$ROJO" "$disp" "$rc" "$NC"
        FALLAS=$((FALLAS + 1))
      fi
    done <<< "$(items_de "$k")"
    rm -rf "$TMPD/x$i"
    if [ "$k" = ssh ] || [ "$k" = gpg ] || [ "$k" = tauri ]; then
      case "$k" in gpg) arreglar_permisos "$DEST_HOME/.gnupg" ;; *) arreglar_permisos "$DEST_HOME/.$k" ;; esac
      printf '  %s🔐 permisos de %s: %d ajustes%s\n' "$GRIS" "$k" "$PERM_CAMBIOS" "$NC"
    fi
  done

  # Brewfile -> opcional brew bundle install
  local BREW_CMD="brew bundle install --file=\"\$HOME/Brewfile\""
  if [ "$BREW_OK" -eq 1 ] && [ "$CONBREW" -eq 1 ] && [ "$REAL" -eq 1 ]; then
    if command -v brew >/dev/null 2>&1; then
      fase "🍺 Instalando con Homebrew (puede tardar)"
      brew bundle install --file="$DEST_HOME/Brewfile" || { aviso "brew bundle reportó errores."; FALLAS=$((FALLAS + 1)); }
    else
      aviso "Homebrew no está instalado: se omitió --con-brew."
    fi
  fi

  # --- Resumen ---
  echo
  if [ "$FALLAS" -eq 0 ]; then
    printf '%s%s✔ Restauración lista en %s.%s %d elementos. %sInició %s · terminó %s%s\n' "$VERDE" "$NEG" "$(fmt_t $(($(date +%s) - GLOBAL_INI)))" "$NC" "${#OKS[@]}" \
      "$GRIS" "$HORA_INI" "$(date +%H:%M:%S)" "$NC"
  else
    printf '%s%s⚠ Terminó con %d fallas.%s Revisa lo marcado arriba.\n' "$AMAR" "$NEG" "$FALLAS" "$NC"
  fi
  if [ ${#ANTES_LIST[@]} -gt 0 ]; then
    printf '%sLo anterior se guardó (puedes borrarlo cuando confirmes que todo está bien):%s\n' "$GRIS" "$NC"
    for a in "${ANTES_LIST[@]}"; do printf '  %s\n' "${a/#$HOME/~}"; done
  fi
  if [ -s "$ERR_LOG" ]; then
    local LOG_FINAL="$DEST_HOME/${FECHA}-restauracion-errores.log"
    [ "$REAL" -eq 1 ] && LOG_FINAL="$DESTINO/${FECHA}-restauracion-errores.log"
    { echo "=== $(date '+%F %T') ==="; cat "$ERR_LOG"; } >> "$LOG_FINAL"
    aviso "Hubo avisos. Detalle en: $LOG_FINAL"
  fi
  if [ "$BREW_OK" -eq 1 ] && [ "$CONBREW" -eq 0 ]; then
    printf '\n%s🍺 Para instalar tus paquetes de Homebrew, copia y pega:%s\n  %s%s%s\n' "$NEG" "$NC" "$CIAN" "$BREW_CMD" "$NC"
  fi
  for k in ${OKS[@]+"${OKS[@]}"}; do
    if [ "$k" = "Brave (perfil)" ]; then
      aviso "Brave: si restauraste en OTRO Mac, contraseñas y cookies no se descifran (llave del Keychain)."
      printf '%s  Importa tu CSV en brave://settings/passwords y vuelve a iniciar sesión.%s\n' "$GRIS" "$NC"
    fi
  done
  [ "$FALLAS" -eq 0 ] || exit 1
}

# ============================================================================================
# Menú interactivo
# ============================================================================================
SCRIPT_PATH=$0
case "$SCRIPT_PATH" in /*) ;; *) SCRIPT_PATH="$PWD/$SCRIPT_PATH" ;; esac

hay_tty() { [ -t 0 ] && [ -t 1 ]; }

leer_tecla() { # TECLA = arriba|abajo|espacio|enter|q|a|n|otra
  local k r=""
  IFS= read -rsn1 k || { TECLA=q; return; }
  case "$k" in
    $'\033') read -rsn2 -t 1 r || true
      case "$r" in '[A') TECLA=arriba ;; '[B') TECLA=abajo ;; *) TECLA=otra ;; esac ;;
    ' ') TECLA=espacio ;;
    '') TECLA=enter ;;
    q | Q) TECLA=q ;;
    a | A) TECLA=a ;;
    n | N) TECLA=n ;;
    *) TECLA=otra ;;
  esac
}

# menu_unico <título> <opciones...>  -> MENU_SEL (índice) ; 255 = salir
menu_unico() {
  local titulo=$1 n i pos=0 resp
  shift
  local ops=("$@")
  n=${#ops[@]}
  if ! hay_tty; then
    printf '\n%s%s%s\n' "$NEG" "$titulo" "$NC"
    for ((i = 0; i < n; i++)); do printf '  %d) %s\n' $((i + 1)) "${ops[$i]}"; done
    printf 'Elige (1-%d, q = salir): ' "$n"
    read -r resp || resp=q
    case "$resp" in q | Q | "") MENU_SEL=255 ;; *[!0-9]*) MENU_SEL=255 ;;
      *) if [ "$resp" -ge 1 ] && [ "$resp" -le "$n" ]; then MENU_SEL=$((resp - 1)); else MENU_SEL=255; fi ;;
    esac
    return
  fi
  printf '\n%s%s%s %s(↑↓ mover · Enter elegir · q salir)%s\n' "$NEG" "$titulo" "$NC" "$GRIS" "$NC"
  printf '\033[?25l'
  while true; do
    for ((i = 0; i < n; i++)); do
      if [ "$i" -eq "$pos" ]; then printf '\033[K  %s%s▶ %s%s\n' "$MAG" "$NEG" "${ops[$i]}" "$NC"
      else printf '\033[K    %s\n' "${ops[$i]}"; fi
    done
    leer_tecla
    printf '\033[%dA' "$n"
    case "$TECLA" in
      arriba) pos=$(((pos + n - 1) % n)) ;;
      abajo) pos=$(((pos + 1) % n)) ;;
      enter) MENU_SEL=$pos; break ;;
      q) MENU_SEL=255; break ;;
    esac
  done
  for ((i = 0; i < n; i++)); do printf '\033[K\n'; done
  printf '\033[%dA\033[?25h' "$n"
  if [ "$MENU_SEL" -ne 255 ]; then printf '  %s✔ %s%s\n' "$VERDE" "${ops[$MENU_SEL]}" "$NC"; fi
}

# menu_multi <título> <opciones...> con MULTI_ON (array de 0/1 inicial) y MULTI_BLOQ (1 = no seleccionable)
# resultado en MULTI_ON ; MULTI_OK=0 si cancela
menu_multi() {
  local titulo=$1 n i pos=0 resp mk
  shift
  local ops=("$@")
  n=${#ops[@]}
  MULTI_OK=1
  if ! hay_tty; then
    printf '\n%s%s%s\n' "$NEG" "$titulo" "$NC"
    for ((i = 0; i < n; i++)); do
      if [ "${MULTI_BLOQ[$i]:-0}" -eq 1 ]; then mk="-"; elif [ "${MULTI_ON[$i]}" -eq 1 ]; then mk="x"; else mk=" "; fi
      printf '  %d) [%s] %s\n' $((i + 1)) "$mk" "${ops[$i]}"
    done
    printf 'Números separados por coma (vacío = los marcados, q = cancelar): '
    read -r resp || resp=q
    if [ "$resp" = q ]; then MULTI_OK=0; return; fi
    if [ -n "$resp" ]; then
      for ((i = 0; i < n; i++)); do MULTI_ON[$i]=0; done
      IFS=',' read -ra _nums <<< "$resp"
      for p in "${_nums[@]}"; do
        p=${p// /}
        case "$p" in *[!0-9]* | "") continue ;; esac
        if [ "$p" -ge 1 ] && [ "$p" -le "$n" ] && [ "${MULTI_BLOQ[$((p - 1))]:-0}" -eq 0 ]; then MULTI_ON[$((p - 1))]=1; fi
      done
    fi
    return
  fi
  printf '\n%s%s%s\n%s(↑↓ mover · espacio marcar · a todo · n nada · Enter listo · q cancelar)%s\n' "$NEG" "$titulo" "$NC" "$GRIS" "$NC"
  printf '\033[?25l'
  while true; do
    for ((i = 0; i < n; i++)); do
      if [ "${MULTI_BLOQ[$i]:-0}" -eq 1 ]; then mk="${GRIS}·${NC}"
      elif [ "${MULTI_ON[$i]}" -eq 1 ]; then mk="${VERDE}◉${NC}"; else mk="○"; fi
      if [ "$i" -eq "$pos" ]; then printf '\033[K  %s▶%s %s %s%s%s\n' "$MAG" "$NC" "$mk" "$NEG" "${ops[$i]}" "$NC"
      elif [ "${MULTI_BLOQ[$i]:-0}" -eq 1 ]; then printf '\033[K    %s %s%s%s\n' "$mk" "$GRIS" "${ops[$i]}" "$NC"
      else printf '\033[K    %s %s\n' "$mk" "${ops[$i]}"; fi
    done
    leer_tecla
    printf '\033[%dA' "$n"
    case "$TECLA" in
      arriba) pos=$(((pos + n - 1) % n)) ;;
      abajo) pos=$(((pos + 1) % n)) ;;
      espacio) if [ "${MULTI_BLOQ[$pos]:-0}" -eq 0 ]; then MULTI_ON[$pos]=$((1 - MULTI_ON[$pos])); fi ;;
      a) for ((i = 0; i < n; i++)); do if [ "${MULTI_BLOQ[$i]:-0}" -eq 0 ]; then MULTI_ON[$i]=1; fi; done ;;
      n) for ((i = 0; i < n; i++)); do MULTI_ON[$i]=0; done ;;
      enter) break ;;
      q) MULTI_OK=0; break ;;
    esac
  done
  for ((i = 0; i < n; i++)); do printf '\033[K\n'; done
  printf '\033[%dA\033[?25h' "$n"
}

pregunta_sn() { # pregunta_sn <texto> <defecto s|n>: devuelve 0 si sí
  local resp def=$2 hint="(S/n)"
  if [ "$def" = n ]; then hint="(s/N)"; fi
  printf '%s%s %s%s ' "$NEG" "$1" "$hint" "$NC"
  read -r resp || resp=""
  [ -z "$resp" ] && resp=$def
  case "$resp" in s | S | si | SI | sí | Sí) return 0 ;; *) return 1 ;; esac
}

tam_sec_kb() { # tam_sec_kb <clave>: KB estimados de una sección (0 si no existe)
  local k=$1 rel dest disp opt o t=0 x pats kb
  while IFS='|' read -r rel dest disp opt; do
    [ "$rel" = "@brewfile" ] && continue
    o="$HOME/$rel"
    [ -e "$o" ] || continue
    pats=()
    while IFS= read -r x; do if [ -n "$x" ]; then pats+=("$x"); fi; done <<< "$(excl_sec "$k")"
    kb=$(tam_sin_excl "$o" ${pats[@]+"${pats[@]}"})
    t=$((t + kb))
  done <<< "$(items_de "$k")"
  echo "$t"
}

# elegir_lugar <título>: deja en LUGAR la carpeta elegida (Descargas, un volumen o una ruta)
elegir_lugar() {
  local v ruta ops=("📥 Descargas de este Mac") rutas=("$DESTINO")
  for v in /Volumes/*; do
    if [ -d "$v" ] && [ ! -L "$v" ] && [ "$v" != /Volumes/Recovery ]; then
      ops+=("💽 $(basename "$v")"); rutas+=("$v")
    fi
  done
  ops+=("✏️  Escribir otra ruta…")
  menu_unico "$1" "${ops[@]}"
  [ "$MENU_SEL" -ne 255 ] || return 1
  if [ "$MENU_SEL" -eq $((${#ops[@]} - 1)) ]; then
    printf 'Carpeta (puedes arrastrarla aquí): '
    read ruta || ruta="" # sin -r: así se quitan las \ que agrega el arrastre
    LUGAR=${ruta/#\~/$HOME}
  else
    LUGAR=${rutas[$MENU_SEL]}
    if [ "$MENU_SEL" -gt 0 ]; then
      printf 'Subcarpeta dentro de %s (vacío = en la raíz): ' "$LUGAR"
      read ruta || ruta=""
      if [ -n "$ruta" ]; then LUGAR="$LUGAR/$ruta"; fi
    fi
  fi
  if [ -z "$LUGAR" ]; then return 1; fi
  return 0
}

menu_respaldar() {
  local i k tam n=${#SEC_KEYS[@]} ops=() sel="" args=()
  printf '\n%sMidiendo tamaños…%s\n' "$GRIS" "$NC"
  MULTI_ON=(); MULTI_BLOQ=()
  for ((i = 0; i < n; i++)); do
    k=${SEC_KEYS[$i]}
    tam=$(tam_sec_kb "$k")
    if [ "$tam" -gt 0 ]; then
      ops+=("$(printf '%-10s %9s' "${SEC_NOMS[$i]}" "$(fmt_tam "$tam")")"); MULTI_BLOQ[$i]=0; MULTI_ON[$i]=1
    else
      ops+=("$(printf '%-10s %9s' "${SEC_NOMS[$i]}" "no existe")"); MULTI_BLOQ[$i]=1; MULTI_ON[$i]=0
    fi
    if [ "$k" = brave ] && pgrep -x "Brave Browser" >/dev/null 2>&1; then
      ops[$i]="${ops[$i]}  (Brave abierto)"; MULTI_BLOQ[$i]=1; MULTI_ON[$i]=0
    fi
  done
  menu_multi "📦 ¿Qué quieres respaldar?" "${ops[@]}"
  [ "$MULTI_OK" -eq 1 ] || { echo "Cancelado."; return; }
  for ((i = 0; i < n; i++)); do
    if [ "${MULTI_ON[$i]}" -eq 1 ]; then sel="$sel${sel:+,}${SEC_KEYS[$i]}"; fi
  done
  if [ -z "$sel" ]; then echo "No marcaste nada."; return; fi
  elegir_lugar "💾 ¿Dónde lo guardo?" || { echo "Cancelado."; return; }
  args=(--solo "$sel")
  if [ "$LUGAR" = "$DESTINO" ]; then
    menu_unico "🗜  ¿Cómo lo guardo?" "Un archivo por sección (recomendado)" "Un solo archivo (--full, conserva también la carpeta)"
    [ "$MENU_SEL" -ne 255 ] || { echo "Cancelado."; return; }
    if [ "$MENU_SEL" -eq 1 ]; then args+=(--full); fi
  else
    if [ ! -d "$LUGAR" ]; then
      if [ -d "$(dirname "$LUGAR")" ] && pregunta_sn "No existe $LUGAR. ¿La creo?" s; then
        mkdir "$LUGAR" || return 0
      else
        error "No existe: $LUGAR"; return
      fi
    fi
    args+=(--guardar-en "$LUGAR")
  fi
  printf '\n%sSe respaldará:%s %s\n%sDestino:%s %s/%s\n' "$GRIS" "$NC" "$sel" "$GRIS" "$NC" "${LUGAR/#$HOME/~}" "$FECHA"
  pregunta_sn "¿Empezar?" s || { echo "Cancelado."; return; }
  # sin `|| …` en el subshell: eso apagaría set -e dentro del respaldo
  set +e
  ( set -e; cmd_respaldar "${args[@]}" )
  MENU_RC=$?
  set -e
  MENU_FIN=1 # terminado el respaldo, el programa se cierra
  if [ -d "$LUGAR/$FECHA" ]; then open "$LUGAR/$FECHA" 2>/dev/null || true; fi
  if [ "$MENU_RC" -eq 0 ]; then
    printf '\n%s%s🏁 Respaldo terminado.%s\n' "$VERDE" "$NEG" "$NC"
  else
    printf '\n%s%s✖ El respaldo terminó con errores (%s). Revisa los mensajes de arriba.%s\n' "$ROJO" "$NEG" "$(date +%H:%M:%S)" "$NC"
  fi
  return 0
}

# lista carpetas DiaMesAño (y .tar.gz sueltos) en ~/Downloads
listar_respaldos() { # listar_respaldos <carpeta>: llena RESP_RUTAS (arreglo)
  local f base=$1
  RESP_RUTAS=()
  for f in "$base"/[0-3][0-9][A-Z][A-Z][A-Z][0-9][0-9][0-9][0-9] "$base"/[0-3][0-9][A-Z][A-Z][A-Z][0-9][0-9][0-9][0-9]-[0-9]*; do
    [ -d "$f" ] && RESP_RUTAS+=("$f")
  done
  for f in "$base"/[0-3][0-9][A-Z][A-Z][A-Z][0-9][0-9][0-9][0-9].tar.gz; do
    [ -f "$f" ] && [ ! -d "${f%.tar.gz}" ] && RESP_RUTAS+=("$f")
  done
  return 0
}

menu_ver() {
  local f n nombre tam
  elegir_lugar "🔎 ¿Dónde busco?" || { echo "Cancelado."; return; }
  listar_respaldos "$LUGAR"
  if [ ${#RESP_RUTAS[@]} -eq 0 ]; then aviso "No hay respaldos en ${LUGAR/#$HOME/~}."; return; fi
  printf '\n%sRespaldos en %s:%s\n' "$NEG" "${LUGAR/#$HOME/~}" "$NC"
  for f in "${RESP_RUTAS[@]}"; do
    tam=$(du -sh "$f" 2>/dev/null | awk '{print $1}')
    printf '  %s📁 %s%s  %s%s%s\n' "$CIAN" "$(basename "$f")" "$NC" "$GRIS" "$tam" "$NC"
    if [ -d "$f" ]; then
      for n in "$f"/*.tar.gz "$f"/*.tar.gz.age; do if [ -f "$n" ]; then printf '       %s%s%s\n' "$GRIS" "$(basename "$n")" "$NC"; fi; done
    fi
  done
  return 0
}

menu_restaurar() {
  local ops=() f i k sel="" args=() ORIG rutalibre
  CARPETAS_PEDIDAS="" # las lee cmd_restaurar
  elegir_lugar "🔎 ¿Dónde está el respaldo?" || { echo "Cancelado."; return; }
  listar_respaldos "$LUGAR"
  for f in ${RESP_RUTAS[@]+"${RESP_RUTAS[@]}"}; do ops+=("$(basename "$f")"); done
  ops+=("Otra ruta…")
  menu_unico "♻️  ¿Qué respaldo restauro?" "${ops[@]}"
  [ "$MENU_SEL" -ne 255 ] || { echo "Cancelado."; return; }
  if [ "$MENU_SEL" -eq $((${#ops[@]} - 1)) ]; then
    printf 'Ruta de la carpeta o .tar.gz: '
    read -r rutalibre || rutalibre=""
    rutalibre=${rutalibre/#\~/$HOME}
    ORIG=$rutalibre
  else
    ORIG=${RESP_RUTAS[$MENU_SEL]}
  fi
  if [ ! -e "$ORIG" ]; then error "No existe: $ORIG"; return; fi

  CARPETA_ARCH=()
  if [ -d "$ORIG" ]; then agregar_carpetas "$ORIG"; fi
  # secciones presentes en el respaldo (carpeta seccionada: por nombre de archivo; si no, todas)
  local n=${#SEC_KEYS[@]}
  MULTI_ON=(); MULTI_BLOQ=(); ops=()
  for ((i = 0; i < n; i++)); do
    k=${SEC_KEYS[$i]}
    MULTI_ON[$i]=1; MULTI_BLOQ[$i]=0
    if [ -d "$ORIG" ] && ls "$ORIG"/*.tar.gz* >/dev/null 2>&1 && ! ls "$ORIG/${SEC_NOMS[$i]}-"*.tar.gz* >/dev/null 2>&1; then
      MULTI_ON[$i]=0; MULTI_BLOQ[$i]=1
    fi
    case "$k" in
      carpeta:*) if [ -n "${CARPETA_ARCH[$i]:-}" ]; then MULTI_ON[$i]=1; MULTI_BLOQ[$i]=0; else MULTI_ON[$i]=0; MULTI_BLOQ[$i]=1; fi ;;
    esac
    ops+=("$(printf '%-10s' "${SEC_NOMS[$i]}")")
  done
  # orden de restauración visual no importa: el script restaura en su orden
  menu_multi "🗂  ¿Qué secciones restauro?" "${ops[@]}"
  [ "$MULTI_OK" -eq 1 ] || { echo "Cancelado."; return; }
  for ((i = 0; i < n; i++)); do
    if [ "${MULTI_ON[$i]}" -ne 1 ]; then continue; fi
    case "${SEC_KEYS[$i]}" in
      carpeta:*) CARPETAS_PEDIDAS="$CARPETAS_PEDIDAS${CARPETAS_PEDIDAS:+$'\n'}${SEC_KEYS[$i]}" ;;
      *) sel="$sel${sel:+,}${SEC_KEYS[$i]}" ;;
    esac
  done
  if [ -z "$sel$CARPETAS_PEDIDAS" ]; then echo "No marcaste nada."; return; fi
  args=("$ORIG")
  if [ -n "$sel" ]; then args+=(--solo "$sel"); fi

  menu_unico "⚙️  Si algo ya existe en el destino…" \
    "Reemplazar (lo actual se mueve a .antes-FECHA-HORA, no se borra)" \
    "Mezclar (solo agrega lo que falta o es más viejo)"
  [ "$MENU_SEL" -ne 255 ] || { echo "Cancelado."; return; }
  if [ "$MENU_SEL" -eq 1 ]; then args+=(--mezclar); fi

  menu_unico "📍 ¿Dónde restauro?" "En mi HOME real ($HOME)" "En una carpeta de prueba (--destino)"
  [ "$MENU_SEL" -ne 255 ] || { echo "Cancelado."; return; }
  if [ "$MENU_SEL" -eq 1 ]; then
    printf 'Carpeta de prueba: '
    read -r rutalibre || rutalibre=""
    rutalibre=${rutalibre/#\~/$HOME}
    if [ -z "$rutalibre" ]; then echo "Cancelado."; return; fi
    args+=(--destino "$rutalibre")
  elif command -v brew >/dev/null 2>&1 && pregunta_sn "¿Instalo también los paquetes de Homebrew si hay Brewfile?" n; then
    args+=(--con-brew)
  fi
  if pregunta_sn "¿Hago primero una simulación (--dry-run)?" s; then
    ( cmd_restaurar "${args[@]}" --dry-run ) || true
    pregunta_sn "¿Restauro de verdad?" n || { echo "Listo, no se tocó nada."; return; }
  else
    pregunta_sn "¿Empiezo a restaurar?" n || { echo "Cancelado, no se tocó nada."; return; }
  fi
  # ya se confirmó aquí: --si evita preguntar dos veces
  set +e
  ( set -e; cmd_restaurar "${args[@]}" --si )
  MENU_RC=$?
  set -e
  MENU_FIN=1 # terminada la restauración, el programa se cierra
  if [ "$MENU_RC" -eq 0 ]; then
    printf '\n%s%s🏁 Restauración terminada.%s\n' "$VERDE" "$NEG" "$NC"
  else
    printf '\n%s%s✖ La restauración terminó con errores (%s). Revisa los mensajes de arriba.%s\n' "$ROJO" "$NEG" "$(date +%H:%M:%S)" "$NC"
  fi
  return 0
}

menu_principal() {
  local seguir=1
  MENU_FIN=0; MENU_RC=0
  printf '%s%s╭────────────────────────────────╮\n│  💾 respaldo-mac · %s │\n╰────────────────────────────────╯%s\n' "$CIAN" "$NEG" "$FECHA" "$NC"
  while [ "$seguir" -eq 1 ]; do
    menu_unico "¿Qué quieres hacer?" "📦 Respaldar" "♻️  Restaurar" "📁 Ver respaldos existentes" "❓ Ayuda" "👋 Salir"
    case "$MENU_SEL" in
      0) menu_respaldar ;;
      1) menu_restaurar ;;
      2) menu_ver ;;
      3) mostrar_ayuda ;;
      *) seguir=0 ;;
    esac
    if [ "$MENU_FIN" -eq 1 ]; then return "$MENU_RC"; fi
  done
  printf '%sHasta luego.%s\n' "$GRIS" "$NC"
}

# ============================================================================================
# Despacho de subcomandos
# ============================================================================================
main() {
  local cmd=${1:-}
  case "$cmd" in
    respaldar) shift; cmd_respaldar "$@" ;;
    --full | --solo | --solo=*) cmd_respaldar "$@" ;; # compatibilidad: banderas sueltas = respaldar
    restaurar) shift; cmd_restaurar "$@" ;;
    lista | --lista) mostrar_lista ;;
    menu) menu_principal ;;
    "") if hay_tty; then menu_principal; else mostrar_ayuda; fi ;;
    ayuda | help | -h | -help | --help) mostrar_ayuda ;;
    *) error "Subcomando desconocido: $cmd"; echo "Usa ./respaldo-mac.sh ayuda para ver las opciones." >&2; exit 2 ;;
  esac
}

main "$@"
