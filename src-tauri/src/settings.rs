//! Lecture des préférences de la version Swift (`UserDefaults`), jamais modifiées.

use labpanel_core::{parse_services, StoredService};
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

/// Délai de déchargement choisi dans la version Swift, en minutes.
pub fn unload_minutes() -> Option<isize> {
    let value = defaults()?.objectForKey(&NSString::from_str("tabs.unloadAfterMinutes"))?;
    Some(value.downcast::<NSNumber>().ok()?.integerValue())
}

/// Identifiant d'un nouveau service, au format de Swift (UUID en majuscules).
pub fn new_id() -> String {
    NSUUID::UUID().UUIDString().to_string()
}
