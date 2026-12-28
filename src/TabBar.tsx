import { t } from "./i18n";
import { ChevronDown } from "./icons";
import { useLayoutEffect, useRef, useState } from "react";
import { fitTabs, type Service } from "./lib";
import { ServiceIcon } from "./ServiceIcon";
import type { Status } from "./types";

export type BarMode = "icons" | "names" | "dock";

interface Props {
  mode: BarMode;
  services: Service[];
  current: string | null;
  side: string | null;
  status: Record<string, Status>;
  unloaded: Record<string, boolean>;
  onOpen: (id: string, side: boolean) => void;
  onMore: (ids: string[]) => void;
  /** Clic droit sur un service. */
  onMenu: (id: string) => void;
}

const GAP = 5;
/** Largeur du bouton « +N ». */
const MORE = 52;

/** Les services en boutons. Avec les noms, ceux qui ne tiennent pas passent sous « +N ». */
export function TabBar({ mode, unloaded, services, current, side, status, onOpen, onMore, onMenu }: Props) {
  const bar = useRef<HTMLElement>(null);
  const ruler = useRef<HTMLDivElement>(null);
  const [fitting, setFitting] = useState<number[] | null>(null);
  const currentIndex = services.findIndex((s) => s.id === current);

  useLayoutEffect(() => {
    const element = bar.current;
    if (!element || mode !== "names") return setFitting(null);
    const measure = () => {
      // La règle contient tous les boutons, tels qu'affichés (le service actif est un peu plus large).
      const widths = [...ruler.current!.children].map((child) => child.getBoundingClientRect().width);
      const padding = 8;
      setFitting(fitTabs(widths, element.clientWidth - padding, currentIndex, GAP, MORE));
    };
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    measure();
    return () => observer.disconnect();
  }, [mode, services, currentIndex]);

  const shown = fitting ? fitting.map((i) => services[i]).filter(Boolean) : services;
  const hidden = services.filter((s) => !shown.includes(s));

  return (
    <nav ref={bar} className="tabs" data-tauri-drag-region>
      {shown.map((s) => (
        <button key={s.id} title={[t("{name} — ⌥-clic : côte à côte", { name: s.name }),
            unloaded[s.id] && t("Déchargé de la mémoire : la page se rouvrira à ton retour")].filter(Boolean).join("\n")}
          className={["tab", s.id === current && "active", s.id === side && "beside", unloaded[s.id] && "unloaded"].filter(Boolean).join(" ")}
          onClick={(e) => onOpen(s.id, e.altKey)}
          onContextMenu={(e) => { e.preventDefault(); onMenu(s.id); }}>
          <ServiceIcon service={s} size={17} />
          {(mode === "names" || s.id === current) && <span>{s.name}</span>}
          <span className={`dot ${status[s.id]?.state ?? ""}`} />
        </button>
      ))}
      {hidden.length > 0 && (
        <button className="tab" title={t("Les autres services")} onClick={() => onMore(hidden.map((s) => s.id))}>
          +{hidden.length} <ChevronDown />
        </button>
      )}
      {mode === "names" && (
        <div ref={ruler} className="ruler" aria-hidden>
          {services.map((s) => (
            <span key={s.id} className={s.id === current ? "tab active" : "tab"}>
              <ServiceIcon service={s} size={17} />
              <span>{s.name}</span>
            </span>
          ))}
        </div>
      )}
    </nav>
  );
}
