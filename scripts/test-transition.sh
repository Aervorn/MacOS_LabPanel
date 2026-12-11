#!/bin/bash
#
# Essaie sur ce Mac la bascule LabPanel 0.2.3 (Swift) → version Tauri, sans rien publier :
# l'app 0.2.3 installée est pointée vers un appcast servi par ce Mac.
#
# Avant : ./scripts/make-dmg.sh, et LabPanel 0.2.3 dans /Applications.
# Après l'essai, /Applications contient la nouvelle version ; pour revenir, réinstalle le DMG 0.2.3.

set -euo pipefail
cd "$(dirname "$0")/.."

REPO="Aervorn/MacOS_LabPanel"
ID="io.github.aervorn.labpanel"
APP="/Applications/LabPanel.app"
DATA="$HOME/Library/Application Support/$ID"
PORT=8765

fail() { printf '\n\033[1;31m✗ %s\033[0m\n' "$1" >&2; exit 1; }
installed() { /usr/libexec/PlistBuddy -c "Print CFBundleShortVersionString" "$APP/Contents/Info.plist"; }

VERSION=$(sed -n 's/.*<sparkle:shortVersionString>\(.*\)<\/sparkle:shortVersionString>.*/\1/p' appcast.xml)
DMG="dist/LabPanel-$VERSION.dmg"
[ -f "$DMG" ] || fail "$DMG introuvable : lance d'abord ./scripts/make-dmg.sh"
[ -d "$APP" ] || fail "Installe LabPanel 0.2.3 dans /Applications."
[ "$(installed)" = "0.2.3" ] || fail "/Applications contient la version $(installed) : réinstalle la 0.2.3."
pgrep -x LabPanel >/dev/null && fail "Quitte d'abord LabPanel (et la version de développement)."

SERVED=$(mktemp -d)
cp "$DMG" "$SERVED/"
sed "s#https://github.com/$REPO/releases/download/v$VERSION/#http://127.0.0.1:$PORT/#" appcast.xml > "$SERVED/appcast.xml"
grep -q "http://127.0.0.1:$PORT/LabPanel-$VERSION.dmg" "$SERVED/appcast.xml" || fail "appcast.xml inattendu."

python3 -m http.server "$PORT" --bind 127.0.0.1 --directory "$SERVED" > "$SERVED/server.log" 2>&1 &
SERVER=$!
cleanup() {
    kill "$SERVER" 2>/dev/null || true
    wait "$SERVER" 2>/dev/null || true   # évite le message « Terminated »
    defaults delete "$ID" SUFeedURL 2>/dev/null || true
    rm -rf "$SERVED"
}
trap cleanup EXIT
sleep 1
kill -0 "$SERVER" 2>/dev/null || fail "Impossible de servir sur le port $PORT."

# Comme chez un utilisateur : la nouvelle version reprendra les réglages de la 0.2.3, et non ceux
# des essais de développement. Les fichiers sont mis de côté, pas effacés.
STAMP=$(date +%Y%m%d-%H%M%S)
for file in services.json order.json appearance availability bar dockhide dockdelay unload updates shortcut planshortcut; do
    if [ -f "$DATA/$file" ]; then
        mv "$DATA/$file" "$DATA/$file.avant-essai-$STAMP"
        echo "Mis de côté : $DATA/$file.avant-essai-$STAMP"
    fi
done

defaults write "$ID" SUFeedURL "http://127.0.0.1:$PORT/appcast.xml"
open "$APP"
echo
echo "Dans LabPanel 0.2.3 : menu LabPanel › Rechercher les mises à jour…, puis installe $VERSION."
read -r -p "Quand la nouvelle version s'est relancée, appuie sur Entrée ici. "

if ! grep -q "appcast.xml" "$SERVED/server.log"; then
    echo "L'app n'a pas demandé l'appcast local."
fi
if [ "$(installed)" = "$VERSION" ]; then
    printf '\033[1;32m✓ Bascule réussie : %s est installée.\033[0m\n' "$VERSION"
    echo "Vérifie tes services, une connexion automatique et les sessions ouvertes."
else
    fail "La version installée est toujours $(installed)."
fi
