# Notes de développement

LabPanel est une app Tauri 2 (Rust, React, TypeScript). La version Swift (0.2.3) est archivée dans `swift/`
et sous le tag `swift-final`.

## Architecture

| Dossier | Rôle |
|---|---|
| `crates/labpanel-core/` | Logique sans interface (réglages, adresses, garde de 2 min…), testée |
| `src-tauri/src/web/` | Les pages des services : des `WKWebView` natives posées au-dessus de l'habillage |
| `src-tauri/src/` | Commandes Tauri, menus et raccourcis, réglages, mises à jour |
| `src/` | L'habillage React : barre des services, Plan, bascule ⌃⇥, côte à côte, réglages, écran d'erreur |

Les pages des services n'ont aucun pont vers l'app, hormis le script de connexion automatique dans son
monde JavaScript isolé. Les vues natives couvrent le HTML : pour le Plan et ⌃⇥, l'app photographie la
page puis la masque, et le dock est lui aussi une vue native (`web/dock.rs`).

Les réglages sont dans `~/Library/Application Support/io.github.aervorn.labpanel/`. Le trousseau et les
données WebKit sont ceux qu'utilisait la version Swift (même identifiant).

## Lancer

```sh
npm install
npm run tauri build -- --debug --bundles app
open "target/debug/bundle/macos/LabPanel.app"
```

Éviter `tauri dev` pour essayer les connexions : sans identifiant d'app, elles ne sont pas reprises.
Quitter d'abord la version installée, qui partage les mêmes données.

Tests : `cargo test -p labpanel-core` et `npm test`.

## Release

1. Augmenter la version dans `src-tauri/tauri.conf.json`, `package.json` et `src-tauri/Cargo.toml`
   (et `bundleVersion` dans `tauri.conf.json`).
2. Ajouter `### x.y.z` à l'historique des deux README.
3. `./scripts/make-dmg.sh` : DMG, archive signée, `latest.json` et notes dans `dist/`.
4. Publier la release GitHub avec les commandes affichées par le script.

Il faut `create-dmg`, les deux cibles Rust, Xcode 26 (icône), le certificat « Aervorn Code Signing » et la
clé `~/.tauri/flux-updater.key`. `appcast.xml` ne change plus après la 0.3.0, mais doit rester à la racine
pour les 0.2.x.

## À savoir

⌘R et les autres commandes de page visent la page de gauche en côte à côte.
