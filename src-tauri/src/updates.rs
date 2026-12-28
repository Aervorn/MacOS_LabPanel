//! Mises à jour par le plugin `updater` de Tauri : `latest.json` de la dernière release GitHub,
//! dont l'archive doit être signée avec la clé de `tauri.conf.json`.

use labpanel_core::tr;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_updater::{Update, UpdaterExt};

/// La version trouvée, gardée jusqu'à son installation.
#[derive(Default)]
pub struct Pending(Mutex<Option<Update>>);

#[derive(serde::Serialize)]
pub struct Found {
    version: String,
    notes: Option<String>,
}

#[tauri::command]
pub async fn update_check(app: AppHandle, pending: State<'_, Pending>) -> Result<Option<Found>, String> {
    let updater = app.updater().map_err(|e| e.to_string())?;
    let update = updater.check().await.map_err(|error| match error {
        tauri_plugin_updater::Error::ReleaseNotFound => {
            tr("Aucune mise à jour n'est publiée pour cette version de LabPanel pour l'instant.")
        }
        other => tr("Recherche impossible : {error}").replace("{error}", &other.to_string()),
    })?;
    let found = update.as_ref().map(|u| {
        let text = |key: &str| u.raw_json.get(key).and_then(|notes| notes.as_str()).map(str::to_string);
        Found {
            version: u.version.clone(),
            // `notes_md` : les deux langues, mises en forme (l'interface choisit). Jusqu'à la 0.3.3,
            // `latest.json` n'a que du texte simple, en anglais (`notes`) et en français (`notes_fr`).
            notes: text("notes_md")
                .or_else(|| text("notes_fr").filter(|_| crate::web::language::apply() == "fr"))
                .or_else(|| u.body.clone()),
        }
    });
    *pending.0.lock().unwrap() = update;
    Ok(found)
}

/// Télécharge, installe, puis relance LabPanel.
#[tauri::command]
pub async fn update_install(app: AppHandle, pending: State<'_, Pending>) -> Result<(), String> {
    // Comme avec Sparkle : un build de développement ne se remplace pas par la version publiée.
    if cfg!(debug_assertions) {
        return Err(tr("Version de développement : installation désactivée."));
    }
    let update = pending.0.lock().unwrap().clone();
    let update = update.ok_or_else(|| tr("Aucune mise à jour à installer."))?;
    let progress = app.clone();
    let mut received = 0u64;
    update
        .download_and_install(
            move |chunk, total| {
                received += chunk as u64;
                let part = total.map(|total| (received as f64 / total as f64).min(1.0));
                let _ = progress.emit("update-progress", part);
            },
            || {},
        )
        .await
        .map_err(|e| tr("Installation impossible : {error}").replace("{error}", &e.to_string()))?;
    app.restart()
}
