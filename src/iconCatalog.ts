import { useEffect, useState } from "react";

/** Dépôt Dashboard Icons, servi par jsDelivr. */
export const CDN = "https://cdn.jsdelivr.net/gh/homarr-labs/dashboard-icons";

let request: Promise<string[]> | null = null;
let known: ReadonlySet<string> = new Set();

/** La liste des icônes officielles, demandée une seule fois (à nouveau après un échec). */
export function loadCatalog() {
  request ??= fetch(`${CDN}/tree.json`)
    .then((response) => response.json())
    .then((tree: { png: string[] }) => {
      const names = tree.png.filter((f) => f.endsWith(".png")).map((f) => f.slice(0, -4)).sort();
      known = new Set(names);
      return names;
    })
    .catch((error) => {
      request = null;
      throw error;
    });
  return request;
}

/** Les noms disponibles ; vide le temps que la liste arrive. */
export function useIconNames(needed: boolean) {
  const [names, setNames] = useState(known);
  useEffect(() => {
    if (!needed) return;
    // Hors ligne : on garde l'icône ordinaire.
    loadCatalog().then(() => setNames(known)).catch(() => {});
  }, [needed]);
  return names;
}

/** Le mode sombre en cours, qu'il vienne du Mac ou du réglage de l'app. */
export function useDark() {
  const [dark, setDark] = useState(() => matchMedia("(prefers-color-scheme: dark)").matches);
  useEffect(() => {
    const query = matchMedia("(prefers-color-scheme: dark)");
    const change = () => setDark(query.matches);
    change();
    query.addEventListener("change", change);
    return () => query.removeEventListener("change", change);
  }, []);
  return dark;
}
