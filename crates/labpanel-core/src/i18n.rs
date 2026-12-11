//! Textes de l'interface native. Écrits en français dans le code, comme dans la version Swift ;
//! l'anglais vient de `en.json`, partagé avec l'interface web.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

static ENGLISH: AtomicBool = AtomicBool::new(false);

/// Langue à utiliser : celle imposée, sinon la première des langues du Mac que LabPanel connaît,
/// et l'anglais pour les autres.
pub fn resolve(forced: Option<&str>, preferred: &[String]) -> &'static str {
    let known = |code: &str| match code.get(..2) {
        Some("fr") => Some("fr"),
        Some("en") => Some("en"),
        _ => None,
    };
    forced
        .and_then(known)
        .or_else(|| preferred.iter().find_map(|code| known(code)))
        .unwrap_or("en")
}

pub fn set_language(lang: &str) {
    ENGLISH.store(lang == "en", Ordering::Relaxed);
}

/// Le texte dans la langue choisie. `texte|contexte` distingue deux sens d'un même mot français.
pub fn tr(french: &str) -> String {
    translate(french, ENGLISH.load(Ordering::Relaxed))
}

fn translate(french: &str, english: bool) -> String {
    static TABLE: OnceLock<HashMap<String, String>> = OnceLock::new();
    if english {
        let table = TABLE.get_or_init(|| serde_json::from_str(include_str!("en.json")).expect("en.json valide"));
        if let Some(text) = table.get(french) {
            return text.clone();
        }
    }
    french.split('|').next().unwrap_or(french).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_choice() {
        let mac = |codes: &[&str]| codes.iter().map(|c| c.to_string()).collect::<Vec<_>>();
        assert_eq!(resolve(None, &mac(&["fr-FR", "en-FR"])), "fr");
        assert_eq!(resolve(None, &mac(&["de-DE", "en-US"])), "en");
        assert_eq!(resolve(None, &mac(&["de-DE"])), "en");
        assert_eq!(resolve(Some("fr"), &mac(&["en-US"])), "fr");
        assert_eq!(resolve(Some("de"), &mac(&["fr-FR"])), "fr");
    }

    #[test]
    fn translation() {
        assert_eq!(translate("Quitter LabPanel", true), "Quit LabPanel");
        assert_eq!(translate("Rétablir|menu", true), "Redo");
        assert_eq!(translate("Rétablir|menu", false), "Rétablir");
        assert_eq!(translate("inconnu", true), "inconnu");
    }
}
