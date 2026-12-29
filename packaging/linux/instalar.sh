#!/bin/sh
# Instala Puentes para tu usuario, sin sudo. Con --quitar la desinstala.
set -eu

id=io.github.fruzciant.puentes
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
data=${XDG_DATA_HOME:-$HOME/.local/share}
bin=$HOME/.local/bin/puentes
entry=$data/applications/$id.desktop
icon=$data/icons/hicolor/scalable/apps/$id.svg

if [ "${1:-}" = --quitar ]; then
    rm -f "$bin" "$entry" "$icon"
    echo "Puentes se ha desinstalado."
else
    mkdir -p "$(dirname "$bin")" "$(dirname "$entry")" "$(dirname "$icon")"
    # Reemplaza el archivo en vez de escribir encima, por si la aplicación está abierta.
    cp "$here/puentes" "$bin.nuevo"
    chmod 755 "$bin.nuevo"
    mv -f "$bin.nuevo" "$bin"
    cp "$here/$id.svg" "$icon"
    sed "s|^Exec=.*|Exec=\"$bin\"|" "$here/$id.desktop" > "$entry"
    echo "Puentes ya está en el menú de aplicaciones."
fi

if command -v update-desktop-database > /dev/null; then
    update-desktop-database -q "$data/applications" || true
fi
if command -v gtk-update-icon-cache > /dev/null; then
    gtk-update-icon-cache -qtf "$data/icons/hicolor" || true
fi
