import { t } from "./i18n";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { bestGrid, filterServices, GRID_GAP, moveTo, wrap, type Service } from "./lib";
import { ServiceIcon } from "./ServiceIcon";
import type { Status } from "./types";

interface Props {
  services: Service[];
  current: string | null;
  thumbs: Record<string, string>;
  status: Record<string, Status>;
  unloaded: Record<string, boolean>;
  onOpen: (id: string, side: boolean) => void;
  onReorder: (ids: string[]) => void;
  onClose: () => void;
}

/** Distance à partir de laquelle un appui devient un déplacement. */
const DRAG_START = 6;

/** Le Plan : tous les services en grille, dans l'ordre des onglets, avec leur dernière image. */
export function Plan({ unloaded, services, current, thumbs, status, onOpen, onReorder, onClose }: Props) {
  const [query, setQuery] = useState("");
  /** Ordre affiché pendant qu'on déplace une carte. */
  const [preview, setPreview] = useState<{ id: string; ids: string[] } | null>(null);
  const filtered = filterServices(services, query);
  const list = preview ? preview.ids.map((id) => services.find((s) => s.id === id)!) : filtered;
  const [index, setIndex] = useState(() => Math.max(0, services.findIndex((s) => s.id === current)));
  const selected = list[Math.min(index, list.length - 1)];
  const input = useRef<HTMLInputElement>(null);
  const area = useRef<HTMLDivElement>(null);
  const highlighted = useRef<HTMLButtonElement>(null);
  const press = useRef<{ id: string; x: number; y: number } | null>(null);
  /** Un déplacement vient de finir : le clic qui suit ne doit rien ouvrir. */
  const dragged = useRef(false);
  const [size, setSize] = useState({ width: 0, height: 0 });
  // Calculée sur tous les services : les cartes ne changent pas de taille pendant qu'on filtre.
  const grid = bestGrid(services.length, size.width, size.height);

  useLayoutEffect(() => {
    const element = area.current!;
    const observer = new ResizeObserver(([entry]) =>
      setSize({ width: entry.contentRect.width, height: entry.contentRect.height }),
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    // Le temps que l'app rende le clavier à cette page.
    const timer = setTimeout(() => input.current?.focus(), 60);
    return () => clearTimeout(timer);
  }, []);

  useEffect(() => {
    highlighted.current?.scrollIntoView({ block: "nearest" });
  }, [selected?.id]);

  function onKeyDown(event: React.KeyboardEvent) {
    const steps: Record<string, number> = {
      ArrowRight: 1, ArrowLeft: -1, ArrowDown: grid.columns, ArrowUp: -grid.columns,
    };
    const step = steps[event.key];
    if (step && list.length) {
      event.preventDefault();
      setIndex((i) => {
        const next = i + step;
        if (Math.abs(step) === 1) return wrap(next, list.length);
        return next >= 0 && next < list.length ? next : i;
      });
    } else if (event.key === "Enter" && selected) {
      onOpen(selected.id, event.altKey);
    } else if (event.key === "Escape") {
      onClose();
    }
  }

  function onPointerMove(event: React.PointerEvent) {
    const start = press.current;
    if (!start || query) return;
    // Bouton relâché hors de la grille avant d'avoir bougé.
    if (event.buttons === 0) return onPointerUp();
    if (!preview && Math.hypot(event.clientX - start.x, event.clientY - start.y) < DRAG_START) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    const ids = preview?.ids ?? services.map((s) => s.id);
    const over = document.elementFromPoint(event.clientX, event.clientY)?.closest<HTMLElement>("[data-id]")?.dataset.id;
    const next = over && over !== start.id ? moveTo(ids, start.id, ids.indexOf(over)) : ids;
    dragged.current = true;
    if (!preview || next !== ids) setPreview({ id: start.id, ids: next });
    setIndex(next.indexOf(start.id));
  }

  function onPointerUp() {
    press.current = null;
    if (!preview) return;
    onReorder(preview.ids);
    setPreview(null);
  }

  function onPointerCancel() {
    press.current = null;
    setPreview(null);
  }

  return (
    <div className="overlay plan" onKeyDown={onKeyDown}>
      <input ref={input} className="search" value={query} spellCheck={false}
        placeholder={t("Filtrer · Entrée ouvre · ⌥Entrée côte à côte · Glisser range")}
        onChange={(e) => { setQuery(e.target.value); setIndex(0); }} />
      <div ref={area} className="area">
        <div className="grid" style={{ gridTemplateColumns: `repeat(${grid.columns}, ${grid.tile}px)`, gap: GRID_GAP }}
          onPointerMove={onPointerMove} onPointerUp={onPointerUp} onPointerCancel={onPointerCancel}>
          {list.map((service) => (
            <button key={service.id} data-id={service.id}
              ref={service === selected ? highlighted : undefined}
              className={["tile", service === selected && "selected", preview?.id === service.id && "dragged", unloaded[service.id] && "unloaded"]
                .filter(Boolean).join(" ")}
              onPointerDown={(e) => {
                dragged.current = false;
                if (e.button === 0) press.current = { id: service.id, x: e.clientX, y: e.clientY };
              }}
              onClick={(e) => { if (!dragged.current) onOpen(service.id, e.altKey); }}>
              <span className="thumb">
                {thumbs[service.id]
                  ? <img src={thumbs[service.id]} alt="" draggable={false} />
                  : <ServiceIcon service={service} size={40} />}
              </span>
              <span className="caption">
                <span className={`dot ${status[service.id]?.state ?? ""}`} />
                <ServiceIcon service={service} size={14} />
                <span className="name">{service.name}</span>
                <span className="ms">{describe(status[service.id])}</span>
              </span>
              <span className="host">{service.host}</span>
            </button>
          ))}
        </div>
        {list.length === 0 && <p className="empty">{t("Aucun service ne correspond.")}</p>}
      </div>
    </div>
  );
}

function describe(status: Status | undefined) {
  if (!status) return "";
  if (status.state === "online") return `${status.ms} ms`;
  return status.state === "certificate" ? t("certificat") : t("hors ligne");
}
