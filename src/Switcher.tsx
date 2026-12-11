import { t, n } from "./i18n";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { rankServices, shortAddress, statusLabel, wrap, type Service } from "./lib";
import { ServiceIcon } from "./ServiceIcon";
import type { Status } from "./types";

export type SwitcherAction = "reload" | "fill" | "browser" | "home" | "unload" | "edit";

interface Props {
  services: Service[];
  status: Record<string, Status>;
  unloaded: Record<string, boolean>;
  /** Images des pages affichées, pour les garder visibles derrière le sélecteur. */
  backdrop: (string | undefined)[];
  current: string | null;
  side: string | null;
  /** Services dont la page est chargée : eux seuls se rechargent ou se déchargent. */
  loaded: (id: string) => boolean;
  onOpen: (id: string, beside: boolean) => void;
  onAction: (action: SwitcherAction, id: string) => void;
  onClose: () => void;
}

const ACTIONS: { id: SwitcherAction; label: string; keys?: string }[] = [
  { id: "reload", label: n("Recharger"), keys: "⌘R" },
  { id: "fill", label: n("Remplir l'identifiant"), keys: "⌥⌘L" },
  { id: "browser", label: n("Ouvrir dans le navigateur"), keys: "⌥⌘O" },
  { id: "home", label: n("Revenir à l'accueil"), keys: "⇧⌘H" },
  { id: "unload", label: n("Décharger") },
  { id: "edit", label: n("Modifier…") },
];

/** Le temps laissé au pointeur qui file vers le sous-menu avant de changer de service. */
const AIM_DELAY = 300;

/**
 * Sélecteur rapide (⌘K par défaut) : quelques lettres, Entrée, et on est sur le service.
 * Les actions du service en surbrillance sont dans un sous-menu à sa droite.
 */
export function Switcher({ unloaded, services, status, backdrop, current, side, loaded, onOpen, onAction, onClose }: Props) {
  const [query, setQuery] = useState("");
  const [index, setIndex] = useState(0);
  /** Action en surbrillance, ou `null` tant qu'on est dans la liste des services. */
  const [chosen, setChosen] = useState<number | null>(null);
  /** Hauteur du sous-menu, en face de son service. */
  const [top, setTop] = useState(0);
  const [scrolled, setScrolled] = useState(0);
  const input = useRef<HTMLInputElement>(null);
  const highlighted = useRef<HTMLButtonElement>(null);
  const column = useRef<HTMLDivElement>(null);
  const menu = useRef<HTMLDivElement>(null);
  const pointer = useRef({ x: 0, y: 0 });
  const aim = useRef<ReturnType<typeof setTimeout>>(undefined);

  const results = rankServices(services, query);
  const selected = Math.min(index, results.length - 1);
  const target = results[selected];
  const actions = !target ? [] : ACTIONS.filter(({ id }) => {
    if (id === "browser" || id === "edit") return true;
    // Une page affichée ne se décharge pas : elle se rechargerait aussitôt.
    if (id === "unload") return loaded(target.id) && target.id !== current && target.id !== side;
    return loaded(target.id);
  });
  const action = chosen === null ? null : Math.min(chosen, actions.length - 1);

  useEffect(() => {
    // Le temps que l'app rende le clavier à cette page.
    const timer = setTimeout(() => input.current?.focus(), 60);
    return () => {
      clearTimeout(timer);
      clearTimeout(aim.current);
    };
  }, []);

  useEffect(() => {
    highlighted.current?.scrollIntoView({ block: "nearest" });
  }, [selected]);

  useLayoutEffect(() => {
    if (!highlighted.current || !column.current || !menu.current) return;
    const area = column.current.getBoundingClientRect();
    const wanted = highlighted.current.getBoundingClientRect().top - area.top - 6;
    // Remonté s'il dépasserait en bas de la fenêtre.
    setTop(Math.max(0, Math.min(wanted, area.height - menu.current.offsetHeight)));
  }, [selected, target?.id, actions.length, scrolled]);

  function select(next: number) {
    clearTimeout(aim.current);
    setIndex(next);
    setChosen(null);
  }

  function runAction(position: number) {
    if (target && actions[position]) onAction(actions[position].id, target.id);
  }

  function onKeyDown(event: React.KeyboardEvent) {
    const step = event.key === "ArrowDown" ? 1 : event.key === "ArrowUp" ? -1 : 0;
    // → n'ouvre le sous-menu que si le curseur du texte est au bout.
    const atEnd = input.current?.selectionStart === query.length;
    if (step && results.length) {
      event.preventDefault();
      if (action === null) select(wrap(selected + step, results.length));
      else setChosen(wrap(action + step, actions.length));
    } else if (event.key === "ArrowRight" && action === null && atEnd && actions.length) {
      event.preventDefault();
      setChosen(0);
    } else if (event.key === "ArrowLeft" && action !== null) {
      event.preventDefault();
      setChosen(null);
    } else if (event.key === "Enter") {
      event.preventDefault();
      if (action !== null) runAction(action);
      else if (target) onOpen(target.id, event.altKey);
    } else if (event.key === "Escape") {
      event.preventDefault();
      if (action !== null) setChosen(null);
      else onClose();
    }
  }

  /** Au mouvement seulement : un pointeur immobile ne doit pas changer la sélection à l'ouverture. */
  function point(position: number, event: React.MouseEvent) {
    const dx = event.clientX - pointer.current.x;
    const dy = event.clientY - pointer.current.y;
    pointer.current = { x: event.clientX, y: event.clientY };
    clearTimeout(aim.current);
    if (position === selected) return setChosen(null);
    // En route vers le sous-menu, en diagonale : on attend de voir où le pointeur s'arrête.
    if (dx > 0 && dx >= Math.abs(dy) * 0.6) aim.current = setTimeout(() => select(position), AIM_DELAY);
    else select(position);
  }

  return (
    <div className="switcher" onKeyDown={onKeyDown}>
      <div className="backdrop" onClick={onClose}>
        {backdrop.map((image, i) => <span key={i}>{image && <img src={image} alt="" />}</span>)}
      </div>
      <div className="combo">
      <div className="palette">
        <input ref={input} value={query} spellCheck={false} autoCapitalize="off" autoCorrect="off"
          placeholder={t("Aller à un service ou une action")}
          onChange={(e) => { setQuery(e.target.value); select(0); }} />
        <div className="entries" onScroll={(e) => setScrolled(e.currentTarget.scrollTop)}>
          {results.length === 0 && <p className="empty">{t("Aucun service ne correspond.")}</p>}
          {results.length > 0 && <h2>{t("Services")}</h2>}
          {results.map((service, i) => {
            const state = status[service.id];
            const position = services.indexOf(service) + 1;
            return (
              <button key={service.id} ref={i === selected ? highlighted : undefined}
                className={["entry", i === selected && (action === null ? "selected" : "open"), unloaded[service.id] && "unloaded"]
                  .filter(Boolean).join(" ")}
                onMouseMove={(e) => point(i, e)} onClick={(e) => onOpen(service.id, e.altKey)}>
                <ServiceIcon service={service} size={26} />
                <span className="text">
                  <strong>{service.name}</strong>
                  <small>{[shortAddress(service), state && statusLabel(state), unloaded[service.id] && t("déchargé")].filter(Boolean).join(" · ")}</small>
                </span>
                <span className={`dot ${state?.state ?? ""}`} />
                <span className="keys">{position <= 9 ? `⌘${position}` : ""}</span>
                <span className="chevron" aria-hidden>›</span>
              </button>
            );
          })}
        </div>
      </div>
      <div ref={column} className="side">
        {target && (
          <div ref={menu} className="submenu" style={{ top }} onMouseEnter={() => clearTimeout(aim.current)}>
            {actions.map((item, i) => (
              <button key={item.id} className={i === action ? "entry selected" : "entry"}
                onMouseMove={() => { clearTimeout(aim.current); setChosen(i); }} onClick={() => runAction(i)}>
                <span className="text">{t(item.label)}</span>
                <span className="keys">{item.keys}</span>
              </button>
            ))}
          </div>
        )}
      </div>
      </div>
    </div>
  );
}
