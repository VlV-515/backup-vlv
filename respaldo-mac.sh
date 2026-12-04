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
SEC_KEYS=(claude ssh gpg desktop brave pictures documents music sites home)
SEC_NOMS=(Claudio SSH GPG Desktop Brave Pictures Documents Music Sites home)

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
  esac
}

normaliza() { # alias -> clave canónica (falla si no existe)
  case "$1" in
    claude | claudio) echo claude ;;
    ssh) echo ssh ;;
    gpg | gnupg) echo gpg ;;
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

terminar_tar() { # terminar_tar <etiqueta>
  local et=$1 rc=0
  wait "$TAR_PID" || rc=$?
  wait "$AWK_PID" || true
  rm -f "$FIFO"
  ARCHIVO_PARCIAL=0
  TAR_AVISOS=0
  if [ "$rc" -ne 0 ]; then
    if [ ! -s "$ARCHIVO_ACTUAL" ] || grep -qiE 'write failed|no space|damaged|truncated|cannot write' "$TAR_ERR" 2>/dev/null; then
      fin
      error "tar falló en $et (código $rc):"
      head -5 "$TAR_ERR" >&2
      rm -f "$ARCHIVO_ACTUAL"
      exit 1
    fi
    TAR_AVISOS=1
    sed "s|^|[$et] |" "$TAR_ERR" >> "$ERR_LOG"
    echo "[$et] tar terminó con código $rc (archivo creado, con avisos)" >> "$ERR_LOG"
  fi
}

# iniciar_sesion: temporales, log de errores y manejo de Ctrl+C. Se llama al empezar cada subcomando.
iniciar_sesion() {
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
  ./respaldo-mac.sh lista
  ./respaldo-mac.sh ayuda

${NEG}Subcomandos:${NC}
  respaldar         Crea el respaldo (opciones abajo). Las banderas sueltas (--full, --solo)
                    sin subcomando también funcionan, como antes.
  lista, --lista    Muestra las secciones disponibles y qué incluye cada una
  ayuda, -h, --help Muestra esta ayuda

${NEG}Opciones de respaldar:${NC}
  (sin opciones)    Seccionado: un .tar.gz por sección dentro de ~/Downloads/${FECHA}/
                    Ej: Sites-${FECHA}.tar.gz, Claudio-${FECHA}.tar.gz, home-${FECHA}.tar.gz
  --full            Un solo ~/Downloads/${FECHA}.tar.gz: copia todo a una carpeta y la comprime
                    (la carpeta sin comprimir se conserva)
  --solo a,b        Respalda solo esas secciones (separadas por coma, sin espacios)

${NEG}Secciones:${NC}
  claude, ssh, gpg, desktop, brave, pictures, documents, music, sites, home
  (alias: claudio, gnupg, escritorio, imagenes, documentos, musica)
  brave respalda todo el perfil (extensiones, historial, contraseñas, cookies, pestañas,
  ajustes) sin las cachés regenerables. Brave debe estar cerrado (Cmd+Q): si está abierto, en
  el respaldo completo se omite con un aviso, y con --solo brave el script se detiene.
  home incluye .zshrc, .gitconfig, .zprofile, .zsh_history (historial de la consola),
  .oh-my-zsh/custom, .config y un Brewfile generado con Homebrew.
  Lo opcional que no exista (.gnupg, .vimrc, etc.) se omite sin avisar.

${NEG}Ejemplos:${NC}
  ./respaldo-mac.sh respaldar                       Todo, un archivo por sección
  ./respaldo-mac.sh respaldar --solo sites          Solo Sites
  ./respaldo-mac.sh respaldar --solo sites,ssh      Sites y llaves SSH
  ./respaldo-mac.sh respaldar --full                Todo en un solo archivo
  ./respaldo-mac.sh respaldar --full --solo sites   Un solo archivo, solo con Sites

${NEG}Notas:${NC}
  - Si corres el modo seccionado varias veces el mismo día, las secciones nuevas se suman
    a la misma carpeta. Si una sección ya existe ese día, el script se detiene sin tocar nada.
  - Los archivos de ssh, gpg, claude y home (.config guarda tokens como el de gh y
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
cmd_respaldar() {
  local MODO=seccionado SOLO_DADO=0 SOLO="" TOTF
  while [ $# -gt 0 ]; do
    case "$1" in
      --full) MODO=full ;;
      --solo)
        shift
        if [ $# -eq 0 ]; then error "--solo necesita una lista, ej: --solo sites,ssh"; exit 2; fi
        SOLO_DADO=1; SOLO=$1 ;;
      --solo=*) SOLO_DADO=1; SOLO=${1#--solo=} ;;
      --lista) mostrar_lista; exit 0 ;;
      -h | -help | --help | help) mostrar_ayuda; exit 0 ;;
      *) error "Opción desconocida: $1"; echo "Usa --help para ver las opciones." >&2; exit 2 ;;
    esac
    shift
  done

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
  LIBRE_KB=$(df -k "$DESTINO" | awk 'NR==2 {print $4}')
  printf '%sPor respaldar:%s %s%s%s · %sLibre en disco:%s %s%s%s\n' \
    "$GRIS" "$NC" "$CIAN" "$(fmt_tam "$TOTAL_KB")" "$NC" "$GRIS" "$NC" "$CIAN" "$(fmt_tam "$LIBRE_KB")" "$NC"
  if [ "$LIBRE_KB" -lt "$TOTAL_KB" ]; then
    error "Espacio insuficiente (peor caso: archivos incompresibles). Libera disco."
    exit 1
  fi
  if [ "$MODO" = full ] && [ "$LIBRE_KB" -lt $((TOTAL_KB * 2)) ]; then
    aviso "Puede no alcanzar para copia + archivo comprimido a la vez."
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
      lanzar_tar "$RAIZ/$nom.tar.gz" "$TMPD/stage" "${STAGE_ARGS[@]}"
      while kill -0 "$TAR_PID" 2>/dev/null; do
        h=$(cat "$PROG" 2>/dev/null || echo 0)
        h=${h:-0}
        construir_filas_sec "$s" "$h"
        barra $((HECHO_KB + h)) "$TOTAL_KB" "$INI" "${FILAS[@]}"
        sleep 1
      done
      terminar_tar "${SEL_NOM[$s]}"
      ARCH_KB[$s]=$(kb_de "$RAIZ/$nom.tar.gz")
      if [ "$TAR_AVISOS" -eq 1 ]; then SEC_ESTADO[$s]=4; else SEC_ESTADO[$s]=2; fi
      HECHO_KB=$((HECHO_KB + SEC_TAM[$s]))
      construir_filas_sec "$s" 0
      barra "$HECHO_KB" "$TOTAL_KB" "$INI" "${FILAS[@]}"
      ARCHIVOS_HECHOS+=("$RAIZ/$nom.tar.gz")
    done
    fin
  fi

  # --- Resumen ---
  local a LOG_FINAL
  printf '%s%s✔ Listo en %s.%s\n' "$VERDE" "$NEG" "$(fmt_t $(($(date +%s) - GLOBAL_INI)))" "$NC"
  for a in "${ARCHIVOS_HECHOS[@]}"; do
    printf '  %s%8s%s  %s\n' "$CIAN" "$(fmt_tam "$(kb_de "$a")")" "$NC" "$a"
  done
  if [ "$MODO" = full ]; then
    printf '%sCarpeta sin comprimir conservada en:%s %s\n' "$GRIS" "$NC" "$RAIZ"
  fi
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
# Despacho de subcomandos
# ============================================================================================
main() {
  local cmd=${1:-}
  case "$cmd" in
    respaldar) shift; cmd_respaldar "$@" ;;
    --full | --solo | --solo=*) cmd_respaldar "$@" ;; # compatibilidad: banderas sueltas = respaldar
    lista | --lista) mostrar_lista ;;
    "" | ayuda | help | -h | -help | --help) mostrar_ayuda ;;
    *) error "Subcomando desconocido: $cmd"; echo "Usa ./respaldo-mac.sh ayuda para ver las opciones." >&2; exit 2 ;;
  esac
}

main "$@"
