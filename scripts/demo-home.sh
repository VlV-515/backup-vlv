#!/usr/bin/env bash
# Fills a new folder with a fictional home and a fictional NAS next to it.
# Usage: demo-home.sh FOLDER [SCALE]. With scale 1 the home takes about 60 MB; with 20, about 1.2 GB.
set -euo pipefail

HOME_DIR="${1:?Usage: demo-home.sh FOLDER [SCALE]}"
SCALE="${2:-1}"
if [[ -e "$HOME_DIR" && -n "$(ls -A "$HOME_DIR")" ]]; then
  echo "$HOME_DIR is not empty. Choose a new folder." >&2
  exit 1
fi
mkdir -p "$HOME_DIR"
cd "$HOME_DIR"
HOME_DIR="$PWD"

# file PATH MB: noise, as photos and videos do not compress.
file() { mkdir -p "$(dirname "$1")"; head -c "$(($2 * SCALE * 1000000))" /dev/urandom > "$1"; }
text() { mkdir -p "$(dirname "$1")"; printf '%s\n' "${2:-demo}" > "$1"; }

text .claude/settings.json '{ "model": "demo" }'
text .claude/projects/orbit/notes.md
text .claude.json '{}'
file "Library/Application Support/Claude/conversations.db" 4
text .ssh/id_ed25519 "This is not a real key"
text .ssh/id_ed25519.pub "This is not a real key"
chmod 700 .ssh
chmod 600 .ssh/id_ed25519
text .tauri/demo.key "This is not a real key"
chmod 600 .tauri/demo.key
file Desktop/launch-poster.psd 3
BRAVE="Library/Application Support/BraveSoftware/Brave-Browser/Default"
file "$BRAVE/History" 2
file "$BRAVE/Cache/data" 5
file "Pictures/2026/Playa ñandú.jpg" 9
file Pictures/2026/mountain.jpg 7
file Documents/thesis.pdf 6
file "Documents/Cuentas 2026.numbers" 2
file Music/demo-song.wav 5
file Sites/orbit-notes/assets/video.mp4 12
file Sites/pixel-garden/public/map.bin 6
for number in $(seq 1 200); do text "Sites/pixel-garden/src/part-$number.ts" "export const part = $number;"; done
ln -s orbit-notes Sites/latest
text .zshrc 'export EDITOR=vim'
text .gitconfig '[user] name = Demo'
text .config/tool/config
text .demo-brew '#!/bin/sh
printf "brew \"git\"\nbrew \"node\"\n" > "${4#--file=}"'
chmod +x .demo-brew
mkdir -p .Trash

# The NAS is already chosen: the folder dialog of macOS cannot be answered by a script.
NAS="$(dirname "$HOME_DIR")/nas-demo/backups"
mkdir -p "$NAS"
NAS="$(cd "$NAS" && pwd -P)"
MOUNT="$(df "$NAS" | awk 'NR == 2 { print $NF }')"
text "Library/Application Support/BackupVLv/settings.json" \
  "{ \"destination\": { \"path\": \"$NAS\", \"mount\": \"$MOUNT\", \"kind\": \"network\", \"address\": null } }"
echo "Fictional home in $HOME_DIR"
