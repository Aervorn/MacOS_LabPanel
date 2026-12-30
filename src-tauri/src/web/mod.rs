//! Les pages des services : une WKWebView par service, posée au-dessus de la page de l'habillage.
//! Tout s'exécute sur le fil principal ; l'état vit donc dans un `thread_local`.

mod delegate;
mod dialogs;
pub mod dock;
pub mod images;
pub mod keychain;
pub mod language;
mod toast;

use base64::Engine;
use block2::RcBlock;
use delegate::Delegate;
use labpanel_core::{should_unload, tr, Service};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{AnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAutoresizingMaskOptions, NSBitmapImageFileType, NSBitmapImageRep, NSEvent, NSEventMask, NSEventModifierFlags,
    NSImage, NSPasteboard, NSPasteboardTypeString, NSResponder, NSWindow, NSWorkspace,
};
use objc2_foundation::{
    NSDate, NSDictionary, NSError, NSNumber, NSPoint, NSRect, NSSize, NSString, NSURLRequest, NSURL, NSUUID,
};
use objc2_web_kit::{
    WKContentWorld, WKSnapshotConfiguration, WKUserScript, WKUserScriptInjectionTime, WKWebView,
    WKWebViewConfiguration, WKWebsiteDataStore,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ptr::NonNull;
use std::sync::mpsc::Sender;
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager};

const AUTOFILL_JS: &str = include_str!("autofill.js");
const AUTOFILL_WORLD: &str = "LabPanelAutofill";
const AUTOFILL_HANDLER: &str = "labpanelAutofill";
const DARKEN_JS: &str = include_str!("darken.js");
const DARKEN_WORLD: &str = "LabPanelDarken";
const ZIGBEE2MQTT_JS: &str = include_str!("zigbee2mqtt.js");
const FIXES_WORLD: &str = "LabPanelFixes";

/// Emplacement d'une page, en points depuis le coin haut gauche de la fenêtre (pixels CSS).
#[derive(serde::Deserialize)]
pub struct Pane {
    id: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

struct Session {
    view: Retained<WKWebView>,
    /// WebKit ne retient pas ses délégués : la session s'en charge.
    delegate: Retained<Delegate>,
    /// Dernier moment où la page était à l'écran.
    last_shown: Cell<Instant>,
}

thread_local! {
    static SESSIONS: RefCell<HashMap<String, Session>> = RefCell::new(HashMap::new());
    /// Pour chaque onglet déchargé : la page où il en était, et l'accueil du service à ce moment-là.
    static UNLOADED: RefCell<HashMap<String, (String, Option<String>)>> = RefCell::new(HashMap::new());
    /// Services à l'écran, même cachés sous les réglages ou le Plan : jamais déchargés.
    static KEPT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Annonce à l'habillage ce qu'est devenue une page : `unloaded` (rouvrable), `closed` ou `restored`.
#[derive(Clone, serde::Serialize)]
struct Unloaded<'a> {
    id: &'a str,
    state: &'static str,
}

fn main_thread() -> MainThreadMarker {
    MainThreadMarker::new().expect("WebKit s'utilise sur le fil principal")
}

fn with_session<T>(id: &str, f: impl FnOnce(&Session) -> T) -> Option<T> {
    SESSIONS.with(|s| s.borrow().get(id).map(f))
}

fn ns_window(app: &AppHandle) -> Result<&'static NSWindow, String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| tr("Fenêtre introuvable."))?;
    let pointer = window.ns_window().map_err(|e| e.to_string())?;
    // La fenêtre principale vit aussi longtemps que l'app.
    Ok(unsafe { &*(pointer as *const NSWindow) })
}

/// La fenêtre reprend la taille et la place qu'elle avait, et AppKit les retient désormais.
pub fn restore_frame(app: &AppHandle) -> Result<(), String> {
    let window = ns_window(app)?;
    // Un nom à nous : l'identifiant, donc les préférences, est le même que celui de la version Swift.
    let name = NSString::from_str("LabPanelTauriMain");
    window.setFrameUsingName(&name);
    window.setFrameAutosaveName(&name);
    Ok(())
}

pub fn downloading() -> bool {
    SESSIONS.with(|s| s.borrow().values().any(|session| session.delegate.is_downloading()))
}

/// Place ou retire le dock natif.
pub fn update_dock(
    app: &AppHandle,
    items: &[dock::Item],
    auto_hides: bool,
    delay: f64,
    current: Option<&str>,
) -> Result<(), String> {
    let content = ns_window(app)?
        .contentView()
        .ok_or_else(|| tr("Fenêtre introuvable."))?;
    dock::update(app, &content, items, auto_hides, delay, current);
    toast::raise(&content);
    Ok(())
}

/// Message bref, par-dessus les pages ; vide, le retire.
pub fn show_toast(app: &AppHandle, text: &str) -> Result<(), String> {
    let content = ns_window(app)?
        .contentView()
        .ok_or_else(|| tr("Fenêtre introuvable."))?;
    toast::show(&content, text);
    Ok(())
}

/// Affiche les pages demandées à leur place (créées au premier affichage) et masque les autres.
pub fn layout(app: &AppHandle, services: &[Service], panes: &[Pane], keep: Vec<String>) -> Result<(), String> {
    let mtm = main_thread();
    let window = ns_window(app)?;
    let content = window.contentView().ok_or_else(|| tr("Fenêtre introuvable."))?;
    let height = content.bounds().size.height;
    let flipped = content.isFlipped();

    SESSIONS.with(|sessions| {
        for (id, session) in sessions.borrow().iter() {
            // Datée au moment où elle quitte l'écran.
            if !session.view.isHidden() || keep.contains(id) {
                session.last_shown.set(Instant::now());
            }
            if !panes.iter().any(|p| &p.id == id) {
                session.view.setHidden(true);
            }
        }
    });

    KEPT.with(|k| *k.borrow_mut() = keep);

    for pane in panes {
        let y = if flipped { pane.y } else { height - pane.y - pane.height };
        let frame = NSRect::new(NSPoint::new(pane.x, y), NSSize::new(pane.width, pane.height));
        let existing = with_session(&pane.id, |s| s.view.clone());
        let view = match existing {
            Some(view) => view,
            None => {
                let Some(service) = services.iter().find(|s| s.id == pane.id) else {
                    continue;
                };
                // Un onglet déchargé reprend à sa page, sauf si l'adresse du service a changé.
                let resume = UNLOADED.with(|u| u.borrow_mut().remove(&pane.id));
                let session = create(app, service, frame, mtm)?;
                let page = resume
                    .as_ref()
                    .filter(|(_, home)| *home == service.url)
                    .map(|(page, _)| page.as_str());
                if let Some(url) = page.or(service.url.as_deref()) {
                    load(&session.view, url);
                }
                if resume.is_some() {
                    let _ = app.emit(
                        "unloaded",
                        Unloaded {
                            id: &pane.id,
                            state: "restored",
                        },
                    );
                }
                let view = session.view.clone();
                content.addSubview(&view);
                dock::raise(&content);
                toast::raise(&content);
                SESSIONS.with(|s| s.borrow_mut().insert(pane.id.clone(), session));
                view
            }
        };
        with_session(&pane.id, |s| s.last_shown.set(Instant::now()));
        view.setFrame(frame);
        view.setHidden(false);
        // Une seule page : elle suit la fenêtre pendant qu'on la redimensionne.
        let mask = if panes.len() == 1 {
            NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable
        } else {
            NSAutoresizingMaskOptions::ViewHeightSizable
        };
        view.setAutoresizingMask(mask);
    }
    Ok(())
}

fn create(app: &AppHandle, service: &Service, frame: NSRect, mtm: MainThreadMarker) -> Result<Session, String> {
    if service.url.is_none() {
        return Err(tr("Ce service n'a pas d'adresse."));
    }
    let delegate = Delegate::new(app.clone(), service.clone(), mtm);

    let configuration = unsafe { WKWebViewConfiguration::new(mtm) };
    unsafe {
        // Un stockage par service, au même identifiant que la version Swift : les connexions suivent.
        let uuid = NSUUID::initWithUUIDString(NSUUID::alloc(), &NSString::from_str(&service.id))
            .ok_or_else(|| tr("Service introuvable."))?;
        configuration.setWebsiteDataStore(&WKWebsiteDataStore::dataStoreForIdentifier(&uuid, mtm));
        configuration.setApplicationNameForUserAgent(Some(&NSString::from_str("Version/26.0 Safari/605.1.15")));
        configuration.preferences().setElementFullscreenEnabled(true);
        configuration
            .preferences()
            .setJavaScriptCanOpenWindowsAutomatically(true);

        // Connexion automatique, dans un monde JavaScript que la page ne voit pas.
        let world = WKContentWorld::worldWithName(&NSString::from_str(AUTOFILL_WORLD), mtm);
        let controller = configuration.userContentController();
        controller.addScriptMessageHandlerWithReply_contentWorld_name(
            ProtocolObject::from_ref(&*delegate),
            &world,
            &NSString::from_str(AUTOFILL_HANDLER),
        );
        let script = WKUserScript::initWithSource_injectionTime_forMainFrameOnly_inContentWorld(
            WKUserScript::alloc(mtm),
            &NSString::from_str(AUTOFILL_JS),
            WKUserScriptInjectionTime::AtDocumentEnd,
            false,
            &world,
        );
        controller.addUserScript(&script);

        if service.kind == "zigbee2mqtt" {
            // Dans un monde à part, comme l'assombrissement.
            let world = WKContentWorld::worldWithName(&NSString::from_str(FIXES_WORLD), mtm);
            let script = WKUserScript::initWithSource_injectionTime_forMainFrameOnly_inContentWorld(
                WKUserScript::alloc(mtm),
                &NSString::from_str(ZIGBEE2MQTT_JS),
                WKUserScriptInjectionTime::AtDocumentEnd,
                true,
                &world,
            );
            controller.addUserScript(&script);
        }

        if service.darkens {
            // Dans un monde à part : la politique de sécurité de la page ne bloque pas le style.
            let world = WKContentWorld::worldWithName(&NSString::from_str(DARKEN_WORLD), mtm);
            let script = WKUserScript::initWithSource_injectionTime_forMainFrameOnly_inContentWorld(
                WKUserScript::alloc(mtm),
                &NSString::from_str(DARKEN_JS),
                WKUserScriptInjectionTime::AtDocumentEnd,
                true,
                &world,
            );
            controller.addUserScript(&script);
        }
    }

    let view = unsafe { WKWebView::initWithFrame_configuration(WKWebView::alloc(mtm), frame, &configuration) };
    unsafe {
        view.setNavigationDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        view.setUIDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        view.setAllowsBackForwardNavigationGestures(true);
        view.setAllowsMagnification(true);
        view.setInspectable(true);
        view.setPageZoom(service.zoom);
    }
    delegate.set_main(&view);
    Ok(Session {
        view,
        delegate,
        last_shown: Cell::new(Instant::now()),
    })
}

fn load(view: &WKWebView, url: &str) {
    if let Some(url) = NSURL::URLWithString(&NSString::from_str(url)) {
        unsafe { view.loadRequest(&NSURLRequest::requestWithURL(&url)) };
    }
}

/// Appelle une fonction du script de connexion automatique, dans son monde isolé.
fn call_autofill(view: &WKWebView, call: &str, mtm: MainThreadMarker) {
    let script = format!("window.__labpanelAutofill && window.__labpanelAutofill.{call}; true");
    unsafe {
        let world = WKContentWorld::worldWithName(&NSString::from_str(AUTOFILL_WORLD), mtm);
        view.evaluateJavaScript_inFrame_inContentWorld_completionHandler(
            &NSString::from_str(&script),
            None,
            &world,
            None,
        );
    }
}

pub fn action(id: &str, action: &str) {
    let mtm = main_thread();
    let Some((view, delegate)) = with_session(id, |s| (s.view.clone(), s.delegate.clone())) else {
        return;
    };
    unsafe {
        match action {
            "reload" if view.URL().is_some() && delegate.has_loaded() => {
                view.reload();
            }
            "reload" | "home" => {
                if let Some(url) = delegate.home() {
                    load(&view, &url);
                }
            }
            "reload-origin" if view.URL().is_some() && delegate.has_loaded() => {
                view.reloadFromOrigin();
            }
            "back" => {
                view.goBack();
            }
            "forward" => {
                view.goForward();
            }
            "fill" => call_autofill(&view, "run(true)", mtm),
            _ => {}
        }
    }
}

/// L'adresse de la page affichée, ou à défaut l'accueil du service.
fn page_url(id: &str, home: Option<String>) -> Option<Retained<NSURL>> {
    let shown = with_session(id, |s| s.view.clone()).and_then(|view| unsafe { view.URL() });
    shown.or_else(|| NSURL::URLWithString(&NSString::from_str(&home?)))
}

/// Ouvre la page dans le navigateur par défaut.
pub fn open_in_browser(id: &str, home: Option<String>) {
    let url = page_url(id, home).filter(|url| {
        url.scheme()
            .is_some_and(|s| ["http", "https"].contains(&s.to_string().as_str()))
    });
    if let Some(url) = url {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}

/// Copie l'adresse de la page dans le presse-papiers.
pub fn copy_address(id: &str, home: Option<String>) {
    let Some(address) = page_url(id, home).and_then(|url| url.absoluteString()) else {
        return;
    };
    let pasteboard = NSPasteboard::generalPasteboard();
    pasteboard.clearContents();
    pasteboard.setString_forType(&address, unsafe { NSPasteboardTypeString });
}

/// Ferme la page d'un service ; elle sera recréée à son prochain affichage.
pub fn close(id: &str) {
    UNLOADED.with(|u| u.borrow_mut().remove(id));
    let Some(session) = SESSIONS.with(|s| s.borrow_mut().remove(id)) else {
        return;
    };
    session.delegate.retire();
    unsafe {
        session.view.setNavigationDelegate(None);
        session.view.setUIDelegate(None);
        // Le contrôleur retient le délégué : on le détache pour tout libérer.
        session
            .view
            .configuration()
            .userContentController()
            .removeAllScriptMessageHandlers();
    }
    session.view.removeFromSuperview();
}

/// Libère la mémoire d'une page, qui se rouvrira au même endroit. Épargnées : une page qui charge,
/// qui télécharge, ou qui a une fenêtre ouverte (console…).
pub fn unload(app: &AppHandle, id: &str) {
    let Some((view, delegate)) = with_session(id, |s| (s.view.clone(), s.delegate.clone())) else {
        return;
    };
    if unsafe { view.isLoading() } || delegate.is_busy() {
        return;
    }
    // Une page jamais affichée (en erreur) repartira simplement de l'accueil.
    let home = delegate.home();
    let page = delegate.has_loaded().then(|| {
        unsafe { view.URL() }
            .and_then(|url| url.absoluteString())
            .map(|url| url.to_string())
            .filter(|url| url.starts_with("http://") || url.starts_with("https://"))
            .or_else(|| home.clone())
    });
    close(id);
    let state = match page.flatten() {
        Some(page) => {
            UNLOADED.with(|u| u.borrow_mut().insert(id.to_string(), (page, home)));
            "unloaded"
        }
        None => "closed",
    };
    let _ = app.emit("unloaded", Unloaded { id, state });
}

/// Décharge les onglets restés en arrière-plan plus de `delay_minutes`, sauf ceux de `exempt`.
pub fn unload_inactive(app: &AppHandle, delay_minutes: u64, urgent: bool, exempt: &[String]) {
    let kept = KEPT.with(|k| k.borrow().clone());
    let idle: Vec<String> = SESSIONS.with(|sessions| {
        sessions
            .borrow()
            .iter()
            .filter(|(id, s)| {
                s.view.isHidden()
                    && !kept.contains(id)
                    && !exempt.contains(id)
                    && should_unload(s.last_shown.get().elapsed().as_secs(), delay_minutes, urgent)
            })
            .map(|(id, _)| id.clone())
            .collect()
    });
    for id in idle {
        unload(app, &id);
    }
}

/// Applique des réglages qui ne demandent pas de recréer la page.
pub fn update(service: &Service) {
    if let Some((view, delegate)) = with_session(&service.id, |s| (s.view.clone(), s.delegate.clone())) {
        unsafe { view.setPageZoom(service.zoom) };
        let mode = delegate.update(service.clone());
        // Un nouveau mode vaut tout de suite pour la page ouverte.
        if mode != service.auto_login {
            call_autofill(&view, "start()", main_thread());
        }
    }
}

pub fn credentials_changed(id: &str) {
    if let Some((view, delegate)) = with_session(id, |s| (s.view.clone(), s.delegate.clone())) {
        delegate.forget_credential();
        call_autofill(&view, "start()", main_thread());
    }
}

/// Ferme la page et efface cookies et données du service (déconnexion).
pub fn forget(id: &str) {
    let mtm = main_thread();
    close(id);
    let Some(uuid) = NSUUID::initWithUUIDString(NSUUID::alloc(), &NSString::from_str(id)) else {
        return;
    };
    unsafe {
        let store = WKWebsiteDataStore::dataStoreForIdentifier(&uuid, mtm);
        let types = WKWebsiteDataStore::allWebsiteDataTypes(mtm);
        let done = RcBlock::new(|| {});
        store.removeDataOfTypes_modifiedSince_completionHandler(&types, &NSDate::distantPast(), &done);
    }
}

/// Rend le clavier à la page de l'habillage (Plan, bascule ⌃⇥).
pub fn focus_ui(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let app = app.clone();
    let _ = window.with_webview(move |platform| {
        if let Ok(window) = ns_window(&app) {
            let responder = unsafe { &*(platform.inner() as *const NSResponder) };
            window.makeFirstResponder(Some(responder));
        }
    });
}

/// Rend le clavier à la page d'un service.
pub fn focus_page(app: &AppHandle, id: &str) {
    if let (Ok(window), Some(view)) = (ns_window(app), with_session(id, |s| s.view.clone())) {
        window.makeFirstResponder(Some(&view));
    }
}

/// Capture la page affichée ; répond par `tx` quand WebKit a fini.
pub fn snapshot(id: &str, tx: Sender<Option<String>>) {
    let mtm = main_thread();
    let Some(view) = with_session(id, |s| s.view.clone()) else {
        let _ = tx.send(None);
        return;
    };
    let configuration = unsafe { WKSnapshotConfiguration::new(mtm) };
    unsafe { configuration.setSnapshotWidth(Some(&NSNumber::numberWithDouble(520.0))) };
    let done = RcBlock::new(move |image: *mut NSImage, _error: *mut NSError| {
        let png = unsafe { image.as_ref() }.and_then(png_data_url);
        let _ = tx.send(png);
    });
    unsafe { view.takeSnapshotWithConfiguration_completionHandler(Some(&configuration), &done) };
}

pub(crate) fn png_data_url(image: &NSImage) -> Option<String> {
    let tiff = image.TIFFRepresentation()?;
    let bitmap = NSBitmapImageRep::imageRepWithData(&tiff)?;
    let properties = NSDictionary::<NSString, AnyObject>::new();
    let png = unsafe { bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &properties) }?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(png.to_vec());
    Some(format!("data:image/png;base64,{encoded}"))
}

/// Signale le relâchement de ⌃, qui valide la bascule ⌃⇥, quel que soit l'endroit où est le clavier.
pub fn watch_control_key(app: &AppHandle) {
    let app = app.clone();
    let handler = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
        let flags = unsafe { event.as_ref() }.modifierFlags();
        if !flags.contains(NSEventModifierFlags::Control) {
            let _ = app.emit("control-released", ());
        }
        event.as_ptr()
    });
    // Le guetteur reste en place jusqu'à la fermeture de l'app.
    let monitor = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::FlagsChanged, &handler) };
    std::mem::forget(monitor);
}
