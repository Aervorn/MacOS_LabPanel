#!/bin/bash
#
# Fabrique les fichiers d'une release dans dist/ :
#   - LabPanel-<version>.dmg            installation à la main (et bascule depuis LabPanel 0.2.3) ;
#   - LabPanel-<version>.app.tar.gz     mise à jour intégrée (Tauri) ;
#   - latest.json                       annonce de la version, avec la signature de l'archive ;
#   - LabPanel-<version>-notes.md       notes de la release GitHub.
# Pour la version de bascule (0.3.0), réécrit aussi appcast.xml : c'est par lui que les LabPanel 0.2.3
# (Swift, Sparkle) passent à la version Tauri. Les versions suivantes n'y touchent plus.
#
# Prérequis : brew install create-dmg ; rustup target add aarch64-apple-darwin x86_64-apple-darwin
# Usage     : ./scripts/make-dmg.sh   (depuis n'importe où ; demande le mot de passe de la clé Tauri)
#
# Avant : augmente la version (src-tauri/tauri.conf.json : version et bundleVersion, package.json,
# src-tauri/Cargo.toml) et ajoute la section « ### <version> » à l'historique des deux README.

set -euo pipefail
cd "$(dirname "$0")/.."

IDENTITY="Aervorn Code Signing"
REPO="Aervorn/MacOS_LabPanel"
TRANSITION="0.3.0"
KEY="${LABPANEL_UPDATER_KEY:-$HOME/.tauri/flux-updater.key}"
# sign_update et generate_keys, livrés avec Sparkle (récupérés autrefois par le projet Xcode).
SPARKLE_BIN="${SPARKLE_BIN:-build/spm/artifacts/sparkle/Sparkle/bin}"
BUILD="build/release"
BUNDLE="target/universal-apple-darwin/release/bundle/macos"
APP="$BUNDLE/LabPanel.app"

step() { printf '\n\033[1;33m▸ %s\033[0m\n' "$1"; }
fail() { printf '\n\033[1;31m✗ %s\033[0m\n' "$1" >&2; exit 1; }
# Valeur d'un fichier JSON : json <fichier> <clé> [<clé>…]
json() { python3 -c 'import json,sys
v=json.load(open(sys.argv[1]))
for k in sys.argv[2:]: v=v[k]
print(v)' "$@"; }

step "Vérifications"
for tool in create-dmg npm cargo rustup python3; do
    command -v "$tool" >/dev/null || fail "$tool est introuvable."
done
for target in aarch64-apple-darwin x86_64-apple-darwin; do
    rustup target list --installed | grep -qx "$target" || fail "Cible Rust manquante : rustup target add $target"
done
security find-identity -p codesigning | grep -q "$IDENTITY" \
    || fail "Certificat « $IDENTITY » introuvable dans le trousseau."

CONF="src-tauri/tauri.conf.json"
VERSION=$(json "$CONF" version)
BUILD_NUMBER=$(json "$CONF" bundle macOS bundleVersion)
MIN_OS=$(json "$CONF" bundle macOS minimumSystemVersion)
[ "$(json package.json version)" = "$VERSION" ] || fail "package.json n'est pas en version $VERSION."
grep -qx "version = \"$VERSION\"" src-tauri/Cargo.toml || fail "src-tauri/Cargo.toml n'est pas en version $VERSION."
for readme in README.md README.fr.md; do
    grep -qx "### $VERSION" "$readme" || fail "Pas de section « ### $VERSION » dans l'historique de $readme."
done
echo "LabPanel $VERSION (build $BUILD_NUMBER)"

[ -f "$KEY" ] || fail "Clé de mise à jour Tauri introuvable : $KEY"
if [ -f "$KEY.pub" ]; then
    [ "$(tr -d '[:space:]' < "$KEY.pub")" = "$(json "$CONF" plugins updater pubkey)" ] \
        || fail "La clé $KEY ne correspond pas à la clé publique de $CONF."
fi

if [ "$VERSION" = "$TRANSITION" ]; then
    [ -x "$SPARKLE_BIN/sign_update" ] || fail "sign_update introuvable dans $SPARKLE_BIN (variable SPARKLE_BIN)."
    # La clé privée du trousseau doit correspondre à celle que les LabPanel 0.2.3 connaissent.
    APP_KEY=$(/usr/libexec/PlistBuddy -c "Print SUPublicEDKey" src-tauri/Info.plist)
    KEYCHAIN_KEY=$("$SPARKLE_BIN/generate_keys" -p 2>/dev/null) || fail "Aucune clé Sparkle dans le trousseau."
    [ "$APP_KEY" = "$KEYCHAIN_KEY" ] || fail "La clé Sparkle du trousseau ne correspond pas à SUPublicEDKey."
fi

if [ -z "${TAURI_SIGNING_PRIVATE_KEY_PASSWORD+x}" ]; then
    read -r -s -p "Mot de passe de la clé de mise à jour : " TAURI_SIGNING_PRIVATE_KEY_PASSWORD
    echo
fi
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD

step "Tests"
[ -d node_modules ] || npm ci
npm test
cargo test -p labpanel-core

step "Build universel signé"
rm -rf "$BUNDLE" "$BUILD"
mkdir -p "$BUILD" dist
# « < /dev/null » : sans cela, la compilation de l'icône (actool) peut planter.
TAURI_SIGNING_PRIVATE_KEY="$(cat "$KEY")" npm run tauri -- build \
    --target universal-apple-darwin --bundles app \
    --config src-tauri/tauri.release.conf.json < /dev/null

step "Vérification de l'app"
[ -d "$APP" ] || fail "LabPanel.app introuvable dans $BUNDLE."
plist() { /usr/libexec/PlistBuddy -c "Print $1" "$APP/Contents/Info.plist"; }
ARCHS=$(lipo -archs "$APP/Contents/MacOS/LabPanel")
[[ "$ARCHS" == *x86_64* && "$ARCHS" == *arm64* ]] || fail "L'app n'est pas universelle : $ARCHS"
[ "$(plist CFBundleIdentifier)" = "io.github.aervorn.labpanel" ] || fail "Identifiant d'app inattendu."
[ "$(plist CFBundleVersion)" = "$BUILD_NUMBER" ] || fail "Numéro de build inattendu : $(plist CFBundleVersion)"
plist SUPublicEDKey >/dev/null || fail "SUPublicEDKey manque : Sparkle refuserait la mise à jour."
[ -f "$APP/Contents/Resources/Assets.car" ] && plist CFBundleIconName >/dev/null \
    || fail "L'icône macOS 26 (AppIcon.icon) n'a pas été compilée : Xcode 26 est nécessaire."
codesign --verify --strict --deep "$APP" || fail "La signature de l'app est invalide."
REQUIREMENT=$(codesign -d -r- "$APP" 2>&1 | grep "designated" || true)
echo "$REQUIREMENT"
[[ "$REQUIREMENT" == *"certificate leaf"* ]] || fail "L'app n'est pas signée avec le certificat (signature ad-hoc)."
[[ "$(codesign -dv "$APP" 2>&1)" =~ flags=[^[:space:]]*runtime ]] || fail "La protection de l'app (hardenedRuntime) n'est pas active."
echo "Architectures : $ARCHS"

ARCHIVE="dist/LabPanel-$VERSION.app.tar.gz"
[ -f "$BUNDLE/LabPanel.app.tar.gz.sig" ] || fail "Archive de mise à jour non signée."
cp "$BUNDLE/LabPanel.app.tar.gz" "$ARCHIVE"
SIGNATURE=$(cat "$BUNDLE/LabPanel.app.tar.gz.sig")

step "Création du DMG"
BACKGROUND="$BUILD/background.tiff"
STAGE="$BUILD/dmg"
tiffutil -cathidpicheck Design/dmg/background.png Design/dmg/background@2x.png -out "$BACKGROUND"
mkdir -p "$STAGE"
ditto "$APP" "$STAGE/LabPanel.app"
DMG="dist/LabPanel-$VERSION.dmg"
rm -f "$DMG"

VOLICON=()
ICNS=$(find "$APP/Contents/Resources" -maxdepth 1 -name '*.icns' | head -n 1)
[ -n "$ICNS" ] && VOLICON=(--volicon "$ICNS")

# Fenêtre de 660 × 400 points de contenu (la hauteur inclut la barre de titre).
# Les positions des icônes correspondent à la flèche dessinée dans le fond.
create-dmg \
    --volname "LabPanel $VERSION" \
    ${VOLICON[@]+"${VOLICON[@]}"} \
    --background "$BACKGROUND" \
    --window-pos 200 120 \
    --window-size 660 428 \
    --icon-size 128 \
    --text-size 13 \
    --icon "LabPanel.app" 180 200 \
    --hide-extension "LabPanel.app" \
    --app-drop-link 480 200 \
    "$DMG" "$STAGE"
codesign --sign "$IDENTITY" "$DMG"
codesign --verify "$DMG"
SHA=$(shasum -a 256 "$DMG" | cut -d' ' -f1)

step "Notes de version"
# Section « ### <version> » de l'historique d'un README
changes() { awk -v v="### $VERSION" '$0 == v {on=1; next} on && /^##/ {exit} on' "$1"; }
NOTES="dist/LabPanel-$VERSION-notes.md"
cat > "$NOTES" <<NOTES_EOF
## What's new

$(changes README.md)

## Installation

Download \`LabPanel-$VERSION.dmg\` below, open it and drag **LabPanel** onto **Applications**.

> [!WARNING]
> LabPanel isn't notarized by Apple: the first time, macOS blocks it. Open **System Settings › Privacy & Security** and click **Open Anyway** next to the message about LabPanel. Details in the [README](https://github.com/$REPO#-installation).

**SHA-256:** \`$SHA\`
NOTES_EOF

step "latest.json"
VERSION="$VERSION" SIGNATURE="$SIGNATURE" \
URL="https://github.com/$REPO/releases/download/v$VERSION/LabPanel-$VERSION.app.tar.gz" \
NOTES_EN="$(changes README.md)" NOTES_FR="$(changes README.fr.md)" python3 - > dist/latest.json <<'PY'
import datetime, json, os, re
def plain(text):  # jusqu'à la 0.3.3, l'app affiche du texte simple
    text = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", text.strip())
    return text.replace("**", "").replace("`", "")
entry = {"signature": os.environ["SIGNATURE"], "url": os.environ["URL"]}
print(json.dumps({
    "version": os.environ["VERSION"],
    "notes": plain(os.environ["NOTES_EN"]),
    "notes_fr": plain(os.environ["NOTES_FR"]),
    # Format commun aux apps Aervorn, lu par les versions après la 0.3.3 (`notesFor` d'`aervorn-ui`).
    "notes_md": f"<!-- lang:en -->\n{os.environ['NOTES_EN'].strip()}\n<!-- lang:fr -->\n{os.environ['NOTES_FR'].strip()}\n",
    "pub_date": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    # Une seule archive universelle pour les deux processeurs.
    "platforms": {"darwin-aarch64": entry, "darwin-x86_64": entry},
}, ensure_ascii=False, indent=2))
PY

if [ "$VERSION" = "$TRANSITION" ]; then
    step "Bascule depuis Sparkle (appcast.xml)"
    ED_ATTRS=$("$SPARKLE_BIN/sign_update" "$DMG")
    [[ "$ED_ATTRS" == *edSignature* ]] || fail "Signature Sparkle impossible : $ED_ATTRS"
    PUB_DATE=$(LC_ALL=C date -u "+%a, %d %b %Y %H:%M:%S +0000")
    changelog_html() {
        changes "$1" | awk '/^- / {sub(/^- /, ""); print}' \
            | sed -E 's/&/\&amp;/g; s/</\&lt;/g; s/>/\&gt;/g; s/\*\*([^*]+)\*\*/<b>\1<\/b>/g; s/`([^`]+)`/<code>\1<\/code>/g; s/\[([^]]+)\]\(([^)]+)\)/<a href="\2">\1<\/a>/g; s/^(.*)$/<li>\1<\/li>/'
    }
    cat > appcast.xml <<APPCAST_EOF
<?xml version="1.0" encoding="utf-8"?>
<rss version="2.0" xmlns:sparkle="http://www.andymatuschak.org/xml-namespaces/sparkle">
  <channel>
    <title>LabPanel</title>
    <link>https://github.com/$REPO</link>
    <item>
      <title>LabPanel $VERSION</title>
      <pubDate>$PUB_DATE</pubDate>
      <sparkle:version>$BUILD_NUMBER</sparkle:version>
      <sparkle:shortVersionString>$VERSION</sparkle:shortVersionString>
      <sparkle:minimumSystemVersion>$MIN_OS</sparkle:minimumSystemVersion>
      <description><![CDATA[<ul>$(changelog_html README.md)</ul>]]></description>
      <description xml:lang="fr"><![CDATA[<ul>$(changelog_html README.fr.md)</ul>]]></description>
      <enclosure url="https://github.com/$REPO/releases/download/v$VERSION/LabPanel-$VERSION.dmg" type="application/octet-stream" $ED_ATTRS />
    </item>
  </channel>
</rss>
APPCAST_EOF
    xmllint --noout appcast.xml || fail "appcast.xml est mal formé."
fi

step "Terminé"
ls -1 dist/*"$VERSION"* dist/latest.json
echo "SHA-256 : $SHA"
echo
if [ "$VERSION" = "$TRANSITION" ]; then
    echo "Avant de publier : essaie la bascule avec ./scripts/test-transition.sh"
fi
echo "Pour publier, dans cet ordre :"
echo "  1. git push   (le code de la version)"
echo "  2. gh release create v$VERSION \"$DMG\" \"$ARCHIVE\" dist/latest.json --title \"LabPanel $VERSION\" --notes-file \"$NOTES\""
if [ "$VERSION" = "$TRANSITION" ]; then
    echo "  3. git add appcast.xml && git commit -m \"Appcast $VERSION\" && git push"
fi
