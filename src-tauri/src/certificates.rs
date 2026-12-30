//! Certificats auto-signés : LabPanel retient l'empreinte vue à la première connexion, puis n'accepte que celle-là.
//! Rangées dans `certificates.json`, à part des services : l'interface ne peut pas les écraser en enregistrant un réglage.

use block2::{Block, RcBlock};
use core_foundation::base::TCFType;
use labpanel_core::{fingerprint, CertificateCheck, KnownCertificates};
use security_framework::trust::SecTrust;
use std::ffi::c_void;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

const FILE: &str = "certificates.json";

pub struct Certificates(Mutex<KnownCertificates>);

impl Certificates {
    pub fn load(app: &AppHandle) -> Self {
        let data = crate::config_file(app, FILE).and_then(|path| std::fs::read(path).ok());
        let known = data.map(|data| {
            serde_json::from_slice(&data).unwrap_or_else(|error| {
                eprintln!("{FILE} illisible : {error}");
                KnownCertificates::default()
            })
        });
        Self(Mutex::new(known.unwrap_or_default()))
    }
}

pub fn check(app: &AppHandle, service: &str, address: &str, current: &str) -> CertificateCheck {
    let state = app.state::<Certificates>();
    let known = state.0.lock().unwrap();
    known.check(service, address, current)
}

pub fn remember(app: &AppHandle, service: &str, address: &str, current: &str) -> Result<(), String> {
    change(app, |known| known.remember(service, address, current))
}

/// Service supprimé, option décochée ou autre machine : la prochaine connexion repartira de zéro.
pub fn forget(app: &AppHandle, service: &str) -> Result<(), String> {
    change(app, |known| known.forget(service))
}

/// `edit` renvoie `false` si rien n'a changé.
fn change(app: &AppHandle, edit: impl FnOnce(&mut KnownCertificates) -> bool) -> Result<(), String> {
    let state = app.state::<Certificates>();
    let mut known = state.0.lock().unwrap();
    if !edit(&mut known) {
        return Ok(());
    }
    let data = serde_json::to_vec_pretty(&*known).map_err(|e| e.to_string())?;
    crate::save(app, FILE, &data)
}

/// « Faire confiance au nouveau certificat » : exactement l'empreinte que l'écran a montrée.
#[tauri::command]
pub fn trust_certificate(app: AppHandle, id: String, address: String, fingerprint: String) -> Result<(), String> {
    remember(&app, &id, &address, &fingerprint)?;
    crate::web::action(&id, "reload");
    Ok(())
}

/// Le `bool` de C, que `block2` ne connaît pas, est lu comme un octet.
type Evaluated = dyn Fn(*const c_void, u8, *const c_void);

#[link(name = "Security", kind = "framework")]
extern "C" {
    fn SecTrustEvaluateAsyncWithError(trust: *const c_void, queue: *const c_void, result: &Block<Evaluated>) -> i32;
}
extern "C" {
    /// La file principale (`dispatch_get_main_queue`).
    static _dispatch_main_q: c_void;
}

/// Demande à macOS s'il reconnaît le certificat, sans bloquer le fil principal (d'où il faut appeler). `done` reçoit la
/// réponse et l'empreinte du certificat, plus tard et sur le même fil. `false` : la vérification n'a pas pu commencer.
///
/// # Safety
/// `trust` est un `SecTrustRef` valide.
pub unsafe fn evaluate(trust: *const c_void, done: impl Fn(&SecTrust, bool, Option<String>) + 'static) -> bool {
    let block = RcBlock::new(move |trust: *const c_void, valid: u8, _error: *const c_void| {
        let trust = unsafe { SecTrust::wrap_under_get_rule(trust.cast_mut().cast()) };
        let current = trust
            .chain()
            .first()
            .map(|certificate| fingerprint(&certificate.to_der()));
        done(&trust, valid != 0, current);
    });
    unsafe { SecTrustEvaluateAsyncWithError(trust, &raw const _dispatch_main_q, &block) == 0 }
}
