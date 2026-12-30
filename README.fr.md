<p align="center">
  <img src="Design/LabPanel-icon.png" width="128" alt="Icône de LabPanel" />
</p>

<h1 align="center">LabPanel</h1>

<p align="center">
  <a href="https://github.com/Aervorn/MacOS_LabPanel/releases/latest"><img src="https://img.shields.io/github/v/release/Aervorn/MacOS_LabPanel?label=version&color=2563EB" alt="Dernière version" /></a>
  <img src="https://img.shields.io/badge/macOS-26%2B-1C1B33?logo=apple&logoColor=white" alt="macOS 26+" />
  <img src="https://img.shields.io/badge/Apple%20Silicon%20%26%20Intel-universelle-06B6D4" alt="App universelle" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-2DD4BF" alt="Licence MIT" /></a>
</p>

<p align="center">
  <a href="README.md">🇬🇧 English</a> · 🇫🇷 Français
</p>

---

LabPanel réunit les interfaces web de ton **homelab** dans une seule fenêtre macOS native, un onglet par service : UniFi, Synology DSM, Proxmox, Dockhand, AdGuard Home, Nginx Proxy Manager, NUT, Home Assistant, Zigbee2MQTT… ou n'importe quelle autre adresse.

Chaque page reste ouverte quand tu changes d'onglet, garde sa propre connexion, et une pastille sur chaque onglet indique d'un coup d'œil si le service répond. L'interface est en français et en anglais (elle suit la langue de ton Mac), en mode clair ou sombre.

> [!NOTE]
> **Conçue avec l'aide de l'IA.** LabPanel est un projet personnel réalisé avec [Claude](https://claude.ai), l'assistant IA d'Anthropic : mes compétences seules n'auraient pas suffi à la coder entièrement moi-même. J'ai décidé de ce que l'app devait faire, fait les choix de conception et testé chaque version sur mon propre homelab ; Claude a écrit une grande partie du code. Autant le dire franchement.

## 📸 Captures d'écran

<p align="center">
  <img src="docs/home_fr.png" width="49%" alt="Barre d’onglets" />
  <img src="docs/plan_fr.png" width="49%" alt="Le Plan (⇧⌘K)" />
</p>
<p align="center">
  <img src="docs/dock_fr.png" width="49%" alt="Dock flottant" />
  <img src="docs/switcher_fr.png" width="49%" alt="Sélecteur rapide (⌘K)" />
</p>
<p align="center">
  <img src="docs/settings_fr.png" width="49%" alt="Réglages" />
</p>

## ✨ Fonctionnalités

### 🗂️ Passer d'un service à l'autre

Trois styles au choix dans **Réglages › Général** :

- **Icônes** : des onglets en haut, seul l'onglet ouvert affiche son nom. **Noms** : chaque onglet affiche le sien. Les onglets qui ne tiennent pas vont dans un menu.
- **Dock en bas** : un dock flottant en verre, aux icônes qui grossissent sous le pointeur comme le Dock de macOS, avec un trait sous le service affiché. Il se masque tout seul et apparaît quand le pointeur touche le bas de la fenêtre (le délai se règle), ou reste affiché par-dessus le bas de la page.

Et avec tous :

- **Sélecteur rapide (⌘K)** : tape quelques lettres (`prox`, `ha` pour Home Assistant, un bout d'adresse), Entrée, et tu y es. Un menu à côté propose les actions courantes du service en surbrillance.
- **Le Plan (⇧⌘K)** : tous les services d'un coup, avec la miniature des pages déjà ouvertes. Tape pour filtrer, glisse pour ranger les onglets.
- **Côte à côte** : ⌥-clic sur un onglet pour afficher un second service à côté du premier (⇧⌘W le ferme).
- **⌘1 … ⌘9** pour aller à un onglet, **⌃⇥ / ⌃⇧⇥** pour basculer entre les services récents.
- Clic droit sur un onglet : ouvrir à côté, recharger, revenir à l'accueil du service, remplir l'identifiant, décharger, ouvrir dans le navigateur, copier l'adresse, modifier, masquer.
- **Icônes officielles** pour chaque service, issues de [Dashboard Icons](https://dashboardicons.com) (la collection utilisée par Homarr et Homepage), avec leur variante claire en mode sombre. Ou n'importe quel SF Symbol, ou ta propre image.

### 🌐 Des pages qui restent ouvertes

- Changer d'onglet **ne recharge rien** : tu retrouves Proxmox, Home Assistant ou DSM là où tu les avais laissés. Fermer la fenêtre masque seulement l'app : clique sur son icône du Dock, elles sont toujours là.
- **Cookies séparés par service** : les cookies ignorent le port ; sans cette séparation, deux services du même NAS (DSM sur `:5001`, Dockhand sur `:3000`) se déconnecteraient l'un l'autre. Les connexions sont gardées d'un lancement à l'autre.
- Les **fenêtres surgissantes** (console noVNC de Proxmox, visionneuses de DSM…) s'ouvrent dans leur propre fenêtre, avec la même connexion.
- Les **téléchargements** (sauvegardes de Home Assistant, fichiers de DSM…) vont dans ton dossier Téléchargements ; l'**envoi de fichiers**, les dialogues JavaScript et les mots de passe HTTP (Basic/Digest) fonctionnent comme dans un navigateur.
- Précédent / Suivant / Recharger, **zoom par service** par pas de 5 % (⌘= ⌘− ⌘0), ⌘-clic sur un lien pour l'ouvrir dans ton navigateur, et l'Inspecteur web (clic droit › Inspecter l'élément).
- Le mode clair ou sombre est transmis aux pages qui le gèrent (Home Assistant, AdGuard, Zigbee2MQTT…).

### 💤 Onglets inactifs déchargés

Comme Safari ou Chrome, LabPanel peut décharger les onglets que tu n'as pas regardés depuis un moment (5, 15, 30 minutes ou une heure, ou jamais) pour libérer leur mémoire. Un onglet déchargé apparaît atténué et se rouvre **à la même page** quand tu y reviens ; les cookies restent, donc tu restes connecté tant que le service n'a pas expiré ta session. Si le Mac manque de mémoire, les onglets en arrière-plan sont déchargés aussitôt.

Chaque service peut en être exempté : **Proxmox l'est d'office**, parce qu'il ferme ta session deux heures après la fermeture de sa page.

### 🔐 Certificats auto-signés

Les consoles de Proxmox, DSM et UniFi arrivent avec un certificat auto-signé. LabPanel l'accepte **pour l'hôte du service seulement** : d'office pour ces trois-là, au choix pour les autres. Il retient ce certificat à la première connexion et n'accepte ensuite que lui : s'il change, LabPanel montre les deux empreintes et te demande ton accord. Si une page est bloquée par son certificat, l'écran d'erreur propose un bouton **Faire confiance**.

### 🔑 Connexion automatique

Pour les services qui te déconnectent souvent (Proxmox…), LabPanel peut remplir le formulaire de connexion avec un identifiant et un mot de passe rangés dans le **trousseau de ton Mac**, et le valider si tu veux. Il gère les formulaires construits après le chargement (Proxmox), les connexions en deux étapes (DSM) et les formulaires dans le shadow DOM (Home Assistant).

- Le script de remplissage tourne dans un monde JavaScript isolé, invisible pour la page, et l'app ne donne l'identifiant qu'aux pages de l'adresse du service : même protocole, même hôte et même port. Deux services d'une même machine ne reçoivent donc jamais les identifiants l'un de l'autre.
- LabPanel ne remplit tout seul qu'à la connexion : un mot de passe demandé dans les réglages d'un service (une intégration de Home Assistant, un registre dans Dockhand…) n'est pas touché.
- Si la connexion échoue, le formulaire n'est pas revalidé avant deux minutes : un mauvais mot de passe ne peut pas bloquer ton compte.
- **Remplir l'identifiant** (⌥⌘L, ou clic droit sur un onglet) remplit la page affichée à tout moment.
- Le mot de passe n'est lu dans le trousseau que lorsqu'un formulaire de connexion apparaît. Avec un build de développement (compilé sur ton Mac), macOS redemande l'accès au trousseau après chaque compilation, parce que la signature change : clique sur **Toujours autoriser**.

### 🟢 Disponibilité

Chaque minute (toutes les 15 secondes pour un service en panne, et quand tu reviens sur l'app), LabPanel vérifie que chaque service répond : pastille **verte** s'il répond, **orange** si son certificat n'est pas accepté, **rouge** si rien ne répond. L'infobulle donne le temps de réponse. Désactivable dans les Réglages.

### ⚙️ Réglages

- Les neuf services de départ, et autant de **services personnalisés** que tu veux. Masque un onglet sans le supprimer, ou rétablis les services par défaut.
- Nom, adresse, **couleur** et **icône** de chaque service : icône officielle (avec une recherche parmi les 3 000+ icônes de Dashboard Icons), [SF Symbol](https://developer.apple.com/sf-symbols/) ou image de ton Mac.
- **Effacer les cookies et les données** d'un service (te déconnecte de celui-ci seulement ; l'identifiant enregistré est gardé).
- **Apparence** : celle du système, claire ou sombre.
- **Langue** : celle du système, français ou anglais, appliquée tout de suite.
- **Raccourcis** du sélecteur rapide et du Plan : n'importe quelle lettre avec ⌘ ou ⌃, ou aucun.

## 🧩 Compatibilité

**macOS 26 (Tahoe) ou plus récent**, sur Mac Apple Silicon et Intel.

Toute interface web joignable depuis ton Mac convient : réseau local, VPN (Headscale/Tailscale, WireGuard, UniFi Teleport…) ou reverse proxy.

## ⚙️ Premiers pas

1. Au premier lancement, les Réglages s'ouvrent : choisis un service et saisis son adresse comme tu la taperais dans un navigateur (`pve.local:8006`, `192.168.1.1`, `https://ha.exemple.fr`). Sans schéma, `https://` est ajouté pour UniFi, DSM, Proxmox et les ports HTTPS habituels (443, 5001, 8006, 8443, 9443), `http://` sinon.
2. Seuls les services qui ont une adresse ont un onglet. Connecte-toi comme d'habitude : LabPanel s'en souvient.
3. **Réglages (⌘,) › Services** pour masquer ceux dont tu ne te sers pas ou ajouter les tiens ; range les onglets dans le Plan.

## ⌨️ Raccourcis clavier

| Raccourci | Action |
|---|---|
| ⌘K | Sélecteur rapide (modifiable dans Réglages › Général) |
| ⇧⌘K | Le Plan (modifiable dans Réglages › Général) |
| ⌘1 … ⌘9 | Aller à l'onglet 1 … 9 |
| ⌃⇥ / ⌃⇧⇥ | Basculer entre les services récents |
| ⇧⌘W | Fermer la vue côte à côte |
| ⌘W / ⌘M | Fermer la fenêtre (les pages restent ouvertes) / la placer dans le Dock |
| ⌘R / ⇧⌘R | Recharger / recharger sans le cache |
| ⇧⌘H | Revenir à l'accueil du service |
| ⌥⌘L | Remplir l'identifiant |
| ⌘[ / ⌘] | Page précédente / suivante |
| ⌘= / ⌘− / ⌘0 | Agrandir / réduire / taille réelle |
| ⌥⌘O | Ouvrir dans le navigateur par défaut |
| ⇧⌘C | Copier l'adresse de la page |
| ⌘, | Réglages |

## 🔐 Autorisations nécessaires

| Autorisation | Pourquoi | Quand |
|---|---|---|
| **Réseau local** | Joindre les services de ton réseau. | Au premier lancement : clique sur **Autoriser**. Si tu as refusé, réactive-la dans **Réglages Système › Confidentialité et sécurité › Réseau local**. |

## 🔒 Confidentialité

LabPanel ne collecte et n'envoie rien sur toi : ni compte, ni statistiques, ni pistage. Les seules requêtes réseau sont :

- les pages de tes services, aux adresses que tu as saisies ;
- la vérification de disponibilité (un `GET` par minute vers chaque service affiché, dont le contenu n'est pas lu) ;
- les icônes officielles et leur liste, depuis `cdn.jsdelivr.net` (Dashboard Icons), puis gardées dans le cache de l'app ;
- la recherche de mise à jour (la dernière version de ce dépôt GitHub, à chaque lancement puis toutes les 24 heures) et le téléchargement d'une mise à jour que tu acceptes.

Les cookies et données des sites sont rangés par WebKit dans ta bibliothèque utilisateur, séparément pour chaque service. Les mots de passe saisis dans les pages sont gérés par les pages elles-mêmes ; les mots de passe HTTP restent en mémoire, pour la session seulement. Les identifiants enregistrés pour la connexion automatique sont rangés dans le trousseau macOS (« LabPanel – <service> » dans Trousseaux d'accès), jamais dans les réglages de LabPanel.

## 📥 Installation

1. Télécharge `LabPanel-x.y.z.dmg` depuis la [dernière version](https://github.com/Aervorn/MacOS_LabPanel/releases/latest).
2. Ouvre-le et glisse **LabPanel** sur le dossier **Applications**.
3. Lance LabPanel depuis ton dossier Applications.

> [!WARNING]
> **LabPanel n'est pas notarisée par Apple.** Elle est signée avec le certificat de son auteur, pas avec un compte Apple Developer payant : macOS la bloque donc à la première ouverture. C'est normal, il suffit de l'autoriser une fois :
>
> 1. Ouvre LabPanel : macOS indique qu'il ne peut pas la vérifier. Clique sur **Terminé**.
> 2. Ouvre **Réglages Système › Confidentialité et sécurité** et descends jusqu'à la section **Sécurité**.
> 3. À côté du message concernant LabPanel, clique sur **Ouvrir quand même**, puis confirme avec ton mot de passe.
>
> Si tu préfères le Terminal : `xattr -dr com.apple.quarantine /Applications/LabPanel.app`
>
> Tu peux vérifier que le téléchargement est authentique en comparant son empreinte SHA-256 (`shasum -a 256 LabPanel-x.y.z.dmg`) avec celle des notes de version.

## 🔄 Mises à jour

LabPanel cherche une nouvelle version à chaque lancement, puis toutes les 24 heures (ou quand tu choisis **LabPanel › Rechercher les mises à jour…**). La barre du haut affiche la version installée, avec une pastille verte si elle est à jour ; une pastille rouge et **Mise à jour** suivi d'un numéro signalent une nouvelle version : clique pour voir ses notes et l'installer. Rien ne s'installe sans ton accord. Les mises à jour sont signées, et LabPanel refuse tout fichier qui n'a pas été signé par son auteur. La recherche automatique se désactive dans **Réglages › Mises à jour**. Tes services et tes connexions sont conservés.

Depuis une 0.2.x : ta version actuelle propose la 0.3.0 comme n'importe quelle mise à jour, et tes services, connexions, identifiants enregistrés et réglages généraux sont repris.

## 📝 Historique

### 0.3.5
- **Connexion automatique** : un identifiant n'est donné qu'à l'adresse exacte de son service (protocole, hôte et port). Avant, deux services d'une même machine pouvaient recevoir les identifiants l'un de l'autre. Si un service n'est plus rempli, vérifie que son adresse dans les Réglages est bien celle de sa page de connexion.
- **Certificats auto-signés** : LabPanel retient le certificat d'un service à la première connexion. S'il change, il montre les deux empreintes et te demande ton accord avant de l'accepter.
- **Mises à jour** : même fonctionnement et mêmes messages que dans les autres apps, avec une recherche à chaque lancement, puis toutes les 24 heures, même fenêtre fermée. À partir de la prochaine mise à jour, LabPanel reviendra au premier plan après l'installation.
- Une mise à jour ne fait plus perdre une adresse ou un identifiant pas encore enregistrés dans les Réglages, ni un téléchargement en cours : LabPanel te prévient, et **Relancer LabPanel** reste proposé.
- Les messages s'affichent en bas de la fenêtre, plus lisibles, y compris par-dessus les pages.
- Une page qui plante sans arrêt n'est plus rechargée sans fin : après trois essais en cinq minutes, une erreur s'affiche.
- L'app est mieux protégée : macOS empêche un autre programme d'y injecter du code ou de lire sa mémoire.

### 0.3.4
- **Indicateur de version** dans la barre du haut : pastille verte si LabPanel est à jour, pastille rouge et **Mise à jour** quand une nouvelle version est disponible. Clique dessus pour lancer une recherche ou voir la mise à jour.
- Nouvelle **fenêtre de mise à jour** avec les nouveautés, comme dans les autres apps. Elle ne s'ouvre qu'à ta demande.
- L'avancement du téléchargement s'affiche dans la barre du haut, et la mise à jour reste proposée si l'installation échoue.
- Avec les onglets en **Noms**, un onglet ne passe plus dans le menu « +N » alors qu'il a la place de s'afficher.

### 0.3.3
- La **connexion automatique** ne remplit plus qu'à la connexion, pour tous les services : un mot de passe demandé dans leurs réglages (par exemple le compte d'une intégration dans Home Assistant) n'est plus touché.
- **Système** remplace « Automatique » pour l'apparence et la langue, comme dans les autres apps.
- Nouveau menu **Fenêtre** : ⌘W ferme la fenêtre, y compris les fenêtres surgissantes comme la console de Proxmox, et ⌘M la place dans le Dock.
- Enregistrer un premier identifiant active le mode **Remplir**, et un changement de mode s'applique sans recharger la page.
- Supprimer un identifiant enregistré demande confirmation.
- Les messages d'erreur s'affichent aussi dans les Réglages, disparaissent après quelques secondes et sont traduits.
- Supprimer un service ou rétablir les services par défaut fonctionne même si le trousseau refuse l'accès.
- Une mise à jour trouvée reste proposée si la recherche suivante échoue.
- Les réglages sont enregistrés de façon plus sûre, un onglet ne peut plus se retrouver sans nom, et les liens vers un document créé par la page s'ouvrent dans une fenêtre.

### 0.3.2
- Le **zoom de la page** avance désormais par pas de 5 % au lieu de 10 %.
- Les **réglages** (⌘,) s'ouvrent sur la page Général ; **Modifier** sur un onglet ouvre toujours ce service.
- Zigbee2MQTT n'affiche plus de barre de défilement horizontale.

### 0.3.1
- Le bouton **Faire confiance** d'une erreur de certificat coche désormais l'option du service : le certificat reste accepté.

### 0.3.0
- LabPanel est reconstruite avec Tauri (Rust, React, TypeScript), avec un nouveau design. Tes services, connexions, identifiants enregistrés et réglages généraux sont repris.
- Nouveau **Plan** (⇧⌘K) : tous les services d'un coup d'œil, à ranger par glisser-déposer.
- Deux services **côte à côte** (⌥-clic).
- ⌃⇥ bascule désormais entre les services utilisés récemment.
- Réglages repensés, avec une page Mises à jour ; la langue s'applique tout de suite.
- Le délai avant le masquage du dock se règle.
- En mode clair, les icônes officielles utilisent leur logo ordinaire.

### 0.2.3
- Nouvelle icône, plus sobre.
- Le remplissage automatique ne remplit plus que les vrais formulaires de connexion : il ne touche plus aux autres formulaires d'un site (par exemple les réglages des registres ou la recherche d'utilisateurs dans Dockhand), et s'arrête une fois connecté jusqu'au retour de la page de connexion.

### 0.2.2
- Le raccourci du sélecteur rapide se règle dans **Réglages › Général** (ou se désactive), pour laisser ⌘K aux pages qui s'en servent, comme Dockhand.
- Fermer la fenêtre principale ferme aussi les Réglages et « À propos ».

### 0.2.1
- Nouvelle icône de l'app.

### 0.2.0
- Deux styles d'onglets : capsule en haut (seul l'onglet ouvert affiche son nom, option pour les afficher tous) ou dock flottant en bas (grossissement, masquage automatique).
- Sélecteur rapide (⌘K) pour les services et leurs actions courantes.
- Onglets inactifs déchargés après un délai choisi ou quand la mémoire manque, exemption par service (activée pour Proxmox).
- Icônes officielles des services (Dashboard Icons) avec recherche, SF Symbols ou images personnelles.
- Choix de la langue de l'interface dans les Réglages.
- Connexion automatique depuis le trousseau macOS (remplir, ou remplir et valider), avec **Remplir l'identifiant** (⌥⌘L).

### 0.1.0
- Première version.
- Onglets dans la barre de titre avec l'icône et la couleur de chaque service, surbrillance qui glisse, mode compact, ⌘1…⌘9.
- Neuf services de départ (UniFi, DSM, Proxmox, Dockhand, AdGuard, NPM, NUT, Home Assistant, Zigbee2MQTT) et services personnalisés.
- Pages gardées ouvertes, cookies séparés par service, fenêtres surgissantes, téléchargements, envoi de fichiers, mots de passe HTTP.
- Certificats auto-signés acceptés service par service, bouton **Faire confiance** sur les erreurs de certificat.
- Pastille de disponibilité sur chaque onglet.
- Interface en français et en anglais, apparence claire/sombre/automatique, icône pensée pour macOS 26, mises à jour Sparkle.

## 🛠️ Compiler depuis les sources

Prérequis : macOS 26 ou plus récent, Xcode 26 (ou ses outils en ligne de commande), [Node.js](https://nodejs.org) 22 ou plus récent et [Rust](https://rustup.rs).

```bash
git clone https://github.com/Aervorn/MacOS_LabPanel.git
cd MacOS_LabPanel
npm install
npm run tauri dev
```

Tests : `npm test` et `cargo test -p labpanel-core`. Pas besoin de compte développeur Apple.

```
src/                        interface (React, TypeScript, CSS)
src-tauri/                  l'app : menus, réglages, mises à jour
src-tauri/src/web/          pages des services (WebKit), dock, trousseau, connexion automatique, dialogues
crates/labpanel-core/       logique sans interface (testée) et textes anglais (en.json)
Design/                     image de l'icône, fond du DMG et le script qui le génère
scripts/make-dmg.sh         fabrique les fichiers d'une version
scripts/test-transition.sh  essaie la mise à jour 0.2.3 → 0.3.0 sur ton Mac
```

L'ancienne version Swift (0.2.3) est archivée dans `swift/`, et sous le tag `swift-final`.

Les textes de l'interface sont écrits en français dans le code ; ajoute leur traduction anglaise à `crates/labpanel-core/src/en.json` (`npm test` échoue s'il en manque une).

Pour fabriquer les fichiers publiés, il faut à `scripts/make-dmg.sh` : Xcode 26, [create-dmg](https://github.com/create-dmg/create-dmg) (`brew install create-dmg`), les deux cibles Rust (`rustup target add aarch64-apple-darwin x86_64-apple-darwin`), un certificat de signature dont le nom est indiqué en tête du script, et la clé de mise à jour Tauri.

## 🤝 Contribuer et signaler un problème

Les signalements de bugs, idées et pull requests sont les bienvenus !

- **Un bug ?** [Ouvre une issue](https://github.com/Aervorn/MacOS_LabPanel/issues/new) avec ta version de macOS, le service concerné (et sa version), ce que tu as fait et ce qui s'est passé.
- **Une page qui ne marche pas dans LabPanel mais marche dans Safari ?** Dis laquelle : c'est souvent une fenêtre surgissante, un téléchargement ou un certificat à gérer.
- **Une pull request ?** Garde-la centrée sur un seul changement, vérifie que les tests passent (`npm test`, `cargo test -p labpanel-core`), et ajoute la traduction anglaise de tout nouveau texte.

## ⚠️ Avertissement

LabPanel est fournie **« telle quelle », sans aucune garantie**. Son auteur ne peut être tenu responsable d'aucune perte de données ni d'aucun autre dommage, y compris du fait d'actions faites dans les interfaces qu'elle affiche.

LabPanel n'est affiliée ni à Ubiquiti, ni à Synology, ni à Proxmox, AdGuard, Home Assistant, Zigbee2MQTT, Nginx Proxy Manager, Network UPS Tools, Dockhand ou tout autre projet dont elle affiche l'interface. Leurs noms ne servent qu'à décrire le fonctionnement de l'app.

## 📄 Licence

LabPanel est distribuée sous [licence MIT](LICENSE).

LabPanel est construite avec [Tauri](https://tauri.app) (MIT / Apache 2.0) et [React](https://react.dev) (MIT). Les icônes des services viennent de [Dashboard Icons](https://github.com/homarr-labs/dashboard-icons) (Apache 2.0) ; elles sont téléchargées par l'app, pas livrées avec, et les logos appartiennent à leurs propriétaires.
