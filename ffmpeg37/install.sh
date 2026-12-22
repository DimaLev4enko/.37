#!/bin/sh
# Ставить ffmpeg37 і 37enc/37dec/..., ярлик у меню і тип файлу .37 (подвійний клік відкриває вікно).
set -e
cd "$(dirname "$0")/.."
cargo install --path f37
cargo install --path ffmpeg37
D="${XDG_DATA_HOME:-$HOME/.local/share}"
mkdir -p "$D/applications" "$D/mime/packages"
cat > "$D/mime/packages/x-37.xml" <<'X'
<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-37">
    <comment>Медіа .37</comment>
    <magic priority="90"><match type="string" offset="0" value="\x25\x49\x33\x37\x0D\x0A\x1A\x0A"/></magic>
    <glob pattern="*.37" weight="80"/>
  </mime-type>
</mime-info>
X
cat > "$D/applications/ffmpeg37.desktop" <<X
[Desktop Entry]
Type=Application
Name=ffmpeg37
Comment=Відкриває відео, фото і звук та робить із них .37
Exec=$HOME/.cargo/bin/ffmpeg37 %f
Icon=applications-multimedia
Categories=AudioVideo;
MimeType=application/x-37;
X
update-mime-database "$D/mime"
update-desktop-database "$D/applications" 2>/dev/null || true
xdg-mime default ffmpeg37.desktop application/x-37
