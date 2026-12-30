//! App Tauri : l'habillage est une page React, les services sont des WKWebView natives (`web`).
//! Les commandes sans `async` s'exécutent sur le fil principal, comme l'exige WebKit.

mod certificates;
mod relaunch;
mod settings;
mod updates;
mod web;

use labpanel_core::{
    apply_order, availability_from_curl, default_services, is_memory_low, is_valid_shortcut, needs_new_page,
    normalize_url, parse_services, previous_automatic_updates, swift_choices, tr, write_atomically, Availability,
    IconSource, Kind, Service, StoredService, KINDS,
};
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;
use std::time::Duration;
use tauri::menu::{CheckMenuItemBuilder, Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager, State, Theme};

/// Les services de la version Tauri, enregistrés dans `services.json`.
struct Services(Mutex<Vec<StoredService>>);

impl Services {
    fn list(&self) -> Vec<Service> {
        self.0.lock().unwrap().iter().cloned().map(Service::from).collect()
    }

    fn find(&self, id: &str) -> Option<Service> {
        let services = self.0.lock().unwrap();
        services.iter().find(|s| s.id == id).cloned().map(Service::from)
    }
}

/// Les réglages de la version Tauri, rangés à part de ceux de la version Swift.
fn config_file(app: &AppHandle, name: &str) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join(name))
}

fn save(app: &AppHandle, name: &str, data: &[u8]) -> Result<(), String> {
    let path = config_file(app, name).ok_or_else(|| tr("Dossier des réglages introuvable."))?;
    write_atomically(&path, data)
        .map_err(|e| tr("Enregistrement impossible : {error}").replace("{error}", &e.to_string()))
}

/// Un réglage simple : le contenu du fichier `name` s'il fait partie des choix, sinon le premier.
fn choice(app: &AppHandle, name: &str, choices: &[&'static str]) -> &'static str {
    let saved = config_file(app, name).and_then(|path| std::fs::read_to_string(path).ok());
    choices
        .iter()
        .find(|c| saved.as_deref() == Some(**c))
        .unwrap_or(&choices[0])
}

/// Raccourcis réglables : nom (aussi celui du fichier) et valeur tant qu'on n'en a pas choisi d'autre.
const SWITCHER: (&str, &str) = ("shortcut", "Cmd+K");
const PLAN: (&str, &str) = ("planshortcut", "Shift+Cmd+K");

fn shortcut(app: &AppHandle, (name, default): (&str, &str)) -> String {
    config_file(app, name)
        .and_then(|path| std::fs::read_to_string(path).ok())
        .filter(|text| is_valid_shortcut(text))
        .unwrap_or_else(|| default.into())
}

#[tauri::command]
fn set_shortcut(app: AppHandle, target: String, value: String) -> Result<(), String> {
    let (this, other) = match target.as_str() {
        "switcher" => (SWITCHER, PLAN),
        "plan" => (PLAN, SWITCHER),
        _ => return Err(tr("Réglage inconnu.")),
    };
    if !is_valid_shortcut(&value) {
        return Err(tr("Raccourci non valable."));
    }
    if value != "none" && value == shortcut(&app, other) {
        return Err(tr("Raccourci déjà pris."));
    }
    save(&app, this.0, value.as_bytes())?;
    refresh_menu(&app)
}

fn version(app: &AppHandle) -> String {
    let number = app.package_info().version.to_string();
    match &app.config().bundle.macos.bundle_version {
        Some(build) => format!("{number} ({build})"),
        None => number,
    }
}

/// Les liens d'« À propos » : seules ces adresses peuvent être ouvertes.
#[tauri::command]
fn open_link(link: String) -> Result<(), String> {
    let url = match link.as_str() {
        "github" => "https://github.com/Aervorn/MacOS_LabPanel",
        "dashboard" => "https://dashboardicons.com",
        _ => return Err(tr("Lien inconnu.")),
    };
    Command::new("/usr/bin/open")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Minutes d'inactivité avant de décharger un onglet (`0` : jamais), 30 par défaut comme en Swift.
const UNLOAD: [&str; 5] = ["30", "0", "5", "15", "60"];

fn memory_is_low() -> bool {
    Command::new("/usr/sbin/sysctl")
        .args(["-n", "kern.memorystatus_vm_pressure_level"])
        .output()
        .is_ok_and(|o| is_memory_low(&String::from_utf8_lossy(&o.stdout)))
}

/// Toutes les 30 s, décharge les onglets inactifs (tout de suite si le Mac manque de mémoire).
fn watch_inactive_tabs(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(30));
        let delay: u64 = choice(&app, "unload", &UNLOAD).parse().unwrap_or(0);
        if delay == 0 {
            continue;
        }
        let urgent = memory_is_low();
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            let exempt: Vec<String> = handle
                .state::<Services>()
                .list()
                .into_iter()
                .filter(|s| s.keeps_alive)
                .map(|s| s.id.clone())
                .collect();
            web::unload_inactive(&handle, delay, urgent, &exempt);
        });
    });
}

/// Navigation : barre en haut `icons` (le nom du service actif seulement) ou `names`, ou `dock` en bas.
fn bar_mode(app: &AppHandle) -> &'static str {
    choice(app, "bar", &["icons", "names", "dock"])
}

fn appearance(app: &AppHandle) -> &'static str {
    choice(app, "appearance", &["system", "light", "dark"])
}

fn apply_appearance(app: &AppHandle) {
    app.set_theme(match appearance(app) {
        "light" => Some(Theme::Light),
        "dark" => Some(Theme::Dark),
        _ => None,
    });
}

fn store_services(app: &AppHandle, services: &[StoredService]) -> Result<(), String> {
    let data = serde_json::to_vec_pretty(services).map_err(|e| e.to_string())?;
    save(app, "services.json", &data)
}

/// Au premier lancement, les services sont repris de la version Swift.
fn load_services(app: &AppHandle) -> Vec<StoredService> {
    if let Some(path) = config_file(app, "services.json") {
        if let Ok(data) = std::fs::read(&path) {
            match parse_services(&data) {
                Ok(services) => return services,
                Err(error) => {
                    // Mis de côté plutôt qu'écrasé.
                    eprintln!("services.json illisible : {error}");
                    let _ = std::fs::rename(&path, path.with_extension("illisible.json"));
                }
            }
        }
    }
    let mut services = settings::swift_services();
    if services.is_empty() {
        services = default_services(settings::new_id);
    }
    // Ordre choisi dans le premier prototype.
    let order: Vec<String> = config_file(app, "order.json")
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default();
    apply_order(&mut services, &order);
    if let Err(error) = store_services(app, &services) {
        eprintln!("Services non enregistrés : {error}");
    }
    services
}

/// Enregistre la liste, refait les menus et rend la liste prête à afficher.
fn changed(app: &AppHandle) -> Result<Vec<Service>, String> {
    let state = app.state::<Services>();
    let stored = state.0.lock().unwrap().clone();
    store_services(app, &stored)?;
    refresh_menu(app)?;
    Ok(state.list())
}

fn refresh_menu(app: &AppHandle) -> Result<(), String> {
    let services = app.state::<Services>().list();
    let menu = build_menu(app, &services).map_err(|e| e.to_string())?;
    app.set_menu(menu).map(|_| ()).map_err(|e| e.to_string())
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Startup {
    services: Vec<Service>,
    selected: Option<String>,
    bar: &'static str,
    appearance: &'static str,
    language: &'static str,
    lang: &'static str,
    availability: bool,
    dock_hides: bool,
    dock_delay: &'static str,
    unload: &'static str,
    shortcut: String,
    plan_shortcut: String,
    /// `0.3.0 (6)` : la version et le numéro de build de `tauri.conf.json`.
    version: String,
    /// Choix « Rechercher automatiquement » fait jusqu'à la 0.3.4. L'interface le reprend une fois, puis garde le sien.
    previous_auto: Option<bool>,
    kinds: &'static [Kind],
}

#[tauri::command]
fn startup(app: AppHandle, services: State<Services>) -> Startup {
    Startup {
        services: services.list(),
        selected: settings::selected(),
        bar: bar_mode(&app),
        appearance: appearance(&app),
        language: web::language::choice(),
        lang: web::language::apply(),
        availability: choice(&app, "availability", &["on", "off"]) == "on",
        dock_hides: choice(&app, "dockhide", &["on", "off"]) == "on",
        dock_delay: choice(&app, "dockdelay", &["0.5", "0.2", "1", "2"]),
        unload: choice(&app, "unload", &UNLOAD),
        shortcut: shortcut(&app, SWITCHER),
        plan_shortcut: shortcut(&app, PLAN),
        version: version(&app),
        previous_auto: previous_automatic_updates(
            config_file(&app, "updates")
                .and_then(|path| std::fs::read_to_string(path).ok())
                .as_deref(),
            settings::swift_preferences().automatic_updates,
        ),
        kinds: &KINDS,
    }
}

#[tauri::command]
fn set_choice(app: AppHandle, name: String, value: String) -> Result<(), String> {
    if !["bar", "appearance", "availability", "dockhide", "dockdelay", "unload"].contains(&name.as_str()) {
        return Err(tr("Réglage inconnu."));
    }
    save(&app, &name, value.as_bytes())?;
    apply_appearance(&app);
    refresh_menu(&app)
}

/// `system`, `fr` ou `en` ; renvoie la langue à afficher.
#[tauri::command]
fn set_language(app: AppHandle, language: String) -> Result<&'static str, String> {
    let lang = web::language::set(&language)?;
    refresh_menu(&app)?;
    Ok(lang)
}

#[tauri::command]
fn save_service(app: AppHandle, mut service: StoredService) -> Result<Vec<Service>, String> {
    service.zoom = service.zoom.clamp(0.5, 2.0);
    {
        let state = app.state::<Services>();
        let mut services = state.0.lock().unwrap();
        let slot = services
            .iter_mut()
            .find(|s| s.id == service.id)
            .ok_or_else(|| tr("Service introuvable."))?;
        let old = Service::from(slot.clone());
        if slot.icon != service.icon {
            remove_custom_icon(&app, &slot.icon);
        }
        *slot = service.clone();
        let new = Service::from(service);
        if !new.allows_self_signed_certificate || old.host != new.host {
            if let Err(error) = certificates::forget(&app, &new.id) {
                let _ = app.emit("problem", error);
            }
        }
        if needs_new_page(&old, &new) {
            web::close(&new.id);
        } else {
            web::update(&new);
        }
    }
    changed(&app)
}

#[derive(serde::Serialize)]
struct Added {
    services: Vec<Service>,
    id: String,
}

#[tauri::command]
fn add_service(app: AppHandle, kind: String) -> Result<Added, String> {
    let mut service = StoredService::new(&kind, settings::new_id());
    if service.kind == "custom" {
        service.name = tr("Nouveau service");
    }
    let id = service.id.clone();
    app.state::<Services>().0.lock().unwrap().push(service);
    Ok(Added {
        services: changed(&app)?,
        id,
    })
}

/// Efface une image importée qui ne sert plus.
fn remove_custom_icon(app: &AppHandle, icon: &IconSource) {
    let (Some(folder), IconSource::File { name }) = (custom_icons(app), icon) else {
        return;
    };
    // Un simple nom de fichier : jamais un chemin.
    if std::path::Path::new(name).file_name().and_then(|n| n.to_str()) == Some(name.as_str()) {
        let _ = std::fs::remove_file(folder.join(name));
    }
}

/// Remet les neuf services de départ ; cookies, identifiants et images des anciens sont effacés.
#[tauri::command]
fn reset_services(app: AppHandle) -> Result<Vec<Service>, String> {
    let old = std::mem::replace(
        &mut *app.state::<Services>().0.lock().unwrap(),
        default_services(settings::new_id),
    );
    let mut failure = None;
    for service in &old {
        web::forget(&service.id);
        remove_custom_icon(&app, &service.icon);
        if let Err(error) = certificates::forget(&app, &service.id) {
            failure.get_or_insert(error);
        }
        // Un refus du trousseau n'empêche pas de continuer ; on le signale ensuite.
        if let Err(error) = web::keychain::delete(&service.id) {
            failure.get_or_insert(error);
        }
    }
    let services = changed(&app)?;
    // Les services sont déjà remplacés : l'interface doit recevoir la nouvelle liste malgré l'échec.
    if let Some(error) = failure {
        let _ = app.emit("problem", error);
    }
    Ok(services)
}

/// Supprime le service, ses cookies et son identifiant.
#[tauri::command]
fn remove_service(app: AppHandle, id: String) -> Result<Vec<Service>, String> {
    let removed = {
        let state = app.state::<Services>();
        let mut services = state.0.lock().unwrap();
        let index = services
            .iter()
            .position(|s| s.id == id)
            .ok_or_else(|| tr("Service introuvable."))?;
        services.remove(index)
    };
    remove_custom_icon(&app, &removed.icon);
    web::forget(&id);
    let forgotten = certificates::forget(&app, &id).and(web::keychain::delete(&id));
    let services = changed(&app)?;
    // Comme ci-dessus : le service est retiré même si le trousseau refuse.
    if let Err(error) = forgotten {
        let _ = app.emit("problem", error);
    }
    Ok(services)
}

#[tauri::command]
fn web_forget(id: String) {
    web::forget(&id)
}

#[tauri::command]
fn complete_address(address: String, kind: String) -> Option<String> {
    normalize_url(&address, labpanel_core::kind(&kind).secure)
}

#[tauri::command]
fn credential_username(id: String) -> Option<String> {
    web::keychain::username(&id)
}

#[tauri::command]
fn credential_save(app: AppHandle, id: String, username: String, password: Option<String>) -> Result<(), String> {
    let name = app
        .state::<Services>()
        .find(&id)
        .ok_or_else(|| tr("Service introuvable."))?
        .config
        .name;
    web::keychain::save(&id, username.trim(), password.as_deref(), &name)?;
    web::credentials_changed(&id);
    Ok(())
}

#[tauri::command]
fn credential_delete(id: String) -> Result<(), String> {
    web::keychain::delete(&id)?;
    web::credentials_changed(&id);
    Ok(())
}

/// Images importées : au même endroit que la version Swift.
fn custom_icons(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("Icons").join("custom"))
}

#[tauri::command]
fn symbol_icon(name: String) -> Option<String> {
    web::images::symbol(&name)
}

#[tauri::command]
fn file_icon(app: AppHandle, name: String) -> Option<String> {
    web::images::file(&custom_icons(&app)?, &name)
}

#[tauri::command]
fn choose_icon(app: AppHandle) -> Result<Option<String>, String> {
    web::images::choose(&custom_icons(&app).ok_or_else(|| tr("Dossier des réglages introuvable."))?)
}

#[tauri::command]
fn web_layout(
    app: AppHandle,
    services: State<Services>,
    panes: Vec<web::Pane>,
    keep: Vec<String>,
) -> Result<(), String> {
    web::layout(&app, &services.list(), &panes, keep)
}

/// Nouvel ordre des services : onglets, Plan et ⌘1–⌘9.
#[tauri::command]
fn reorder(app: AppHandle, ids: Vec<String>) -> Result<(), String> {
    apply_order(&mut app.state::<Services>().0.lock().unwrap(), &ids);
    changed(&app).map(|_| ())
}

/// Les services qui ne tiennent pas dans la barre : un menu natif, qui passe au-dessus des pages.
#[tauri::command]
fn overflow_menu(app: AppHandle, services: State<Services>, ids: Vec<String>) -> Result<(), String> {
    let menu = Menu::new(&app).map_err(|e| e.to_string())?;
    for service in ids.iter().filter_map(|id| services.find(id)) {
        let item = MenuItemBuilder::with_id(format!("go:{}", service.id), &service.name)
            .build(&app)
            .map_err(|e| e.to_string())?;
        menu.append(&item).map_err(|e| e.to_string())?;
    }
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| tr("Fenêtre introuvable."))?;
    window.popup_menu(&menu).map_err(|e| e.to_string())
}

/// Clic droit sur un onglet ou une icône du dock : un menu natif, dont les choix reviennent
/// à l'habillage sous la forme `tab:action:service`.
#[tauri::command]
fn tab_menu(
    app: AppHandle,
    services: State<Services>,
    id: String,
    loaded: bool,
    current: Option<String>,
    side: Option<String>,
) -> Result<(), String> {
    let service = services.find(&id).ok_or_else(|| tr("Service introuvable."))?;
    let is_current = current.as_deref() == Some(id.as_str());
    let is_side = side.as_deref() == Some(id.as_str());
    let item = |action: &str, label: &str, enabled: bool| {
        MenuItemBuilder::with_id(format!("tab:{action}:{id}"), label)
            .enabled(enabled)
            .build(&app)
    };
    let beside = if is_side {
        &tr("Fermer la vue côte à côte")
    } else {
        &tr("Ouvrir à côté")
    };
    let configured = service.url.is_some();
    let menu = (|| -> tauri::Result<_> {
        MenuBuilder::new(&app)
            .item(&item("side", beside, !is_current)?)
            .separator()
            .item(&item("reload", &tr("Recharger"), loaded)?)
            .item(&item("home", &tr("Revenir à l'accueil du service"), loaded)?)
            .item(&item("fill", &tr("Remplir l'identifiant"), loaded)?)
            // Une page affichée ne se décharge pas : elle se rechargerait aussitôt.
            .item(&item(
                "unload",
                &tr("Décharger l'onglet"),
                loaded && !is_current && !is_side,
            )?)
            .separator()
            .item(&item("browser", &tr("Ouvrir dans le navigateur"), configured)?)
            .item(&item("copy", &tr("Copier l'adresse"), configured)?)
            .separator()
            .item(&item("edit", &tr("Modifier…"), true)?)
            .item(&item("hide", &tr("Masquer l'onglet"), true)?)
            .build()
    })()
    .map_err(|e| e.to_string())?;
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| tr("Fenêtre introuvable."))?;
    window.popup_menu(&menu).map_err(|e| e.to_string())
}

#[tauri::command]
fn dock_update(
    app: AppHandle,
    items: Vec<web::dock::Item>,
    auto_hides: bool,
    delay: f64,
    current: Option<String>,
) -> Result<(), String> {
    web::update_dock(&app, &items, auto_hides, delay, current.as_deref())
}

#[tauri::command]
fn web_action(app: AppHandle, services: State<Services>, id: String, action: String) {
    match action.as_str() {
        "unload" => web::unload(&app, &id),
        "browser" => web::open_in_browser(&id, services.find(&id).and_then(|s| s.url)),
        "copy" => web::copy_address(&id, services.find(&id).and_then(|s| s.url)),
        _ => web::action(&id, &action),
    }
}

#[tauri::command]
fn ui_focus(app: AppHandle) {
    web::focus_ui(&app)
}

#[tauri::command]
fn web_focus(app: AppHandle, id: String) {
    web::focus_page(&app, &id)
}

#[tauri::command]
fn toast(app: AppHandle, text: String) -> Result<(), String> {
    web::show_toast(&app, &text)
}

/// Un téléchargement en cours serait coupé par une relance.
#[tauri::command]
fn downloading() -> bool {
    web::downloading()
}

/// Miniature de la page (PNG en `data:`), gardée en mémoire seulement.
#[tauri::command]
async fn web_snapshot(app: AppHandle, id: String) -> Option<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || web::snapshot(&id, tx)).ok()?;
    tauri::async_runtime::spawn_blocking(move || rx.recv_timeout(Duration::from_secs(2)).ok().flatten())
        .await
        .ok()
        .flatten()
}

/// Le service répond-il ? Une requête GET par `curl`, dont le contenu est jeté.
/// Un échec est revérifié une fois avant d'être annoncé.
#[tauri::command]
async fn probe(app: AppHandle, id: String) -> Option<Availability> {
    let service = app.state::<Services>().find(&id)?;
    let url = service.url?;
    let self_signed = service.config.allows_self_signed_certificate;
    tauri::async_runtime::spawn_blocking(move || {
        let attempt = || {
            let mut curl = Command::new("/usr/bin/curl");
            curl.args(["-s", "-o", "/dev/null", "--max-time", "6"]);
            curl.args(["-w", "%{http_code} %{time_starttransfer}"]);
            if self_signed {
                curl.arg("-k");
            }
            curl.arg("--").arg(&url);
            curl.output()
                .ok()
                .map(|o| availability_from_curl(o.status.code(), &String::from_utf8_lossy(&o.stdout)))
        };
        match attempt() {
            Some(Availability::Offline { .. }) => {
                std::thread::sleep(std::time::Duration::from_secs(2));
                attempt()
            }
            result => result,
        }
    })
    .await
    .ok()
    .flatten()
}

/// Les raccourcis passent par les menus natifs : ils marchent même quand le clavier est dans une page.
fn build_menu(app: &AppHandle, services: &[Service]) -> tauri::Result<Menu<tauri::Wry>> {
    let item = |id: &str, label: &str, accelerator: &str| {
        MenuItemBuilder::with_id(id, label).accelerator(accelerator).build(app)
    };

    let app_menu = SubmenuBuilder::new(app, "LabPanel")
        .item(&MenuItemBuilder::with_id("about", &tr("À propos de LabPanel")).build(app)?)
        .item(&MenuItemBuilder::with_id("updates", &tr("Rechercher les mises à jour…")).build(app)?)
        .separator()
        .item(&item("settings", &tr("Réglages…"), "CmdOrCtrl+,")?)
        .separator()
        .hide_with_text(tr("Masquer LabPanel"))
        .hide_others_with_text(tr("Masquer les autres"))
        .show_all_with_text(tr("Tout afficher"))
        .separator()
        .quit_with_text(tr("Quitter LabPanel"))
        .build()?;
    let edit = SubmenuBuilder::new(app, &tr("Édition"))
        .undo_with_text(tr("Annuler|menu"))
        .redo_with_text(tr("Rétablir|menu"))
        .separator()
        .cut_with_text(tr("Couper"))
        .copy_with_text(tr("Copier"))
        .paste_with_text(tr("Coller"))
        .select_all_with_text(tr("Tout sélectionner"))
        .build()?;
    let bar = |mode: &str, label: &str| {
        CheckMenuItemBuilder::with_id(format!("bar:{mode}"), label)
            .checked(bar_mode(app) == mode)
            .build(app)
    };
    let view = SubmenuBuilder::new(app, &tr("Présentation"))
        .item(&bar("icons", &tr("Barre en icônes"))?)
        .item(&bar("names", &tr("Barre avec les noms"))?)
        .item(&bar("dock", &tr("Dock en bas"))?)
        .separator()
        .item(&item("reload", &tr("Recharger la page"), "CmdOrCtrl+R")?)
        .item(&item(
            "home",
            &tr("Revenir à l'accueil du service"),
            "CmdOrCtrl+Shift+H",
        )?)
        .item(&item(
            "reload-origin",
            &tr("Recharger sans le cache"),
            "CmdOrCtrl+Shift+R",
        )?)
        .item(&item("back", &tr("Page précédente"), "CmdOrCtrl+[")?)
        .item(&item("forward", &tr("Page suivante"), "CmdOrCtrl+]")?)
        .item(&item("fill", &tr("Remplir l'identifiant"), "CmdOrCtrl+Alt+L")?)
        .separator()
        .item(&item("zoom-in", &tr("Agrandir"), "CmdOrCtrl+=")?)
        .item(&item("zoom-out", &tr("Réduire"), "CmdOrCtrl+-")?)
        .item(&item("zoom-reset", &tr("Taille réelle"), "CmdOrCtrl+0")?)
        .separator()
        .item(&item("browser", &tr("Ouvrir dans le navigateur"), "CmdOrCtrl+Alt+O")?)
        .item(&item("copy", &tr("Copier l'adresse"), "CmdOrCtrl+Shift+C")?)
        .build()?;

    // Sans raccourci (`none`), l'entrée reste au menu et la touche revient à la page.
    let with_keys = |id: &str, label: &str, keys: String| {
        let mut entry = MenuItemBuilder::with_id(id, label);
        if keys != "none" {
            entry = entry.accelerator(keys);
        }
        entry.build(app)
    };
    let mut menu = SubmenuBuilder::new(app, &tr("Services"))
        .item(&with_keys("switcher", &tr("Aller à…"), shortcut(app, SWITCHER))?)
        .item(&with_keys("plan", &tr("Le Plan"), shortcut(app, PLAN))?)
        .item(&item("recent-next", &tr("Service récent suivant"), "Ctrl+Tab")?)
        .item(&item(
            "recent-previous",
            &tr("Service récent précédent"),
            "Ctrl+Shift+Tab",
        )?)
        .item(&item("unsplit", &tr("Fermer la vue côte à côte"), "CmdOrCtrl+Shift+W")?)
        .separator();
    let configured = services.iter().filter(|s| s.is_visible && s.url.is_some());
    for (index, service) in configured.take(9).enumerate() {
        let entry = item(
            &format!("go:{}", service.id),
            &service.name,
            &format!("CmdOrCtrl+{}", index + 1),
        )?;
        menu = menu.item(&entry);
    }
    let services_menu = menu.build()?;
    // ⌘W ferme aussi les fenêtres surgissantes (console noVNC…).
    let window = SubmenuBuilder::new(app, &tr("Fenêtre"))
        .minimize_with_text(tr("Placer dans le Dock"))
        .close_window_with_text(tr("Fermer|menu"))
        .build()?;

    Menu::with_items(app, &[&app_menu, &edit, &view, &services_menu, &window])
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .on_window_event(|window, event| {
            // Retour sur l'app : l'interface revérifie la disponibilité sans attendre la minute.
            if let tauri::WindowEvent::Focused(true) = event {
                let _ = window.emit("active", ());
            }
            // Fermer la fenêtre masque l'app, comme la version Swift : les pages restent en vie
            // et le Dock la fait revenir.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    if let Err(error) = window.app_handle().hide() {
                        eprintln!("LabPanel non masqué : {error}");
                    }
                }
            }
        })
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updates::Pending::default())
        .setup(|app| {
            // Les réglages de la version Swift sont repris tant qu'ils n'ont pas été changés ici.
            for (name, value) in swift_choices(&settings::swift_preferences()) {
                if config_file(app.handle(), name).is_some_and(|path| !path.exists()) {
                    if let Err(error) = save(app.handle(), name, value.as_bytes()) {
                        eprintln!("Réglage « {name} » non repris : {error}");
                    }
                }
            }
            // Avant les menus.
            web::language::apply();
            let services = load_services(app.handle());
            app.manage(Services(Mutex::new(services)));
            app.manage(certificates::Certificates::load(app.handle()));
            let menu = build_menu(app.handle(), &app.state::<Services>().list())?;
            app.set_menu(menu)?;
            apply_appearance(app.handle());
            web::watch_control_key(app.handle());
            watch_inactive_tabs(app.handle().clone());
            updates::remind(app.handle().clone());
            if let Err(error) = web::restore_frame(app.handle()) {
                eprintln!("Place de la fenêtre non rétablie : {error}");
            }
            Ok(())
        })
        .on_menu_event(|app, event| {
            let id = event.id().0.as_str();
            match id.strip_prefix("bar:") {
                Some(mode) => {
                    if let Err(error) = save(app, "bar", mode.as_bytes()).and_then(|()| refresh_menu(app)) {
                        eprintln!("Choix de la barre non enregistré : {error}");
                    }
                    let _ = app.emit("bar", mode);
                }
                None => {
                    let _ = app.emit("menu", id);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            startup,
            set_choice,
            set_shortcut,
            set_language,
            updates::update_check,
            updates::update_install,
            updates::update_relaunch,
            certificates::trust_certificate,
            downloading,
            toast,
            open_link,
            save_service,
            add_service,
            remove_service,
            reset_services,
            web_forget,
            complete_address,
            credential_username,
            credential_save,
            credential_delete,
            symbol_icon,
            file_icon,
            choose_icon,
            reorder,
            overflow_menu,
            tab_menu,
            web_layout,
            dock_update,
            web_action,
            web_snapshot,
            ui_focus,
            web_focus,
            probe
        ])
        .build(tauri::generate_context!())
        .expect("impossible de lancer LabPanel")
        .run(|app, event| match event {
            tauri::RunEvent::ExitRequested { code, .. } => relaunch::exit_requested(code),
            // En dernier : ce que LabPanel enregistrerait en quittant doit passer avant.
            tauri::RunEvent::Exit => relaunch::on_exit(app),
            _ => {}
        });
}
