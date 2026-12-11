//! Identifiants des services dans le trousseau, aux mêmes éléments que la version Swift :
//! compte = UUID du service, nom d'utilisateur dans l'attribut générique (`gena`).

use core_foundation::base::{CFType, TCFType};
use core_foundation::data::CFData;
use core_foundation::dictionary::CFDictionary;
use core_foundation::string::{CFString, CFStringRef};
use labpanel_core::tr;
use security_framework::base::Error;
use security_framework::item::{ItemClass, ItemSearchOptions};
use security_framework::passwords::{delete_generic_password, get_generic_password};
use security_framework_sys::item::{
    kSecAttrAccount, kSecAttrDescription, kSecAttrLabel, kSecAttrService, kSecClass, kSecClassGenericPassword,
    kSecValueData,
};
use security_framework_sys::keychain_item::{SecItemAdd, SecItemUpdate};

const SERVICE: &str = "io.github.aervorn.labpanel.login";
const NOT_FOUND: i32 = -25300;

#[cfg_attr(target_os = "macos", link(name = "Security", kind = "framework"))]
extern "C" {
    static kSecAttrGeneric: CFStringRef;
}

fn account(service_id: &str) -> String {
    service_id.to_uppercase()
}

/// Nom d'utilisateur enregistré, sans lire le mot de passe. `None` : rien dans le trousseau.
pub fn username(service_id: &str) -> Option<String> {
    let found = ItemSearchOptions::new()
        .class(ItemClass::generic_password())
        .service(SERVICE)
        .account(&account(service_id))
        .load_attributes(true)
        .search()
        .ok()?;
    Some(found.first()?.simplify_dict()?.remove("gena").unwrap_or_default())
}

/// (identifiant, mot de passe), lus seulement au moment de remplir une page.
pub fn read(service_id: &str) -> Option<(String, String)> {
    let username = username(service_id)?;
    let password = String::from_utf8(get_generic_password(SERVICE, &account(service_id)).ok()?).ok()?;
    Some((username, password))
}

/// Constante du trousseau, prête à servir de clé.
fn key(constant: CFStringRef) -> CFString {
    unsafe { CFString::wrap_under_get_rule(constant) }
}

fn text(value: &str) -> CFType {
    CFString::new(value).as_CFType()
}

fn data(value: &str) -> CFType {
    CFData::from_buffer(value.as_bytes()).as_CFType()
}

/// Enregistre ou remplace l'identifiant. Sans mot de passe, celui déjà enregistré est gardé.
pub fn save(service_id: &str, username: &str, password: Option<&str>, label: &str) -> Result<(), String> {
    let account = account(service_id);
    let mut query = unsafe {
        vec![
            (key(kSecClass), key(kSecClassGenericPassword).as_CFType()),
            (key(kSecAttrService), text(SERVICE)),
            (key(kSecAttrAccount), text(&account)),
        ]
    };
    let mut changes = unsafe {
        vec![
            (key(kSecAttrGeneric), data(username)),
            (key(kSecAttrLabel), text(&format!("LabPanel – {label}"))),
            (key(kSecAttrDescription), text(&tr("Identifiant LabPanel"))),
        ]
    };
    if let Some(password) = password {
        changes.push((unsafe { key(kSecValueData) }, data(password)));
    }

    let mut status = unsafe {
        SecItemUpdate(
            CFDictionary::from_CFType_pairs(&query).as_concrete_TypeRef(),
            CFDictionary::from_CFType_pairs(&changes).as_concrete_TypeRef(),
        )
    };
    if status == NOT_FOUND && password.is_some() {
        query.append(&mut changes);
        status = unsafe {
            SecItemAdd(
                CFDictionary::from_CFType_pairs(&query).as_concrete_TypeRef(),
                std::ptr::null_mut(),
            )
        };
    }
    match status {
        0 => Ok(()),
        code => Err(tr("Trousseau : {error}").replace("{error}", &Error::from_code(code).to_string())),
    }
}

pub fn delete(service_id: &str) -> Result<(), String> {
    match delete_generic_password(SERVICE, &account(service_id)) {
        Err(error) if error.code() != NOT_FOUND => {
            Err(tr("Trousseau : {error}").replace("{error}", &error.to_string()))
        }
        _ => Ok(()),
    }
}
