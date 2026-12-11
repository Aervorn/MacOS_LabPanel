//! Lecture des préférences de la version Swift (`UserDefaults`), jamais modifiées.

use labpanel_core::{parse_services, StoredService, SwiftPreferences};
use objc2::rc::Retained;
use objc2::AnyThread;
use objc2_foundation::{NSBundle, NSNumber, NSString, NSUserDefaults, NSUUID};

const DOMAIN: &str = "io.github.aervorn.labpanel";

fn defaults() -> Option<Retained<NSUserDefaults>> {
    // Dans l'app empaquetée, ce sont les préférences standard ; avec `tauri dev`, il faut nommer le domaine.
    let bundled = NSBundle::mainBundle()
        .bundleIdentifier()
        .is_some_and(|id| id.to_string() == DOMAIN);
    if bundled {
        Some(NSUserDefaults::standardUserDefaults())
    } else {
        NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(&NSString::from_str(DOMAIN)))
    }
}

/// Les services de la version Swift, importés au premier lancement.
pub fn swift_services() -> Vec<StoredService> {
    let Some(data) = defaults().and_then(|d| d.dataForKey(&NSString::from_str("services.v1"))) else {
        return Vec::new();
    };
    parse_services(&data.to_vec()).unwrap_or_else(|error| {
        eprintln!("Réglages illisibles : {error}");
        Vec::new()
    })
}

pub fn selected() -> Option<String> {
    defaults()?
        .stringForKey(&NSString::from_str("services.selected"))
        .map(|s| s.to_string())
}

/// Les réglages généraux de la version Swift, repris tant qu'on ne les a pas changés ici.
pub fn swift_preferences() -> SwiftPreferences {
    let Some(defaults) = defaults() else {
        return SwiftPreferences::default();
    };
    let value = |key: &str| defaults.objectForKey(&NSString::from_str(key));
    let text = |key: &str| Some(value(key)?.downcast::<NSString>().ok()?.to_string());
    let number = |key: &str| Some(value(key)?.downcast::<NSNumber>().ok()?);
    // Le raccourci est rangé en données JSON, ou en texte `none`.
    let shortcut = defaults
        .dataForKey(&NSString::from_str("quickSwitcher.shortcut"))
        .and_then(|data| String::from_utf8(data.to_vec()).ok());
    SwiftPreferences {
        appearance: text("appearance.mode"),
        availability: number("availability.enabled").map(|n| n.boolValue()),
        navigation: text("navigation.style"),
        all_names: number("navigation.capsule.allNames").map(|n| n.boolValue()),
        dock_auto_hides: number("navigation.dock.autoHide").map(|n| n.boolValue()),
        unload_minutes: number("tabs.unloadAfterMinutes").map(|n| n.integerValue() as i64),
        switcher_shortcut: shortcut.or_else(|| text("quickSwitcher.shortcut")),
        automatic_updates: number("SUEnableAutomaticChecks").map(|n| n.boolValue()),
    }
}

/// Identifiant d'un nouveau service, au format de Swift (UUID en majuscules).
pub fn new_id() -> String {
    NSUUID::UUID().UUIDString().to_string()
}
