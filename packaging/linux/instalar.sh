#!/bin/sh
# Instala Tepuen-D para tu usuario, sin sudo. Con --quitar la desinstala.
set -eu

id=io.github.fruzciant.tepuen-d
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
data=${XDG_DATA_HOME:-$HOME/.local/share}
bin=$HOME/.local/bin/tepuen-d
entry=$data/applications/$id.desktop
icon=$data/icons/hicolor/scalable/apps/$id.svg

if [ "${1:-}" = --quitar ]; then
    rm -f "$bin" "$entry" "$icon"
    echo "Tepuen-D se ha desinstalado."
else
    mkdir -p "$(dirname "$bin")" "$(dirname "$entry")" "$(dirname "$icon")"
    # Reemplaza el archivo en vez de escribir encima, por si la aplicación está abierta.
    # Hasta la 1.0.2 se llamaba Puentes: quita esa copia para no dejar dos en el menú.
    old=io.github.fruzciant.puentes
    rm -f "$HOME/.local/bin/puentes" "$data/applications/$old.desktop" \
        "$data/icons/hicolor/scalable/apps/$old.svg"
    cp "$here/tepuen-d" "$bin.nuevo"
    chmod 755 "$bin.nuevo"
    mv -f "$bin.nuevo" "$bin"
    cp "$here/$id.svg" "$icon"
    sed "s|^Exec=.*|Exec=\"$bin\"|" "$here/$id.desktop" > "$entry"
    echo "Tepuen-D ya está en el menú de aplicaciones."
fi

if command -v update-desktop-database > /dev/null; then
    update-desktop-database -q "$data/applications" || true
fi
if command -v gtk-update-icon-cache > /dev/null; then
    gtk-update-icon-cache -qtf "$data/icons/hicolor" || true
fi
