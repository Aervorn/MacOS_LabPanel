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
  const latest = useRef(state);
  latest.current = state;
  const search = useRef<Promise<UpdateState> | null>(null);
  /** La recherche en cours est automatique : une erreur (hors ligne…) ne s'affiche pas. */
  const quiet = useRef(true);
  const installing = useRef(false);

  /** `automatic` : recherche non demandée. Une seule à la fois : une demande rejoint celle en cours. */
  function check(automatic = false): Promise<UpdateState> {
    if (installing.current) return Promise.resolve(latest.current);
    if (!automatic) quiet.current = false;
    search.current ??= run().finally(() => {
      search.current = null;
      quiet.current = true;
    });
    return search.current;
  }

  async function run(): Promise<UpdateState> {
    // Une mise à jour déjà trouvée (ou en cours d'installation) reste proposée pendant et après la recherche.
    const kept = (old: UpdateState) => old.status === "available" || old.status === "installing";
    setState((old) => (kept(old) ? old : { ...old, status: "checking" }));
    try {
      const found = await invoke<{ version: string; notes: string | null } | null>("update_check");
      const lastCheck = Date.now();
      try {
        localStorage.setItem(LAST, String(lastCheck));
      } catch {
        // La date de la dernière recherche n'est qu'un confort.
      }
      const next: UpdateState = found
        ? { status: "available", version: found.version, notes: found.notes, progress: null, lastCheck }
        : { status: "upToDate", progress: null, lastCheck };
      setState((old) => (old.status === "installing" ? old : next));
      return next;
    } catch (error) {
      const silent = quiet.current;
      const failed: UpdateState = { status: "error", error: String(error), progress: null, lastCheck: latest.current.lastCheck };
      setState((old) => (kept(old) ? old : silent ? { ...old, status: "idle" } : failed));
      return failed;
    }
  }

  /** Renvoie l'erreur ; la mise à jour reste alors proposée. En cas de succès, l'app redémarre. */
  async function install(): Promise<string | null> {
    if (installing.current) return null;
    installing.current = true;
    setState((old) => ({ ...old, status: "installing", progress: null }));
    try {
      await invoke("update_install");
      return null;
    } catch (error) {
      setState((old) => ({ ...old, status: "available", progress: null }));
      return String(error);
    } finally {
      installing.current = false;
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
