import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState } from "react";

// Mises à jour par le plugin `updater` de Tauri, comme Flux et Nuvora : la release publie `latest.json`,
// signé avec la clé partagée. Rien ne s'installe sans accord.

export interface UpdateState {
  status: "idle" | "checking" | "upToDate" | "available" | "installing" | "error";
  version?: string;
  notes?: string | null;
  /** Téléchargement, entre 0 et 1 (`null` : taille inconnue). */
  progress: number | null;
  error?: string;
  /** Dernière recherche (ms). */
  lastCheck: number | null;
}

const LAST = "labpanel.lastUpdateCheck";
const DAY = 24 * 60 * 60 * 1000;

function remembered(): number | null {
  try {
    return Number(localStorage.getItem(LAST)) || null;
  } catch {
    return null;
  }
}

export function useUpdates(automatic: boolean, development: boolean) {
  const [state, setState] = useState<UpdateState>(() => ({ status: "idle", progress: null, lastCheck: remembered() }));
  const busy = useRef(false);

  /** `quiet` : recherche automatique, une erreur (hors ligne…) ne s'affiche pas. */
  async function check(quiet = false) {
    if (busy.current) return;
    busy.current = true;
    // Une mise à jour déjà trouvée reste proposée pendant (et après) une recherche automatique.
    const keeps = (old: UpdateState) => quiet && old.status === "available";
    setState((old) => (keeps(old) ? old : { ...old, status: "checking" }));
    try {
      const found = await invoke<{ version: string; notes: string | null } | null>("update_check");
      const lastCheck = Date.now();
      try {
        localStorage.setItem(LAST, String(lastCheck));
      } catch {
        // La date de la dernière recherche n'est qu'un confort.
      }
      setState(found
        ? { status: "available", version: found.version, notes: found.notes, progress: null, lastCheck }
        : { status: "upToDate", progress: null, lastCheck });
    } catch (error) {
      setState((old) => (keeps(old) ? old : quiet ? { ...old, status: "idle" } : { ...old, status: "error", error: String(error) }));
    } finally {
      busy.current = false;
    }
  }

  async function install() {
    if (busy.current) return;
    busy.current = true;
    setState((old) => ({ ...old, status: "installing", progress: null }));
    try {
      // L'app redémarre : la commande ne revient qu'en cas d'échec.
      await invoke("update_install");
    } catch (error) {
      setState((old) => ({ ...old, status: "error", error: String(error) }));
    } finally {
      busy.current = false;
    }
  }

  useEffect(() => {
    const progress = listen<number | null>("update-progress", (e) => setState((old) => ({ ...old, progress: e.payload })));
    return () => void progress.then((stop) => stop());
  }, []);

  // Quelques secondes après le lancement, puis chaque jour.
  useEffect(() => {
    if (!automatic || development) return;
    const first = setTimeout(() => check(true), 4000);
    const daily = setInterval(() => check(true), DAY);
    return () => {
      clearTimeout(first);
      clearInterval(daily);
    };
  }, [automatic, development]);

  return { state, check, install, development };
}

export type Updates = ReturnType<typeof useUpdates>;
