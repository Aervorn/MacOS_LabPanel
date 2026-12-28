//! Langue de LabPanel : celle du Mac, ou celle imposée par la clé `AppleLanguages` de l'app,
//! la même que la version Swift. macOS la lit au lancement pour ses propres fenêtres.

use labpanel_core::{i18n, tr};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::AnyThread;
use objc2_foundation::{NSArray, NSBundle, NSGlobalDomain, NSString, NSUserDefaults};

const DOMAIN: &str = "io.github.aervorn.labpanel";
const KEY: &str = "AppleLanguages";

fn defaults() -> Option<Retained<NSUserDefaults>> {
    // Comme pour les réglages importés : avec `tauri dev`, il faut nommer le domaine.
    let bundled = NSBundle::mainBundle()
        .bundleIdentifier()
        .is_some_and(|id| id.to_string() == DOMAIN);
    if bundled {
        Some(NSUserDefaults::standardUserDefaults())
    } else {
        NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(&NSString::from_str(DOMAIN)))
    }
}

/// Les langues inscrites dans un domaine de préférences, sans les valeurs héritées des autres.
fn languages(domain: &NSString) -> Vec<String> {
    let value = NSUserDefaults::standardUserDefaults()
        .persistentDomainForName(domain)
        .and_then(|values| values.objectForKey(&NSString::from_str(KEY)));
    let Some(list) = value.and_then(|v| v.downcast::<NSArray>().ok()) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|item: Retained<AnyObject>| item.downcast::<NSString>().ok())
        .map(|code| code.to_string())
        .collect()
}

/// Le réglage : `system`, `fr` ou `en`.
pub fn choice() -> &'static str {
    match languages(&NSString::from_str(DOMAIN)).first().and_then(|c| c.get(..2)) {
        Some("fr") => "fr",
        Some("en") => "en",
        _ => "system",
    }
}

/// Applique la langue réglée aux menus et aux dialogues de LabPanel, et la renvoie (`fr` ou `en`).
pub fn apply() -> &'static str {
    let forced = choice();
    let system = languages(unsafe { NSGlobalDomain });
    let lang = i18n::resolve((forced != "system").then_some(forced), &system);
    i18n::set_language(lang);
    lang
}

pub fn set(choice: &str) -> Result<&'static str, String> {
    let defaults = defaults().ok_or_else(|| tr("Dossier des réglages introuvable."))?;
    let key = NSString::from_str(KEY);
    match choice {
        "system" => defaults.removeObjectForKey(&key),
        "fr" | "en" => {
            let list = NSArray::from_retained_slice(&[NSString::from_str(choice)]);
            unsafe { defaults.setObject_forKey(Some(&list), &key) };
        }
        _ => return Err(tr("Réglage inconnu.")),
    }
    Ok(apply())
}
