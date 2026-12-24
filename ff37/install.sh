#!/bin/sh
# Ставить ff37 і 37enc/37dec/..., ярлик у меню і тип файлу .37 (подвійний клік відкриває вікно).
set -e
cd "$(dirname "$0")/.."
cargo install --path f37
cargo install --path ff37
# До 24.12.2026 програма звалась ffmpeg37: стара команда лишається посиланням.
B="${CARGO_HOME:-$HOME/.cargo}/bin"
[ -L "$B/ffmpeg37" ] || cargo uninstall ffmpeg37 2>/dev/null || true
ln -sf ff37 "$B/ffmpeg37"
D="${XDG_DATA_HOME:-$HOME/.local/share}"
sh ff37/desktop.sh "$D" "$B/ff37"
rm -f "$D/applications/ffmpeg37.desktop"
update-mime-database "$D/mime"
update-desktop-database "$D/applications" 2>/dev/null || true
xdg-mime default ff37.desktop application/x-37
