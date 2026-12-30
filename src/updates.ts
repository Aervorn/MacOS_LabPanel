import { getIdentifier, getVersion } from "@tauri-apps/api/app";
import { Channel, invoke } from "@tauri-apps/api/core";
import { createUpdater, type FoundUpdate } from "aervorn-ui/updates";
import { settleDrafts } from "./drafts";
import { currentLang, t } from "./i18n";

// Mises à jour : la logique et les textes viennent d'`aervorn-ui`, comme dans les autres apps Aervorn (règles dans son
// DESIGN.md). LabPanel ne garde que son interface : pastille de version, page des Réglages, fenêtre.

type Progress = { event: "downloading"; part: number | null } | { event: "downloaded" };

let previousAuto: boolean | null = null;
let show: (text: string) => void = () => {};
let clear = () => {};

export const updater = createUpdater({
  name: "LabPanel",
  backend: {
    check: () => invoke<FoundUpdate | null>("update_check"),
    install: (onProgress, onDownloaded) => {
      const channel = new Channel<Progress>();
      channel.onmessage = (message) => (message.event === "downloaded" ? onDownloaded() : onProgress(message.part));
      return invoke("update_install", { onProgress: channel });
    },
    relaunch: () => invoke("update_relaunch"),
  },
  version: getVersion,
  identifier: getIdentifier,
  // `tauri build --debug` construit la page comme pour une release : c'est Tauri qui dit si l'app est de développement.
  dev: import.meta.env.DEV || import.meta.env.TAURI_ENV_DEBUG === "true",
  language: currentLang,
  previousAuto: () => previousAuto,
  beforeRelaunch: async () => {
    const reason = await settleDrafts() ?? (await invoke<boolean>("downloading") ? t("un téléchargement est en cours.") : null);
    if (reason) throw new Error(reason);
  },
  notify: (text) => show(text),
  clearNotify: () => clear(),
});

/** Une fois les réglages lus. `previous` : le choix « Rechercher automatiquement » fait jusqu'à la 0.3.4. */
export function startUpdates(previous: boolean | null) {
  previousAuto = previous;
  return updater.start();
}

/** Comment afficher les messages brefs, et retirer celui qui est affiché. */
export function showUpdateMessages(display: (text: string) => void, remove: () => void) {
  show = display;
  clear = remove;
}
