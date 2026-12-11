# Prototype Tauri 2 de LabPanel

Le code Swift (`LabPanel/`) ne bouge pas. Ce prototype sert à valider sur de vrais services les points
risqués avant de porter le reste.

## Architecture

| Dossier | Rôle |
|---|---|
| `crates/labpanel-core/` | Logique sans interface (réglages, adresses, garde de 2 min…), testée |
| `src-tauri/src/web/` | Les pages des services : des `WKWebView` natives posées au-dessus de l'habillage |
| `src-tauri/src/` | Commandes Tauri, menus et raccourcis, réglages |
| `src/` | L'habillage React : barre des services ou dock, Plan, bascule ⌃⇥, côte à côte, réglages, écran d'erreur |

Les pages des services n'ont aucun pont vers l'app, hormis le script de connexion automatique dans son
monde JavaScript isolé. Les vues natives couvrent le HTML : pour le Plan et ⌃⇥, l'app photographie la
page puis la masque, et le dock est lui aussi une vue native (`web/dock.rs`).

## Lancer

Quitter d'abord LabPanel 0.2.3 : le prototype utilise le même identifiant, donc les mêmes données WebKit.

```sh
npm install
npm run tauri build -- --debug --bundles app
open "target/debug/bundle/macos/LabPanel Proto.app"
```

Éviter `tauri dev` pour les essais : sans identifiant d'app, les connexions ne sont pas reprises.
En cas de plantage, lancer le binaire depuis le Terminal pour lire le message :

```sh
"target/debug/bundle/macos/LabPanel Proto.app/Contents/MacOS/LabPanel"
```

Au premier lancement, les services sont **importés** de la version Swift, qui n'est pas modifiée ; la version
Tauri les garde ensuite dans `~/Library/Application Support/io.github.aervorn.labpanel/services.json`.
Le trousseau et les données WebKit sont en revanche **partagés** : supprimer un service, son identifiant ou
ses cookies vaut aussi pour la 0.2.3. La signature étant locale, macOS demande l'accès au trousseau :
choisir « Autoriser ».

Tests : `cargo test -p labpanel-core` et `npm test`.

## À vérifier

- [ ] Les sessions déjà ouvertes dans la 0.2.3 sont reprises
- [ ] Certificats auto-signés (UniFi, DSM, Proxmox) et bouton « Faire confiance »
- [ ] Connexion automatique : Proxmox, DSM (deux étapes), Home Assistant
- [ ] Console noVNC de Proxmox (fenêtre surgissante), puis sa fermeture
- [ ] Passer d'un service à l'autre sans rechargement
- [ ] Menu Présentation : barre en icônes ou avec les noms (bouton « +N »), choix gardé après relance
- [ ] Bouton de rechargement (il tourne pendant le chargement), puis frappe directe dans la page
- [ ] ⇧⌘K : le Plan (grille, miniatures, filtre, flèches, Entrée, Échap)
- [ ] Glisser une carte : onglets et ⌘1–⌘9 suivent, et l'ordre reste après relance
- [ ] ⌃⇥ maintenu, répété, puis relâché ; ⌃⇥ bref
- [ ] ⌥-clic sur un onglet : côte à côte (Dockhand et NPM) ; ⇧⌘W pour refermer
- [ ] Le clavier revient bien dans la page après le Plan
- [ ] Un téléchargement et un envoi de fichier
- [ ] Redimensionnement et plein écran

- [ ] ⌘, : les services de la 0.2.3 sont là, avec leurs icônes
- [ ] Modifier un nom, une adresse, la visibilité : onglets, Plan et ⌘1–⌘9 suivent, et c'est gardé après relance
- [ ] Ajouter un service, puis le supprimer
- [ ] Icône : parcourir les officielles, symbole SF, image du Mac ; couleur
- [ ] Zoom, certificat auto-signé, effacement des cookies
- [ ] Enregistrer un identifiant, puis « Remplir l'identifiant » (⌥⌘L)
- [ ] « Assombrir la page en mode sombre » sur AdGuard Sync et NUT
- [ ] Bouton réglages à droite de la barre ; renommer un service sans perdre le champ
- [ ] Dock en bas (menu Présentation ou réglages) : posé sur la page, y compris une page ouverte après lui
- [ ] Dock : clic, ⌥-clic, infobulle, nom en haut au survol, icônes, pastilles, clair et sombre
- [ ] Dock masqué : il revient au bord bas (y compris au-dessus d'une page), repart, se montre au changement de service
- [ ] Dock : redimensionnement, plein écran, masqué par le Plan et les réglages
- [ ] Dock : les icônes grossissent sous le pointeur sans scintiller, le clic ouvre bien celle qu'on vise
- [ ] Apparence claire / sombre, pages comprises ; disponibilité désactivée
- [ ] ⌘K : le sélecteur s'ouvre depuis une page, ↑ ↓ Entrée, ⌥Entrée côte à côte, Échap rend le clavier à la page
- [ ] Sélecteur : sous-menu d'actions à droite (souris en diagonale, → ← au clavier), chaque action
- [ ] Raccourci du sélecteur : en choisir un autre, « Aucun », vérifier après relance
- [ ] Clic droit (et ⌃-clic) sur un onglet et sur une icône du dock : chaque action du menu
- [ ] Menu LabPanel › À propos : version, liens, Échap et clic à côté
- [ ] Réglages : un service sur deux colonnes, Général et Mises à jour sur une
- [ ] Langue (Général) : Automatique, Français, English ; interface et menus changent aussitôt, les fenêtres de macOS au lancement suivant
- [ ] Mémoire : « Décharger l'onglet » l'atténue, il se rouvre à la même page ; délai de 5 min en arrière-plan
- [ ] Pas de déchargement : service « jamais », console ouverte, téléchargement en cours
- [ ] Raccourcis du sélecteur et du Plan réglables (autre, aucun, rétablir ; pas deux fois le même)
- [ ] Mises à jour : menu, page dédiée ; sans release publiée, un message le dit (installation à tester à la release)
- [ ] En mode sombre, les logos qui ont une version claire l'utilisent (barre, dock, Plan, sélecteur)
- [ ] « Rétablir les services par défaut » demande confirmation (efface identifiants et cookies, partagés avec 0.2.3)
- [ ] ⌘= ⌘− ⌘0 (zoom gardé par service), ⇧⌘R sans le cache, ⇧⌘C copie l'adresse
- [ ] Fermer la fenêtre masque l'app, pages gardées ; l'icône du Dock la fait revenir
- [ ] Bascule depuis 0.2.3 : `./scripts/make-dmg.sh` puis `./scripts/test-transition.sh`

## Release

`./scripts/make-dmg.sh` fabrique le DMG, l'archive signée, `latest.json`, les notes et, pour la 0.3.0
seulement, `appcast.xml` (dernière mise à jour Sparkle). Il faut `create-dmg`, les deux cibles Rust,
Xcode 26 (icône), le certificat « Aervorn Code Signing », la clé `~/.tauri/flux-updater.key` et les outils
de Sparkle dans `build/spm` (sinon variable `SPARKLE_BIN`).

## Reste à faire

Nouvelles captures dans `docs/`, déplacer la version Swift dans `swift/` (tag `swift-final`), documentation
Trilium et page du site. ⌘R et les autres commandes de page visent la page de gauche en côte à côte.
