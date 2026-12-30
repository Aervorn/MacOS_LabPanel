//! Mises à jour par le plugin `updater` de Tauri : `latest.json` de la dernière release GitHub,
//! dont l'archive doit être signée avec la clé de `tauri.conf.json`.
//!
//! La logique et les textes sont communs aux apps Aervorn (`aervorn-ui/updates`, branché dans `src/updates.ts`).
//! Les erreurs du plugin partent telles quelles, en anglais : c'est là-bas qu'elles sont reconnues et traduites.

use std::sync::Mutex;
use std::time::Duration;
use tauri::ipc::Channel;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_updater::{Update, UpdaterExt};

/// Au-delà, la recherche échoue : sans limite, un serveur muet la bloquerait. Le téléchargement n'est pas concerné.
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
const TICK: Duration = Duration::from_secs(5 * 60);

/// La version trouvée, gardée jusqu'à son installation.
#[derive(Default)]
pub struct Pending(Mutex<Option<Update>>);

#[derive(serde::Serialize)]
pub struct Found {
    version: String,
    notes: String,
}

#[derive(Clone, serde::Serialize)]
#[serde(tag = "event", content = "part", rename_all = "camelCase")]
pub enum Progress {
    /// Entre 0 et 1 (`None` : taille inconnue).
    Downloading(Option<f64>),
    Downloaded,
}

#[tauri::command]
pub async fn update_check(
    app: AppHandle,
    pending: State<'_, Pending>,
) -> Result<Option<Found>, tauri_plugin_updater::Error> {
    let updater = app.updater_builder().timeout(CHECK_TIMEOUT).build()?;
    let update = updater.check().await?;
    let found = update.as_ref().map(|u| {
        // `notes_md` : les deux langues, l'interface choisit. `notes` : l'anglais seul, pour les versions jusqu'à la 0.3.3.
        let both = u.raw_json.get("notes_md").and_then(|notes| notes.as_str());
        Found {
            version: u.version.clone(),
            notes: both.or(u.body.as_deref()).unwrap_or_default().to_string(),
        }
    });
    *pending.0.lock().unwrap() = update;
    Ok(found)
}

/// Télécharge et installe la version trouvée, sans relancer LabPanel.
#[tauri::command]
pub async fn update_install(pending: State<'_, Pending>, on_progress: Channel<Progress>) -> Result<(), String> {
    // L'interface ne le propose pas en développement ; un tel build ne doit jamais se remplacer par la version publiée.
    if cfg!(debug_assertions) {
        return Err("updates are disabled in development builds".into());
    }
    let update = pending.0.lock().unwrap().clone().ok_or("no update to install")?;
    let downloaded = on_progress.clone();
    let mut received = 0u64;
    update
        .download_and_install(
            move |chunk, total| {
                received += chunk as u64;
                let part = total.map(|total| (received as f64 / total as f64).min(1.0));
                let _ = on_progress.send(Progress::Downloading(part));
            },
            move || {
                let _ = downloaded.send(Progress::Downloaded);
            },
        )
        .await
        .map_err(|e| e.to_string())
}

/// `restart()` sauterait les événements de sortie, donc `relaunch.rs`.
#[tauri::command]
pub fn update_relaunch(app: AppHandle) {
    app.request_restart();
}

/// Fenêtre masquée, macOS finit par suspendre les minuteries de la page : Rust lui rappelle de regarder l'heure.
/// C'est elle qui décide de chercher (toutes les 24 h, et seulement si l'option est active).
pub fn remind(app: AppHandle) {
    std::thread::spawn(move || loop {
        // D'abord attendre : la page fait elle-même la recherche du lancement.
        std::thread::sleep(TICK);
        let _ = app.emit("update-due", ());
    });
}
