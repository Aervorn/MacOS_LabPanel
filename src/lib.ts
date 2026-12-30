// Logique de l'habillage sans interface (testée dans lib.test.ts).
import { isBusy, progressLabel, type Updater, type UpdaterState } from "aervorn-ui/updates";
import { t } from "./i18n";
import type { Status } from "./types";

export type Icon = { dashboard: { slug: string } } | { symbol: Record<string, never> } | { file: { name: string } };

export type AutoLogin = "off" | "fill" | "fillAndSubmit";

/** Un service, tel qu'enregistré (`StoredService`), plus son adresse complète. */
export interface Service {
  id: string;
  kind: string;
  name: string;
  address: string;
  icon: Icon;
  symbolName: string;
  colorHex: string;
  isVisible: boolean;
  allowsSelfSignedCertificate: boolean;
  zoom: number;
  keepsAlive: boolean;
  autoLogin: AutoLogin;
  darkens: boolean;
  url: string | null;
  host: string | null;
}

export interface Kind {
  id: string;
  name: string;
  symbol: string;
  color: string;
  slug: string | null;
  secure: boolean;
  example: string;
}

/** Les services qui ont un onglet. */
export const usable = (services: Service[]) => services.filter((s) => s.isVisible && s.url);

/** `Proxmox.PNG ` → `proxmox` : on accepte un nom de fichier collé tel quel. */
export const cleanSlug = (text: string) => text.trim().toLowerCase().replace(/\.(png|svg|webp)$/, "");

/** Zoom suivant d'un service : par pas de 5 %, entre 50 et 200 %. `0` : taille réelle. */
export function nextZoom(zoom: number, step: 1 | -1 | 0): number {
  if (step === 0) return 1;
  return Math.min(2, Math.max(0.5, Math.round((zoom + step / 20) * 20) / 20));
}

/** En mode sombre, le logo `-light` quand il existe. En mode clair, toujours le logo ordinaire. */
export function iconVariant(slug: string, dark: boolean, names: ReadonlySet<string>): string {
  const variant = `${slug}-light`;
  return dark && names.has(variant) ? variant : slug;
}

/** Les noms qui commencent par le texte d'abord, puis ceux qui le contiennent. */
export function searchIcons(query: string, names: string[], limit = 60): string[] {
  const q = cleanSlug(query).replace(/ /g, "-");
  if (!q) return names.slice(0, limit);
  const starts = names.filter((n) => n.startsWith(q));
  const contains = names.filter((n) => !n.startsWith(q) && n.includes(q));
  return [...starts, ...contains].slice(0, limit);
}

const fold = (text: string) =>
  text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();

/** Cherche dans le nom, les initiales (`ha` → Home Assistant) et la machine. */
export function filterServices(services: Service[], query: string): Service[] {
  const q = fold(query.trim());
  if (!q) return services;
  return services.filter((s) => {
    const name = fold(s.name);
    const initials = name.split(/\s+/).map((word) => word[0]).join("");
    return name.includes(q) || initials.startsWith(q) || fold(s.host ?? "").includes(q);
  });
}

/** Met `id` en tête de l'ordre de dernière utilisation. */
export const touch = (recent: string[], id: string) => [id, ...recent.filter((other) => other !== id)];

/** Ordre de ⌃⇥ : les services déjà vus du plus récent au plus ancien, puis les autres. */
export function recentOrder(recent: string[], ids: string[]): string[] {
  const seen = recent.filter((id) => ids.includes(id));
  return [...seen, ...ids.filter((id) => !seen.includes(id))];
}

export const wrap = (index: number, length: number) => ((index % length) + length) % length;

/** Déplace `id` à la place `index`. */
export function moveTo(ids: string[], id: string, index: number): string[] {
  const others = ids.filter((other) => other !== id);
  return [...others.slice(0, index), id, ...others.slice(index)];
}

export const GRID_GAP = 14;
/** Hauteur d'une carte hors miniature (nom, machine, marges). */
const TILE_CHROME = 62;
const MAX_TILE = 340;
const MIN_TILE = 170;

/** La grille du Plan : le nombre de colonnes qui donne les plus grandes cartes sans défiler. */
export function bestGrid(count: number, width: number, height: number): { columns: number; tile: number } {
  let best = { columns: 1, tile: 0 };
  for (let columns = 1; columns <= count; columns++) {
    const rows = Math.ceil(count / columns);
    const byWidth = (width - GRID_GAP * (columns - 1)) / columns;
    const byHeight = ((height - GRID_GAP * (rows - 1)) / rows - TILE_CHROME) * 1.6;
    const tile = Math.min(byWidth, byHeight, MAX_TILE);
    if (tile > best.tile) best = { columns, tile };
  }
  if (best.tile >= MIN_TILE) return { columns: best.columns, tile: Math.floor(best.tile) };
  // Trop de services pour la fenêtre : cartes lisibles, et on défile.
  const columns = Math.max(1, Math.floor((width + GRID_GAP) / (MIN_TILE + GRID_GAP)));
  return { columns, tile: MIN_TILE };
}

/** Barre avec les noms : les boutons qui tiennent, dans l'ordre, le service actif toujours compris. */
export function fitTabs(widths: number[], available: number, current: number, gap: number, more: number): number[] {
  const all = widths.map((_, i) => i);
  if (widths.reduce((sum, w) => sum + w + gap, -gap) <= available) return all;
  let left = available - more - (current >= 0 ? widths[current] + gap : 0);
  const shown = current >= 0 ? [current] : [];
  for (const i of all) {
    if (i === current) continue;
    if (widths[i] + gap > left) break;
    left -= widths[i] + gap;
    shown.push(i);
  }
  return shown.sort((a, b) => a - b);
}

export const statusLabel = (status: Status) =>
  status.state === "online" ? t("En ligne · {ms} ms", { ms: status.ms })
    : status.state === "certificate" ? t("Certificat non accepté") : t("Ne répond pas (curl {code})", { code: status.code });

/** `192.168.1.10:8006`, ou la machine seule sur le port habituel. */
export function shortAddress(service: Service): string {
  try {
    return new URL(service.url!).host;
  } catch {
    return service.host ?? service.address;
  }
}

/** Pertinence d'un service pour le sélecteur rapide, ou `null` : même classement que la version Swift. */
export function quickScore(query: string, name: string, detail = ""): number | null {
  const q = fold(query).trim();
  if (!q) return 0;
  const n = fold(name).trim();
  const compact = q.replace(/ /g, "");
  if (n === q) return 1000;
  if (n.startsWith(q)) return 800;
  const words = n.split(/[^\p{L}\p{N}]+/u).filter(Boolean);
  if (words.some((word) => word.startsWith(q))) return 600;
  if (compact.length >= 2 && words.map((word) => word[0]).join("").startsWith(compact)) return 500;
  if (n.includes(q)) return 400;
  if (fold(detail).includes(q)) return 200;
  // Les lettres du texte, dans l'ordre, dans le nom (« pmx »).
  let found = 0;
  for (const letter of n) if (letter === compact[found]) found++;
  return found === compact.length ? 100 : null;
}

/** Les services qui correspondent, les plus pertinents d'abord ; à égalité, l'ordre des onglets. */
export function rankServices(services: Service[], query: string): Service[] {
  return services
    .map((service) => ({ service, score: quickScore(query, service.name, service.host ?? service.address) }))
    .filter((entry) => entry.score !== null)
    .sort((a, b) => b.score! - a.score!)
    .map((entry) => entry.service);
}

/** Raccourci au format des menus (`Cmd+K`), ou `none`. */
export const DEFAULT_SHORTCUT = "Cmd+K";
export const DEFAULT_PLAN_SHORTCUT = "Shift+Cmd+K";

/**
 * Le raccourci d'une frappe : une lettre avec ⌘ ou ⌃. `keyCode` suit la disposition du clavier
 * (AZERTY compris) même avec ⌥, contrairement à `key` et `code`.
 */
export function shortcutFromKey(event: {
  keyCode: number; metaKey: boolean; ctrlKey: boolean; altKey: boolean; shiftKey: boolean;
}): string | null {
  if (!(event.metaKey || event.ctrlKey) || event.keyCode < 65 || event.keyCode > 90) return null;
  return [event.ctrlKey && "Ctrl", event.altKey && "Alt", event.shiftKey && "Shift", event.metaKey && "Cmd",
    String.fromCharCode(event.keyCode)].filter(Boolean).join("+");
}

const SYMBOLS: Record<string, string> = { Ctrl: "⌃", Alt: "⌥", Shift: "⇧", Cmd: "⌘" };

export const shortcutLabel = (shortcut: string) =>
  shortcut === "none" ? t("Aucun") : shortcut.split("+").map((part) => SYMBOLS[part] ?? part).join("");

/** Déjà pris par LabPanel (menus) ou par macOS. */
export const isReservedShortcut = (shortcut: string) => [
  "Cmd+A", "Cmd+C", "Cmd+F", "Cmd+H", "Cmd+M", "Cmd+Q", "Cmd+R", "Cmd+V", "Cmd+W", "Cmd+X", "Cmd+Z",
  "Shift+Cmd+C", "Shift+Cmd+H", "Shift+Cmd+R", "Shift+Cmd+W", "Shift+Cmd+Z",
  "Alt+Cmd+H", "Alt+Cmd+L", "Alt+Cmd+O", "Ctrl+Cmd+F", "Ctrl+Cmd+Q",
].includes(shortcut);

/** Une installation, une relance ou une première recherche est en cours : le bouton ne répond plus. Une version déjà
    trouvée reste proposée pendant la recherche suivante. */
export const updateBusy = (state: UpdaterState) => isBusy(state) || (state.phase === "checking" && !state.found);

/** Indicateur de version de la barre du haut : vert à jour, rouge si une mise à jour attend, gris tant qu'on ne sait pas. */
export function versionBadge(state: UpdaterState, updater: Updater) {
  const { enabled, current, phase, found, upToDate } = state;
  const texts = updater.texts();
  const installedVersion = texts.installed(current);
  if (!enabled) return { dot: "unknown", label: current, title: installedVersion };
  const progress = progressLabel(state, updater);
  if (progress) return { dot: "offline", label: progress, title: installedVersion };
  if (found) return { dot: "offline", label: texts.availableRow(found.version), title: installedVersion };
  if (phase === "checking") return { dot: "unknown", label: current, title: texts.checking };
  if (upToDate) return { dot: "online", label: current, title: texts.upToDateRow(updater.name) };
  return { dot: "unknown", label: current, title: texts.checkNow };
}
