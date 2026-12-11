import en from "../crates/labpanel-core/src/en.json";

// Les textes sont écrits en français dans le code ; l'anglais vient de la table partagée avec Rust.

/** Réglage : la langue du Mac, ou une langue imposée. */
export type Language = "system" | "fr" | "en";
export type Lang = "fr" | "en";

const english: Record<string, string> = en;
let current: Lang = "fr";

export const currentLang = () => current;
export const locale = () => (current === "en" ? "en-GB" : "fr-FR");

export function setLang(lang: Lang) {
  current = lang;
  if (typeof document !== "undefined") document.documentElement.lang = lang;
}

/** `t("Supprimer {name}…", { name })` : le texte dans la langue de l'interface. */
export function t(french: string, values: Record<string, string | number> = {}): string {
  const text = (current === "en" && english[french]) || french;
  return text.replace(/\{(\w+)\}/g, (found, key) => (key in values ? String(values[key]) : found));
}

/** Marque un texte déclaré hors de l'affichage, traduit plus tard par `t`. */
export const n = (french: string) => french;
