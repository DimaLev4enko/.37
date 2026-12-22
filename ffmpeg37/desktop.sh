#!/bin/sh
# desktop.sh ТЕКА_SHARE КОМАНДА: ярлик у меню і опис типу .37
set -e
D="$1"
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
Exec=$2 %f
Icon=applications-multimedia
Categories=AudioVideo;
MimeType=application/x-37;
X
