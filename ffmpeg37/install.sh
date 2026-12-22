#!/bin/sh
# Ставить ffmpeg37 і 37enc/37dec/..., ярлик у меню і тип файлу .37 (подвійний клік відкриває вікно).
set -e
cd "$(dirname "$0")/.."
cargo install --path f37
cargo install --path ffmpeg37
D="${XDG_DATA_HOME:-$HOME/.local/share}"
sh ffmpeg37/desktop.sh "$D" "$HOME/.cargo/bin/ffmpeg37"
update-mime-database "$D/mime"
update-desktop-database "$D/applications" 2>/dev/null || true
xdg-mime default ffmpeg37.desktop application/x-37
