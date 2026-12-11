import { t, currentLang } from "./i18n";
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { statusLabel, type Service } from "./lib";
import { CDN } from "./ServiceIcon";
import type { Status } from "./types";

interface Props {
  services: Service[];
  current: string | null;
  side: string | null;
  status: Record<string, Status>;
  unloaded: Record<string, boolean>;
  /** Un écran de l'habillage (Plan, réglages, ⌃⇥) occupe la fenêtre. */
  hidden: boolean;
  autoHides: boolean;
  /** Délai avant masquage, en secondes. */
  delay: number;
  /** Largeur de la fenêtre : le dock rétrécit quand elle ne suffit plus. */
  width: number;
}

/** Les images sont dessinées au triple, pour rester nettes. */
const SCALE = 3;
const ICON = 40;

const images = new Map<string, Promise<HTMLImageElement | null>>();

function load(source: string) {
  let image = images.get(source);
  if (!image) {
    image = new Promise((resolve) => {
      const element = new Image();
      // Sans cela, une image d'un autre site interdit de relire le dessin.
      element.crossOrigin = "anonymous";
      element.onload = () => resolve(element);
      element.onerror = () => {
        images.delete(source);
        resolve(null);
      };
      element.src = source;
    });
    images.set(source, image);
  }
  return image;
}

const native = (command: "symbol_icon" | "file_icon", name: string) =>
  invoke<string | null>(command, { name }).catch(() => null);

/** Un bouton du dock : l'icône, la pastille de disponibilité et le repère du service affiché. */
async function draw(service: Service, selected: boolean, state: Status | undefined, dimmed: boolean): Promise<string> {
  const canvas = document.createElement("canvas");
  canvas.width = ICON * SCALE;
  canvas.height = ICON * 1.2 * SCALE;
  const context = canvas.getContext("2d")!;
  context.scale(SCALE, SCALE);
  const colors = getComputedStyle(document.documentElement);
  const box = (x: number, y: number, edge: number, color: string) => {
    context.fillStyle = color;
    context.beginPath();
    context.roundRect(x, y, edge, edge, edge * 0.26);
    context.fill();
  };

  if (selected) box(0, 0, ICON, `${service.colorHex}33`);

  // Onglet déchargé de la mémoire : icône atténuée, comme dans Safari.
  if (dimmed) context.globalAlpha = 0.45;
  const { icon } = service;
  const edge = ICON * 0.78;
  const inset = (ICON - edge) / 2;
  let picture: HTMLImageElement | null = null;
  if ("dashboard" in icon) picture = await load(`${CDN}/png/${icon.dashboard.slug}.png`);
  if ("file" in icon) {
    const data = await native("file_icon", icon.file.name);
    if (data) picture = await load(data);
  }
  if (picture) {
    // Centrée sans la déformer.
    const ratio = Math.min(edge / picture.width, edge / picture.height);
    const w = picture.width * ratio;
    const h = picture.height * ratio;
    context.drawImage(picture, (ICON - w) / 2, (ICON - h) / 2, w, h);
  } else {
    box(inset, inset, edge, service.colorHex);
    const data = await native("symbol_icon", service.symbolName);
    const symbol = data ? await load(data) : null;
    if (symbol) {
      // Le symbole est noir : on le repeint en blanc.
      const white = document.createElement("canvas");
      white.width = symbol.width;
      white.height = symbol.height;
      const paint = white.getContext("2d")!;
      paint.drawImage(symbol, 0, 0);
      paint.globalCompositeOperation = "source-in";
      paint.fillStyle = "#fff";
      paint.fillRect(0, 0, white.width, white.height);
      const ratio = Math.min((edge * 0.68) / white.width, (edge * 0.68) / white.height);
      const w = white.width * ratio;
      const h = white.height * ratio;
      context.drawImage(white, (ICON - w) / 2, (ICON - h) / 2, w, h);
    } else {
      context.fillStyle = "#fff";
      context.font = `600 ${edge * 0.55}px -apple-system, sans-serif`;
      context.textAlign = "center";
      context.textBaseline = "middle";
      context.fillText(service.name.slice(0, 1), ICON / 2, ICON / 2);
    }
  }

  context.globalAlpha = 1;
  const circle = (x: number, y: number, radius: number, color: string) => {
    context.fillStyle = color;
    context.beginPath();
    context.arc(x, y, radius, 0, 2 * Math.PI);
    context.fill();
  };
  if (state) {
    const name = state.state === "online" ? "--success" : state.state === "certificate" ? "--warning" : "--danger";
    circle(ICON - 4.5, 4.5, 4.5, resolve(colors.getPropertyValue(name).trim() || "#d1483d"));
  }
  if (selected) {
    // Un trait à la couleur d'accent sous le service affiché.
    context.fillStyle = resolve(colors.getPropertyValue("--accent").trim() || "#0a84ff");
    context.beginPath();
    context.roundRect(ICON / 2 - 11, ICON + 3, 22, 4, 2);
    context.fill();
  }
  return canvas.toDataURL("image/png");
}

/** Une couleur CSS (`light-dark(…)` comprise) telle que le thème du moment la donne. */
function resolve(value: string): string {
  const probe = document.createElement("span");
  probe.style.color = value;
  document.body.appendChild(probe);
  const color = getComputedStyle(probe).color;
  probe.remove();
  return color;
}

/** Tient à jour le dock natif (`web/dock.rs`). Rien n'est affiché en HTML. */
export function Dock({ unloaded, services, current, side, status, hidden, autoHides, delay, width }: Props) {
  const [dark, setDark] = useState(() => matchMedia("(prefers-color-scheme: dark)").matches);

  useEffect(() => {
    const query = matchMedia("(prefers-color-scheme: dark)");
    const change = () => setDark(query.matches);
    query.addEventListener("change", change);
    return () => query.removeEventListener("change", change);
  }, []);

  // Seul l'état affiché compte : la latence qui change chaque minute ne redessine rien.
  const states = services.map((s) => status[s.id]?.state ?? "").join();

  useEffect(() => {
    let stale = false;
    const items = hidden
      ? Promise.resolve([])
      : Promise.all(
          services.map(async (service) => {
            const state = status[service.id];
            const label = state && (state.state === "online" ? t("En ligne") : statusLabel(state));
            return {
              id: service.id,
              name: service.name,
              tooltip: [service.name, service.url, label,
                unloaded[service.id] && t("Déchargé de la mémoire : la page se rouvrira à ton retour")].filter(Boolean).join("\n"),
              image: await draw(service, service.id === current || service.id === side, state, !!unloaded[service.id]),
            };
          }),
        );
    items
      .then((list) => !stale && invoke("dock_update", { items: list, autoHides, delay, current }))
      .catch((error) => console.error(error));
    return () => {
      stale = true;
    };
  }, [services, current, side, states, hidden, autoHides, delay, width, dark, unloaded, currentLang()]);

  // La navigation change : le dock s'en va.
  useEffect(() => () => void invoke("dock_update", { items: [], autoHides: true, delay: 0.5, current: null }), []);

  return null;
}
