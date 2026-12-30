//! Logique de LabPanel sans interface ni macOS, portée de `swift/LabPanel/Core` (version Swift).

pub mod i18n;
pub use i18n::tr;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Type de service : il ne sert qu'à pré-remplir, tout reste modifiable.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Kind {
    pub id: &'static str,
    pub name: &'static str,
    pub symbol: &'static str,
    pub color: &'static str,
    /// Nom de l'icône officielle dans Dashboard Icons.
    pub slug: Option<&'static str>,
    pub keeps_alive: bool,
    /// HTTPS par défaut et certificat auto-signé accepté.
    pub secure: bool,
    pub example: &'static str,
}

macro_rules! kind {
    ($id:literal, $name:literal, $symbol:literal, $color:literal, $slug:expr, $alive:literal, $secure:literal, $example:literal) => {
        Kind {
            id: $id,
            name: $name,
            symbol: $symbol,
            color: $color,
            slug: $slug,
            keeps_alive: $alive,
            secure: $secure,
            example: $example,
        }
    };
}

#[rustfmt::skip]
pub const KINDS: [Kind; 10] = [
    kind!("unifi", "UniFi", "wifi.router", "#006FFF", Some("unifi"), false, true, "https://192.168.1.1"),
    kind!("dsm", "DSM", "externaldrive.connected.to.line.below", "#4A5BD4", Some("synology-dsm"), false, true, "https://nas.local:5001"),
    kind!("proxmox", "Proxmox", "server.rack", "#E57000", Some("proxmox"), true, true, "https://pve.local:8006"),
    kind!("dockhand", "Dockhand", "shippingbox", "#1D9BF0", Some("dockhand"), false, false, "http://nas.local:3000"),
    kind!("adguard", "AdGuard", "shield.lefthalf.filled", "#3DAA5C", Some("adguard-home"), false, false, "http://192.168.1.2:3000"),
    kind!("npm", "NPM", "arrow.triangle.branch", "#F15833", Some("nginx-proxy-manager"), false, false, "http://nas.local:81"),
    kind!("nut", "NUT", "bolt.batteryblock", "#9B5DE5", Some("network-ups-tools"), false, false, "http://nas.local:8080"),
    kind!("homeAssistant", "Home Assistant", "house", "#18BCF2", Some("home-assistant"), false, false, "http://homeassistant.local:8123"),
    kind!("zigbee2mqtt", "Zigbee2MQTT", "dot.radiowaves.left.and.right", "#E8B100", Some("zigbee2mqtt"), false, false, "http://nas.local:8080"),
    kind!("custom", "Service", "globe", "#6B7280", None, false, false, "http://192.168.1.10:8080"),
];

/// Le type demandé, ou « personnalisé » s'il est inconnu.
pub fn kind(id: &str) -> &'static Kind {
    KINDS.iter().find(|k| k.id == id).unwrap_or(&KINDS[KINDS.len() - 1])
}

/// Icône choisie, au format écrit par Swift : `{"dashboard":{"slug":"proxmox"}}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IconSource {
    Symbol {},
    Dashboard { slug: String },
    File { name: String },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AutoLogin {
    #[default]
    Off,
    Fill,
    FillAndSubmit,
}

/// Un service tel qu'il est enregistré, au même format que la version Swift (`services.v1`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", from = "RawService")]
pub struct StoredService {
    pub id: String,
    pub kind: String,
    pub name: String,
    /// Adresse telle que saisie (le schéma est complété pour l'ouvrir).
    pub address: String,
    pub icon: IconSource,
    pub symbol_name: String,
    pub color_hex: String,
    pub is_visible: bool,
    pub allows_self_signed_certificate: bool,
    pub zoom: f64,
    pub keeps_alive: bool,
    pub auto_login: AutoLogin,
    /// Page sans thème sombre : l'app l'assombrit quand elle est en mode sombre.
    pub darkens: bool,
}

/// Décodage tolérant : une clé absente ou inconnue ne fait pas perdre les réglages.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawService {
    id: String,
    #[serde(default)]
    kind: String,
    name: Option<String>,
    #[serde(default)]
    address: String,
    icon: Option<serde_json::Value>,
    symbol_name: Option<String>,
    color_hex: Option<String>,
    is_visible: Option<bool>,
    allows_self_signed_certificate: Option<bool>,
    zoom: Option<f64>,
    keeps_alive: Option<bool>,
    auto_login: Option<serde_json::Value>,
    darkens: Option<bool>,
}

impl From<RawService> for StoredService {
    fn from(raw: RawService) -> Self {
        let defaults = StoredService::new(&raw.kind, raw.id);
        StoredService {
            name: raw.name.unwrap_or(defaults.name),
            address: raw.address,
            icon: raw
                .icon
                .and_then(|v| serde_json::from_value(v).ok())
                .unwrap_or(defaults.icon),
            symbol_name: raw.symbol_name.unwrap_or(defaults.symbol_name),
            color_hex: raw.color_hex.unwrap_or(defaults.color_hex),
            is_visible: raw.is_visible.unwrap_or(true),
            allows_self_signed_certificate: raw
                .allows_self_signed_certificate
                .unwrap_or(defaults.allows_self_signed_certificate),
            zoom: raw.zoom.unwrap_or(1.0),
            keeps_alive: raw.keeps_alive.unwrap_or(defaults.keeps_alive),
            auto_login: raw
                .auto_login
                .and_then(|v| serde_json::from_value(v).ok())
                .unwrap_or_default(),
            darkens: raw.darkens.unwrap_or(false),
            id: defaults.id,
            kind: defaults.kind,
        }
    }
}

impl StoredService {
    /// Un service neuf, sans adresse.
    pub fn new(kind_id: &str, id: String) -> Self {
        let kind = kind(kind_id);
        StoredService {
            id,
            kind: kind.id.into(),
            name: kind.name.into(),
            address: String::new(),
            icon: match kind.slug {
                Some(slug) => IconSource::Dashboard { slug: slug.into() },
                None => IconSource::Symbol {},
            },
            symbol_name: kind.symbol.into(),
            color_hex: kind.color.into(),
            is_visible: true,
            allows_self_signed_certificate: kind.secure,
            zoom: 1.0,
            keeps_alive: kind.keeps_alive,
            auto_login: AutoLogin::Off,
            darkens: false,
        }
    }
}

/// Service prêt à afficher : les réglages, plus l'adresse complète et son hôte.
#[derive(Debug, Clone, Serialize)]
pub struct Service {
    #[serde(flatten)]
    pub config: StoredService,
    pub url: Option<String>,
    pub host: Option<String>,
}

impl std::ops::Deref for Service {
    type Target = StoredService;
    fn deref(&self) -> &StoredService {
        &self.config
    }
}

impl Service {
    /// La page vient-elle de ce service : même protocole, même hôte et même port ? Deux services d'une même machine
    /// (`nas:5000`, `nas:8096`) ne partagent pas leurs identifiants. `port` : 0 pour le port habituel du protocole,
    /// comme le donne WebKit.
    pub fn is_origin(&self, scheme: &str, host: &str, port: isize) -> bool {
        let Some(url) = self.url.as_deref().and_then(|u| url::Url::parse(u).ok()) else {
            return false;
        };
        // Une adresse IPv6 s'écrit avec ou sans crochets selon l'API.
        let bare = |host: &str| host.trim_matches(['[', ']']).to_ascii_lowercase();
        let port = match (port, scheme) {
            (0, "http") => Some(80),
            (0, "https") => Some(443),
            (0, _) => None,
            (port, _) => u16::try_from(port).ok(),
        };
        url.scheme() == scheme
            && url.host_str().is_some_and(|h| bare(h) == bare(host))
            && port.is_some()
            && url.port_or_known_default() == port
    }
}

impl From<StoredService> for Service {
    fn from(config: StoredService) -> Self {
        let url = normalize_url(&config.address, kind(&config.kind).secure);
        let host = url
            .as_deref()
            .and_then(|u| url::Url::parse(u).ok())
            .and_then(|u| u.host_str().map(str::to_owned));
        Service { config, url, host }
    }
}

/// Les neuf services de départ, sans adresse.
pub fn default_services(mut new_id: impl FnMut() -> String) -> Vec<StoredService> {
    KINDS
        .iter()
        .filter(|k| k.id != "custom")
        .map(|k| StoredService::new(k.id, new_id()))
        .collect()
}

/// Faut-il recréer la page ? Le reste (nom, couleur, zoom, remplissage) s'applique sans la perdre.
pub fn needs_new_page(old: &Service, new: &Service) -> bool {
    old.url != new.url
        || old.allows_self_signed_certificate != new.allows_self_signed_certificate
        || old.darkens != new.darkens
        || (old.is_visible && !new.is_visible)
}

pub fn parse_services(json: &[u8]) -> Result<Vec<StoredService>, serde_json::Error> {
    serde_json::from_slice(json)
}

/// Complète l'adresse saisie : `pve.local:8006` → `https://pve.local:8006/`.
pub fn normalize_url(input: &str, prefer_https: bool) -> Option<String> {
    let text = input.trim();
    if text.is_empty() || text.contains(' ') {
        return None;
    }
    let full = if text.contains("://") {
        text.to_owned()
    } else {
        let port = url::Url::parse(&format!("http://{text}")).ok().and_then(|u| u.port());
        let https = prefer_https || matches!(port, Some(443 | 5001 | 8006 | 8443 | 9443));
        format!("{}://{text}", if https { "https" } else { "http" })
    };
    let url = url::Url::parse(&full).ok()?;
    let valid = matches!(url.scheme(), "http" | "https") && url.host_str().is_some_and(|h| !h.is_empty());
    valid.then(|| url.into())
}

/// Empreinte SHA-256 d'un certificat, écrite comme dans les navigateurs : `AB:CD:…`.
pub fn fingerprint(der: &[u8]) -> String {
    let bytes: Vec<String> = Sha256::digest(der).iter().map(|byte| format!("{byte:02X}")).collect();
    bytes.join(":")
}

#[derive(Debug, Clone, PartialEq)]
pub enum CertificateCheck {
    /// Première connexion à cette adresse.
    New,
    Known,
    /// L'empreinte retenue, différente de celle présentée.
    Changed(String),
}

/// Empreintes retenues, par service puis par adresse (`nas:5001`) : une machine peut avoir un certificat par port.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct KnownCertificates(BTreeMap<String, BTreeMap<String, String>>);

impl KnownCertificates {
    pub fn check(&self, service: &str, address: &str, current: &str) -> CertificateCheck {
        match self.0.get(service).and_then(|known| known.get(address)) {
            None => CertificateCheck::New,
            Some(known) if known == current => CertificateCheck::Known,
            Some(known) => CertificateCheck::Changed(known.clone()),
        }
    }

    /// `false` : c'était déjà le cas.
    pub fn remember(&mut self, service: &str, address: &str, current: &str) -> bool {
        let known = self.0.entry(service.into()).or_default();
        known.insert(address.into(), current.into()).as_deref() != Some(current)
    }

    pub fn forget(&mut self, service: &str) -> bool {
        self.0.remove(service).is_some()
    }
}

/// Une validation automatique au plus par période : un mauvais mot de passe ne bloque pas le compte.
#[derive(Debug, Default)]
pub struct AutoSubmitGuard {
    last: Option<Instant>,
}

impl AutoSubmitGuard {
    pub const PERIOD: Duration = Duration::from_secs(120);

    pub fn allow(&mut self, now: Instant) -> bool {
        if self.last.is_some_and(|t| now.duration_since(t) < Self::PERIOD) {
            return false;
        }
        self.last = Some(now);
        true
    }
}

/// Une page qui plante est rechargée, mais pas sans fin : au-delà de quelques essais rapprochés, on arrête.
#[derive(Debug, Default)]
pub struct CrashGuard {
    crashes: Vec<Instant>,
}

impl CrashGuard {
    pub const RELOADS: usize = 3;
    /// Assez long pour une page lourde, qui met du temps à charger avant de replanter.
    pub const PERIOD: Duration = Duration::from_secs(300);

    /// `false` : trop de plantages, afficher une erreur. Le compte repart alors de zéro pour « Réessayer ».
    pub fn allow_reload(&mut self, now: Instant) -> bool {
        self.crashes.retain(|t| now.duration_since(*t) < Self::PERIOD);
        if self.crashes.len() >= Self::RELOADS {
            self.crashes.clear();
            return false;
        }
        self.crashes.push(now);
        true
    }
}

/// Codes `NSURLError…` dus au certificat du serveur.
pub fn is_certificate_error(code: isize) -> bool {
    matches!(code, -1204..=-1200)
}

/// Navigation remplacée par une autre, ou page confiée à un téléchargement : pas une erreur.
pub fn is_benign_error(domain: &str, code: isize) -> bool {
    (domain == "NSURLErrorDomain" && code == -999) || (domain == "WebKitErrorDomain" && code == 102)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Availability {
    Online {
        ms: u32,
    },
    Certificate,
    /// `code` : code de sortie de `curl`, affiché dans l'info-bulle pour comprendre la panne.
    Offline {
        code: i32,
    },
}

/// Résultat de `curl -w "%{http_code} %{time_starttransfer}"`. Dès qu'une réponse HTTP arrive,
/// le service est en ligne, même si la page n'a pas fini de se télécharger (comme la version Swift).
pub fn availability_from_curl(exit_code: Option<i32>, stdout: &str) -> Availability {
    let mut fields = stdout.split_whitespace();
    let http: u32 = fields.next().and_then(|f| f.parse().ok()).unwrap_or(0);
    if http > 0 {
        let seconds: f64 = fields
            .next()
            .and_then(|f| f.replace(',', ".").parse().ok())
            .unwrap_or(0.0);
        return Availability::Online {
            ms: (seconds * 1000.0).round() as u32,
        };
    }
    match exit_code {
        Some(51 | 60) => Availability::Certificate,
        code => Availability::Offline {
            code: code.unwrap_or(-1),
        },
    }
}

/// Grossissement d'une icône du dock selon sa distance au pointeur, comptée en places :
/// les valeurs de la version Swift (1,45 survolée, 1,2 puis 1,06 pour les voisines), reliées en continu.
pub fn dock_magnification(distance: f64) -> f64 {
    const STEPS: [f64; 4] = [1.45, 1.2, 1.06, 1.0];
    let distance = distance.abs();
    let step = distance.floor() as usize;
    match (STEPS.get(step), STEPS.get(step + 1)) {
        (Some(from), Some(to)) => from + (to - from) * distance.fract(),
        _ => 1.0,
    }
}

/// Raccourci accepté pour le sélecteur rapide ou le Plan : `none`, ou une lettre avec `Cmd` ou `Ctrl`
/// (`Alt+Shift+Cmd+K`). Un texte invalide empêcherait de construire les menus.
pub fn is_valid_shortcut(text: &str) -> bool {
    if text == "none" {
        return true;
    }
    let mut parts: Vec<&str> = text.split('+').collect();
    let letter = parts.pop().unwrap_or_default();
    letter.len() == 1
        && letter.chars().all(|c| c.is_ascii_uppercase())
        && parts.iter().all(|p| ["Cmd", "Ctrl", "Alt", "Shift"].contains(p))
        && parts.iter().any(|p| ["Cmd", "Ctrl"].contains(p))
}

/// Les réglages généraux de la version Swift, tels que lus dans ses préférences (`None` : jamais réglé).
#[derive(Default)]
pub struct SwiftPreferences {
    pub appearance: Option<String>,
    pub availability: Option<bool>,
    /// `capsule` ou `dock`.
    pub navigation: Option<String>,
    pub all_names: Option<bool>,
    pub dock_auto_hides: Option<bool>,
    pub unload_minutes: Option<i64>,
    /// `none`, ou le JSON `{"key":"k","command":true,…}` du raccourci du sélecteur rapide.
    pub switcher_shortcut: Option<String>,
    pub automatic_updates: Option<bool>,
}

/// Les mêmes réglages dans le format de cette version : (nom du fichier, contenu). Les valeurs
/// absentes ou inconnues sont laissées de côté.
pub fn swift_choices(swift: &SwiftPreferences) -> Vec<(&'static str, String)> {
    let mut choices = Vec::new();
    let on_off = |on: bool| if on { "on" } else { "off" }.to_string();
    if let Some(mode) = swift.appearance.as_deref().filter(|m| ["system", "light", "dark"].contains(m)) {
        choices.push(("appearance", mode.to_string()));
    }
    if let Some(on) = swift.availability {
        choices.push(("availability", on_off(on)));
    }
    if swift.navigation.as_deref() == Some("dock") {
        choices.push(("bar", "dock".to_string()));
    } else if swift.all_names == Some(true) {
        choices.push(("bar", "names".to_string()));
    }
    if let Some(on) = swift.dock_auto_hides {
        choices.push(("dockhide", on_off(on)));
    }
    if let Some(minutes) = swift.unload_minutes.filter(|m| [0, 5, 15, 30, 60].contains(m)) {
        choices.push(("unload", minutes.to_string()));
    }
    if let Some(shortcut) = swift.switcher_shortcut.as_deref().and_then(swift_shortcut) {
        // Le Plan a aussi un raccourci : s'il est déjà pris par le sélecteur, il n'en a pas.
        if shortcut == "Shift+Cmd+K" {
            choices.push(("planshortcut", "none".to_string()));
        }
        choices.push(("shortcut", shortcut));
    }
    choices
}

/// Le choix « Rechercher automatiquement » d'avant `aervorn-ui` : le fichier `updates` (jusqu'à la 0.3.4), sinon celui
/// de la version Swift. `None` : jamais réglé.
pub fn previous_automatic_updates(file: Option<&str>, swift: Option<bool>) -> Option<bool> {
    match file {
        Some("on") => Some(true),
        Some("off") => Some(false),
        _ => swift,
    }
}

fn swift_shortcut(stored: &str) -> Option<String> {
    if stored == "none" {
        return Some(stored.into());
    }
    let value: serde_json::Value = serde_json::from_str(stored).ok()?;
    let mut parts: Vec<String> = [("control", "Ctrl"), ("option", "Alt"), ("shift", "Shift"), ("command", "Cmd")]
        .iter()
        .filter(|(field, _)| value[*field].as_bool() == Some(true))
        .map(|(_, name)| name.to_string())
        .collect();
    parts.push(value["key"].as_str()?.to_ascii_uppercase());
    Some(parts.join("+")).filter(|text| is_valid_shortcut(text))
}

/// Un onglet inactif depuis `idle_secs` doit-il être déchargé ? `delay_minutes` à 0 : jamais.
/// `urgent` : le Mac manque de mémoire, on n'attend plus.
pub fn should_unload(idle_secs: u64, delay_minutes: u64, urgent: bool) -> bool {
    delay_minutes > 0 && (urgent || idle_secs >= delay_minutes * 60)
}

/// Réponse de `sysctl kern.memorystatus_vm_pressure_level` : 1 normal, 2 alerte, 4 critique.
pub fn is_memory_low(output: &str) -> bool {
    output.trim().parse::<u32>().is_ok_and(|level| level >= 2)
}

/// Chemin libre dans `folder` pour un téléchargement : `a.zip`, puis `a 2.zip`…
pub fn unique_destination(folder: &Path, suggested: &str) -> PathBuf {
    let name = Path::new(suggested)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("download");
    let first = folder.join(name);
    if !first.exists() {
        return first;
    }
    let path = Path::new(name);
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or(name);
    let ext = path.extension().and_then(|s| s.to_str());
    (2..)
        .map(|i| match ext {
            Some(ext) => folder.join(format!("{stem} {i}.{ext}")),
            None => folder.join(format!("{stem} {i}")),
        })
        .find(|p| !p.exists())
        .expect("suite infinie")
}

/// Écrit `data` à côté puis remplace `path` d'un coup : une coupure en pleine écriture laisse l'ancien
/// fichier intact. Crée le dossier au besoin.
pub fn write_atomically(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    let draft = path.with_file_name(name);
    std::fs::write(&draft, data)?;
    std::fs::rename(&draft, path)
}

/// Range les services cités dans `order` aux places qu'ils occupent ; les autres ne bougent pas.
pub fn apply_order(services: &mut [StoredService], order: &[String]) {
    let rank = |s: &StoredService| order.iter().position(|id| *id == s.id);
    let mut listed: Vec<StoredService> = services.iter().filter(|s| rank(s).is_some()).cloned().collect();
    listed.sort_by_key(|s| rank(s));
    let mut next = listed.into_iter();
    for slot in services.iter_mut() {
        if rank(slot).is_some() {
            if let Some(service) = next.next() {
                *slot = service;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unloading() {
        assert!(!should_unload(10_000, 0, true));
        assert!(!should_unload(299, 5, false));
        assert!(should_unload(300, 5, false));
        assert!(should_unload(0, 30, true));
        assert!(!is_memory_low("1\n"));
        assert!(is_memory_low("2\n"));
        assert!(is_memory_low("4"));
        assert!(!is_memory_low(""));
    }

    #[test]
    fn range_les_services() {
        let json = br##"[
            {"id":"A","kind":"custom","name":"a","address":"a","colorHex":"#000000"},
            {"id":"B","kind":"custom","name":"b","address":"b","colorHex":"#000000"},
            {"id":"C","kind":"custom","name":"c","address":"c","colorHex":"#000000"}
        ]"##;
        let mut services = parse_services(json).unwrap();
        apply_order(&mut services, &["C".into(), "inconnu".into(), "A".into()]);
        let ids: Vec<&str> = services.iter().map(|s| s.id.as_str()).collect();
        // B n'est pas cité : il garde sa place, C et A s'échangent.
        assert_eq!(ids, ["C", "B", "A"]);
    }

    #[test]
    fn lit_les_reglages_swift() {
        let json = br##"[
          {"id":"A","kind":"proxmox","name":"PVE","address":"pve.local:8006","icon":{"dashboard":{"slug":"proxmox"}},
           "colorHex":"#E57000","isVisible":true,"zoom":1.1,"autoLogin":"fillAndSubmit"},
          {"id":"B","kind":"custom","address":"","icon":{"symbol":{}}}
        ]"##;
        let services: Vec<Service> = parse_services(json).unwrap().into_iter().map(Service::from).collect();
        assert_eq!(services[0].url.as_deref(), Some("https://pve.local:8006/"));
        assert_eq!(services[0].host.as_deref(), Some("pve.local"));
        assert_eq!(services[0].icon, IconSource::Dashboard { slug: "proxmox".into() });
        assert!(services[0].allows_self_signed_certificate && services[0].keeps_alive);
        assert_eq!(services[0].auto_login, AutoLogin::FillAndSubmit);
        assert!(services[1].url.is_none() && services[1].icon == IconSource::Symbol {});
        assert_eq!(services[1].auto_login, AutoLogin::Off);
    }

    #[test]
    fn complete_les_adresses() {
        assert_eq!(
            normalize_url("nas.local:3000", false).as_deref(),
            Some("http://nas.local:3000/")
        );
        assert_eq!(
            normalize_url("nas.local:5001", false).as_deref(),
            Some("https://nas.local:5001/")
        );
        assert_eq!(
            normalize_url("192.168.1.1", true).as_deref(),
            Some("https://192.168.1.1/")
        );
        assert_eq!(normalize_url("ftp://nas", false), None);
        assert_eq!(normalize_url("  ", false), None);
    }

    #[test]
    fn une_validation_par_periode() {
        let mut guard = AutoSubmitGuard::default();
        let now = Instant::now();
        assert!(guard.allow(now));
        assert!(!guard.allow(now + Duration::from_secs(119)));
        assert!(guard.allow(now + Duration::from_secs(120)));
    }

    fn service_at(address: &str) -> Service {
        let mut stored = StoredService::new("custom", "X".into());
        stored.address = address.into();
        Service::from(stored)
    }

    #[test]
    fn identifiants_pour_ce_service_seulement() {
        // Deux services sur la même machine, avec des ports différents.
        let (files, media) = (service_at("http://nas:5000"), service_at("http://nas:8096"));
        assert!(files.is_origin("http", "nas", 5000) && media.is_origin("http", "nas", 8096));
        assert!(!files.is_origin("http", "nas", 8096) && !media.is_origin("http", "nas", 5000));
        // Ni le port habituel de la même machine, ni l'autre protocole sur le même port.
        assert!(!files.is_origin("http", "nas", 0));
        assert!(!files.is_origin("https", "nas", 5000));
        assert!(!files.is_origin("http", "autre", 5000));
        assert!(!files.is_origin("http", "nas.exemple.fr", 5000));
    }

    #[test]
    fn origine_au_port_habituel() {
        let secure = service_at("https://Proxmox.exemple.fr/ui/?a=1#b");
        assert!(secure.is_origin("https", "proxmox.exemple.fr", 0));
        assert!(secure.is_origin("https", "proxmox.exemple.fr", 443));
        assert!(!secure.is_origin("http", "proxmox.exemple.fr", 0));
        assert!(!secure.is_origin("https", "nas.exemple.fr", 0));
        assert!(!secure.is_origin("https", "proxmox.exemple.fr", 8443));
        assert!(service_at("http://nas:80").is_origin("http", "nas", 0));
        // IPv6, avec ou sans crochets.
        assert!(service_at("http://[fd00::1]:81").is_origin("http", "[fd00::1]", 81));
        assert!(service_at("http://[fd00::1]:81").is_origin("http", "fd00::1", 81));
        // Page sans origine (`about:blank`, `data:`…), port aberrant, service sans adresse.
        assert!(!secure.is_origin("", "", 0));
        assert!(!secure.is_origin("https", "proxmox.exemple.fr", -1));
        assert!(!service_at("").is_origin("", "", 0));
    }

    #[test]
    fn retient_les_certificats() {
        assert!(fingerprint(b"abc").starts_with("BA:78:16:BF:") && fingerprint(b"abc").len() == 95);
        let mut known = KnownCertificates::default();
        assert_eq!(known.check("A", "nas:5001", "un"), CertificateCheck::New);
        assert!(known.remember("A", "nas:5001", "un"));
        assert!(!known.remember("A", "nas:5001", "un"));
        assert_eq!(known.check("A", "nas:5001", "un"), CertificateCheck::Known);
        assert_eq!(
            known.check("A", "nas:5001", "deux"),
            CertificateCheck::Changed("un".into())
        );
        // Un autre port ou un autre service : rien n'est encore retenu.
        assert_eq!(known.check("A", "nas:8443", "deux"), CertificateCheck::New);
        assert_eq!(known.check("B", "nas:5001", "deux"), CertificateCheck::New);
        // Relu tel quel au lancement suivant ; le nouveau remplace l'ancien.
        let json = serde_json::to_string(&known).unwrap();
        let mut known: KnownCertificates = serde_json::from_str(&json).unwrap();
        assert!(known.remember("A", "nas:5001", "deux"));
        assert_eq!(
            known.check("A", "nas:5001", "un"),
            CertificateCheck::Changed("deux".into())
        );
        assert!(known.forget("A") && !known.forget("A"));
        assert_eq!(known.check("A", "nas:5001", "un"), CertificateCheck::New);
    }

    #[test]
    fn arrete_de_recharger_une_page_qui_plante() {
        let mut guard = CrashGuard::default();
        let start = Instant::now();
        let at = |seconds: u64| start + Duration::from_secs(seconds);
        assert!(guard.allow_reload(at(0)) && guard.allow_reload(at(10)) && guard.allow_reload(at(20)));
        assert!(!guard.allow_reload(at(30)));
        // « Réessayer » : de nouveau quelques essais.
        assert!(guard.allow_reload(at(40)));
        // Des plantages espacés ne comptent pas.
        let mut guard = CrashGuard::default();
        assert!((0..10).all(|i| guard.allow_reload(at(i * 150))));
    }

    #[test]
    fn classe_les_erreurs() {
        assert!(is_certificate_error(-1202));
        assert!(!is_certificate_error(-1004));
        assert!(is_benign_error("NSURLErrorDomain", -999));
        assert_eq!(
            availability_from_curl(Some(0), "200 0.012"),
            Availability::Online { ms: 12 }
        );
        // Page trop longue à finir : la réponse est arrivée, le service est en ligne.
        assert_eq!(
            availability_from_curl(Some(28), "401 0,5"),
            Availability::Online { ms: 500 }
        );
        assert_eq!(availability_from_curl(Some(60), "000 0"), Availability::Certificate);
        assert_eq!(
            availability_from_curl(Some(7), "000 0"),
            Availability::Offline { code: 7 }
        );
    }

    #[test]
    fn grossit_les_icones_proches() {
        assert_eq!(dock_magnification(0.0), 1.45);
        assert_eq!(dock_magnification(-1.0), 1.2);
        assert!((dock_magnification(0.5) - 1.325).abs() < 1e-9);
        assert_eq!(dock_magnification(3.0), 1.0);
        assert_eq!(dock_magnification(12.4), 1.0);
    }

    #[test]
    fn valide_les_raccourcis() {
        assert!(is_valid_shortcut("none"));
        assert!(is_valid_shortcut("Cmd+K"));
        assert!(is_valid_shortcut("Ctrl+Alt+Shift+Cmd+P"));
        for wrong in ["", "K", "Shift+K", "Cmd+", "Cmd+1", "Cmd+KK", "Super+K"] {
            assert!(!is_valid_shortcut(wrong), "{wrong}");
        }
    }

    #[test]
    fn destination_sans_ecraser() {
        let dir = std::env::temp_dir().join(format!("labpanel-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.zip"), b"x").unwrap();
        assert_eq!(unique_destination(&dir, "a.zip"), dir.join("a 2.zip"));
        assert_eq!(unique_destination(&dir, "../b.zip"), dir.join("b.zip"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn remplace_un_fichier_d_un_coup() {
        let dir = std::env::temp_dir().join(format!("labpanel-write-{}", std::process::id()));
        let file = dir.join("neuf").join("services.json");
        write_atomically(&file, b"un").unwrap();
        write_atomically(&file, b"deux").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"deux");
        assert_eq!(std::fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn relit_ce_qu_il_ecrit() {
        let service = StoredService::new("proxmox", "X".into());
        let json = serde_json::to_string(&service).unwrap();
        assert!(json.contains(r#""icon":{"dashboard":{"slug":"proxmox"}}"#));
        assert!(json.contains(r#""allowsSelfSignedCertificate":true"#));
        assert!(json.contains(r#""autoLogin":"off""#));
        assert_eq!(parse_services(format!("[{json}]").as_bytes()).unwrap(), [service]);
    }

    #[test]
    fn ne_recree_la_page_que_si_necessaire() {
        let mut stored = StoredService::new("dsm", "X".into());
        stored.address = "nas.local:5001".into();
        let old = Service::from(stored.clone());
        stored.name = "NAS".into();
        stored.zoom = 1.2;
        assert!(!needs_new_page(&old, &Service::from(stored.clone())));
        stored.allows_self_signed_certificate = false;
        assert!(needs_new_page(&old, &Service::from(stored.clone())));
        assert_eq!(default_services(|| "Y".into()).len(), 9);
    }

    #[test]
    fn reprend_les_reglages_de_swift() {
        assert!(swift_choices(&SwiftPreferences::default()).is_empty());
        let choices = swift_choices(&SwiftPreferences {
            appearance: Some("dark".into()),
            availability: Some(false),
            navigation: Some("dock".into()),
            all_names: Some(true),
            dock_auto_hides: Some(false),
            unload_minutes: Some(15),
            switcher_shortcut: Some(r#"{"key":"j","command":true,"option":false,"control":false,"shift":true}"#.into()),
            automatic_updates: Some(false),
        });
        let expected = [
            ("appearance", "dark"),
            ("availability", "off"),
            ("bar", "dock"),
            ("dockhide", "off"),
            ("unload", "15"),
            ("shortcut", "Shift+Cmd+J"),
        ];
        assert_eq!(choices, expected.map(|(name, value)| (name, value.to_string())));
        assert_eq!(swift_shortcut("none"), Some("none".into()));
        assert_eq!(swift_shortcut("{}"), None);
        assert_eq!(previous_automatic_updates(Some("on"), Some(false)), Some(true));
        assert_eq!(previous_automatic_updates(Some("off"), None), Some(false));
        assert_eq!(previous_automatic_updates(None, Some(false)), Some(false));
        assert_eq!(previous_automatic_updates(None, None), None);
    }
}
