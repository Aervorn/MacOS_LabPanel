import { useUpdater } from "aervorn-ui/updates";
import { t, setLang, type Lang, type Language } from "./i18n";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { About } from "./About";
import { CertificateChanged } from "./CertificateChanged";
import { Dock } from "./Dock";
import { Gear, Reload, Search } from "./icons";
import { nextZoom, recentOrder, shortcutLabel, statusLabel, touch, updateBusy, usable, versionBadge, wrap, type Kind, type Service } from "./lib";
import { Plan } from "./Plan";
import { ServiceIcon } from "./ServiceIcon";
import { Settings, type Appearance, type SettingsTab } from "./Settings";
import { Switcher, type SwitcherAction } from "./Switcher";
import { TabBar, type BarMode } from "./TabBar";
import type { PageState, Status } from "./types";
import { UpdateDialog } from "./UpdateDialog";
import { showUpdateMessages, startUpdates, updater } from "./updates";

type Overlay = { kind: "about" } | { kind: "plan" } | { kind: "switcher" } | { kind: "settings"; id?: string; tab?: SettingsTab } | { kind: "recent"; order: string[]; index: number } | null;

const GAP = 6;

interface Startup {
  services: Service[];
  selected: string | null;
  bar: BarMode;
  appearance: Appearance;
  language: Language;
  lang: Lang;
  availability: boolean;
  dockHides: boolean;
  dockDelay: string;
  unload: string;
  shortcut: string;
  planShortcut: string;
  version: string;
  previousAuto: boolean | null;
  kinds: Kind[];
}

export default function App() {
  /** Tous les services, y compris masqués ou sans adresse. */
  const [all, setAll] = useState<Service[] | null>(null);
  const services = useMemo(() => all && usable(all), [all]);
  const latest = useRef<Service[]>([]);
  latest.current = all ?? [];
  const [kinds, setKinds] = useState<Kind[]>([]);
  const [appearance, setAppearance] = useState<Appearance>("system");
  const [availability, setAvailability] = useState(true);
  const [language, setLanguage] = useState<Language>("system");
  const [lang, setCurrentLang] = useState<Lang>("fr");
  // Avant d'afficher : `t` lit cette langue partout.
  setLang(lang);
  const [dockHides, setDockHides] = useState(true);
  const [dockDelay, setDockDelay] = useState("0.5");
  const [shortcut, setShortcut] = useState("Cmd+K");
  const [planShortcut, setPlanShortcut] = useState("Shift+Cmd+K");
  const [version, setVersion] = useState("");
  const [unload, setUnload] = useState("30");
  /** Onglets déchargés de la mémoire, qui se rouvriront à la même page. */
  const [unloaded, setUnloaded] = useState<Record<string, boolean>>({});
  /** Ancien choix « Rechercher automatiquement » ; `undefined` : réglages pas encore lus, rien d'automatique avant. */
  const [previousAuto, setPreviousAuto] = useState<boolean | null>();
  const update = useUpdater(updater);
  /** Les pages ont été photographiées : la fenêtre de mise à jour peut les remplacer. */
  const [updateReady, setUpdateReady] = useState(false);
  /** Fenêtre de mise à jour, au-dessus des pages ou des réglages. */
  const updateOpen = update.dialogOpen && updateReady;
  const [current, setCurrent] = useState<string | null>(null);
  const [side, setSide] = useState<string | null>(null);
  const [recent, setRecent] = useState<string[]>([]);
  const [overlay, setOverlay] = useState<Overlay>(null);
  const [pages, setPages] = useState<Record<string, PageState>>({});
  const [status, setStatus] = useState<Record<string, Status>>({});
  const [thumbs, setThumbs] = useState<Record<string, string>>({});
  const [notice, setNotice] = useState("");
  const [bar, setBar] = useState<BarMode>("icons");
  const noticeTimer = useRef<ReturnType<typeof setTimeout>>(undefined);
  /** Message bref en bas de la fenêtre ; une phrase longue y reste plus longtemps. */
  const notify = (text: string) => {
    clearTimeout(noticeTimer.current);
    setNotice(text);
    noticeTimer.current = setTimeout(() => setNotice(""), Math.max(4000, text.length * 80));
  };
  const report = (error: unknown) => notify(String(error));
  /** Service survolé dans le dock : la barre du haut le nomme. */
  const [hovered, setHovered] = useState<string | null>(null);
  const content = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState({ width: 0, height: 0 });
  /** Bascule ⌃⇥ en cours : connue tout de suite, avant même que l'écran s'affiche. */
  const cycling = useRef<{ order: string[]; index: number } | null>(null);
  /** Dernier écran qui a reçu le clavier : on ne le redonne qu'à un changement. */
  const focused = useRef("");

  const byId = (id: string | null) => services?.find((s) => s.id === id);
  const shown = [current, side].filter((id): id is string => !!id);
  /** Un écran de l'interface remplace les pages (vues natives, que le HTML ne peut pas recouvrir). */
  const covered = !!overlay || updateOpen;

  useEffect(() => {
    invoke<Startup>("startup").then((start) => {
      setBar(start.bar);
      setKinds(start.kinds);
      setAppearance(start.appearance);
      setLanguage(start.language);
      setCurrentLang(start.lang);
      setAvailability(start.availability);
      setDockHides(start.dockHides);
      setDockDelay(start.dockDelay);
      setUnload(start.unload);
      setShortcut(start.shortcut);
      setPlanShortcut(start.planShortcut);
      setVersion(start.version);
      setPreviousAuto(start.previousAuto);
      const tabs = usable(start.services);
      const first = tabs.find((s) => s.id === start.selected) ?? tabs[0];
      setAll(start.services);
      setCurrent(first?.id ?? null);
      setRecent(first ? [first.id] : []);
      // Rien à afficher : on commence par les réglages.
      if (!first) setOverlay({ kind: "settings" });
    });
  }, []);

  // Une vue native, que les pages ne peuvent pas cacher.
  useEffect(() => void invoke("toast", { text: notice }), [notice]);

  // Mises à jour : 4 s après le lancement, puis toutes les 24 h, même fenêtre masquée (Rust rappelle alors l'heure).
  useEffect(() => {
    if (previousAuto === undefined) return;
    return startUpdates(previousAuto);
  }, [previousAuto]);
  useEffect(() => {
    showUpdateMessages(notify, () => setNotice(""));
    const due = listen("update-due", () => updater.checkIfDue());
    return () => void due.then((stop) => stop());
  }, []);
  useEffect(() => {
    if (update.dialogOpen) handlers.current.openUpdate();
    else setUpdateReady(false);
  }, [update.dialogOpen]);

  // Un service retiré, masqué ou sans adresse quitte l'écran ; il en faut toujours un affiché.
  useEffect(() => {
    if (!services) return;
    const has = (id: string | null) => services.some((s) => s.id === id);
    if (!has(current)) setCurrent(services[0]?.id ?? null);
    if (side && !has(side)) setSide(null);
  }, [services, current, side]);

  // Disponibilité : tout de suite, puis chaque minute (toutes les 15 s pour un service en panne),
  // au retour sur l'app, et dès qu'une adresse change.
  const targets = services?.map((s) => `${s.id} ${s.url} ${s.allowsSelfSignedCertificate}`).sort().join("|");
  useEffect(() => {
    setStatus({});
    if (!services || !availability) return;
    const down = new Set<string>();
    let lastRun = 0;
    const check = (onlyDown = false) => {
      if (!onlyDown) lastRun = Date.now();
      latest.current.filter((s) => s.isVisible && s.url && (!onlyDown || down.has(s.id))).forEach((s) =>
        invoke<Status | null>("probe", { id: s.id }).then((result) => {
          if (!result) return;
          if (result.state === "offline") down.add(s.id);
          else down.delete(s.id);
          setStatus((old) => ({ ...old, [s.id]: result }));
        }),
      );
    };
    check();
    const timer = setInterval(() => check(Date.now() - lastRun < 55_000), 15_000);
    const active = listen("active", () => {
      if (Date.now() - lastRun > 15_000) check();
    });
    return () => {
      clearInterval(timer);
      active.then((stop) => stop());
    };
    // Pas de nouvelle vérification quand on change seulement l'ordre ou le nom.
  }, [targets, availability]);

  /** Garde l'image des pages affichées, sans retarder la bascule de plus de 150 ms. */
  const capture = useCallback(async () => {
    if (overlay) return;
    const all = Promise.all(
      shown.map(async (id) => {
        const image = await invoke<string | null>("web_snapshot", { id });
        if (image) setThumbs((old) => ({ ...old, [id]: image }));
      }),
    );
    await Promise.race([all, new Promise((resolve) => setTimeout(resolve, 150))]);
  }, [overlay, current, side]);

  async function open(id: string, beside = false) {
    await capture();
    setOverlay(null);
    if (beside && id !== current) {
      setSide((old) => (old === id ? null : id));
    } else {
      if (id === side) setSide(null);
      setCurrent(id);
      setRecent((old) => touch(old, id));
    }
  }

  /** Rangement depuis le Plan : onglets et ⌘1–⌘9 suivent. Les services sans onglet ne bougent pas. */
  function reorder(ids: string[]) {
    setAll((old) => {
      if (!old) return old;
      const queue = ids.map((id) => old.find((s) => s.id === id)!);
      return old.map((s) => (ids.includes(s.id) ? queue.shift()! : s));
    });
    invoke("reorder", { ids }).catch(report);
  }

  /** La page sera recréée : son état et sa miniature ne valent plus. */
  function discard(id: string) {
    const without = <T,>(old: Record<string, T>) => Object.fromEntries(Object.entries(old).filter(([key]) => key !== id));
    setPages(without);
    setThumbs(without);
    setUnloaded(without);
  }

  /** Renvoie l'erreur, déjà affichée. */
  function updateService(id: string, patch: Partial<Service>): Promise<string | null> {
    const old = latest.current.find((s) => s.id === id);
    if (!old) return Promise.resolve(null);
    const next = { ...old, ...patch };
    // Affiché tout de suite : la modification suivante part de celle-ci.
    latest.current = latest.current.map((s) => (s.id === id ? next : s));
    setAll(latest.current);
    return invoke<Service[]>("save_service", { service: next })
      .then((saved) => {
        const now = saved.find((s) => s.id === id);
        if (now && (now.url !== old.url || now.allowsSelfSignedCertificate !== old.allowsSelfSignedCertificate
          || now.darkens !== old.darkens || !now.isVisible)) {
          discard(id);
        }
        setAll(saved);
        return null;
      })
      .catch((error) => {
        report(error);
        return String(error);
      });
  }

  const addService = (kind: string) =>
    invoke<{ services: Service[]; id: string }>("add_service", { kind }).then((added) => {
      setAll(added.services);
      return added.id;
    }).catch((error) => {
      report(error);
      return null;
    });

  function removeService(id: string) {
    invoke<Service[]>("remove_service", { id }).then((rest) => { discard(id); setAll(rest); }).catch(report);
  }

  function resetServices() {
    invoke<Service[]>("reset_services").then((fresh) => {
      all?.forEach((s) => discard(s.id));
      setSide(null);
      setCurrent(null);
      setRecent([]);
      setAll(fresh);
    }).catch(report);
  }

  function forget(id: string) {
    invoke("web_forget", { id }).then(() => discard(id)).catch(report);
  }

  function choose(name: "bar" | "appearance" | "availability" | "dockhide" | "dockdelay" | "unload", value: string) {
    invoke("set_choice", { name, value }).catch(report);
  }

  async function toggleSettings() {
    if (overlay?.kind === "settings") return setOverlay(null);
    cycling.current = null;
    await capture();
    setOverlay({ kind: "settings", tab: "general" });
  }

  /** Comme ⌘R ; le clavier retourne ensuite dans la page. */
  function reload() {
    if (!current) return;
    invoke("web_action", { id: current, action: "reload" }).then(() => invoke("web_focus", { id: current }));
  }

  async function togglePlan() {
    if (overlay) return setOverlay(null);
    await capture();
    setOverlay({ kind: "plan" });
  }

  async function openUpdate() {
    cycling.current = null;
    await capture();
    if (!updater.getState().dialogOpen) return;
    // Les réglages restent derrière ; les autres écrans se ferment.
    setOverlay((old) => (old?.kind === "settings" ? old : null));
    setUpdateReady(true);
  }

  async function showAbout() {
    cycling.current = null;
    await capture();
    setOverlay({ kind: "about" });
  }

  async function toggleSwitcher() {
    if (overlay?.kind === "switcher") return setOverlay(null);
    cycling.current = null;
    await capture();
    setOverlay({ kind: "switcher" });
  }

  async function runAction(action: SwitcherAction, id: string) {
    if (action === "edit") return setOverlay({ kind: "settings", id });
    if (action === "unload" || action === "browser") {
      setOverlay(null);
      await invoke("web_action", { id, action });
      return;
    }
    await open(id);
    await invoke("web_action", { id, action });
  }

  const isLoaded = (id: string) => id in pages || shown.includes(id);

  function showMenu(id: string) {
    invoke("tab_menu", { id, loaded: isLoaded(id), current, side }).catch(report);
  }

  function runMenu(action: string, id: string) {
    if (action === "side") return open(id, true);
    if (action === "edit") return setOverlay({ kind: "settings", id });
    if (action === "hide") return updateService(id, { isVisible: false });
    invoke("web_action", { id, action }).catch(report);
  }

  async function cycle(direction: 1 | -1) {
    if (!services || services.length < 2) return;
    const running = cycling.current;
    if (running) {
      running.index = wrap(running.index + direction, running.order.length);
      setOverlay((old) => (old?.kind === "recent" ? { ...old, index: running.index } : old));
      return;
    }
    const order = recentOrder(recent, services.map((s) => s.id));
    const state = { order, index: wrap(direction, order.length) };
    cycling.current = state;
    await capture();
    // ⌃ a pu être relâché pendant la capture : la bascule est alors déjà faite.
    if (cycling.current === state) setOverlay({ kind: "recent", order, index: state.index });
  }

  function commitCycle() {
    const running = cycling.current;
    if (!running) return;
    cycling.current = null;
    open(running.order[running.index]);
  }

  // Les écouteurs sont posés une fois ; ils passent par cette référence pour voir l'état du moment.
  const handlers = useRef({
    openUpdate: () => {}, menu: (_: string) => {}, released: () => {}, dock: (_: string, __: boolean) => {}, dockMenu: (_: string) => {},
  });
  handlers.current = {
    openUpdate,
    released: commitCycle,
    dock: open,
    dockMenu: showMenu,
    menu: (action) => {
      // La fenêtre de mise à jour attend une réponse.
      if (update.dialogOpen) return;
      if (action.startsWith("tab:")) {
        const [, what, id] = action.split(":");
        runMenu(what, id);
      } else if (action === "settings") toggleSettings();
      else if (action === "updates") updater.check("request");
      else if (action === "about") showAbout();
      // Pendant les réglages, les autres raccourcis ne font rien.
      else if (overlay?.kind === "settings") return;
      else if (action === "switcher") toggleSwitcher();
      else if (action === "plan") togglePlan();
      else if (action === "recent-next") cycle(1);
      else if (action === "recent-previous") cycle(-1);
      else if (action === "unsplit") setSide(null);
      else if (action.startsWith("go:")) open(action.slice(3));
      else if (action.startsWith("zoom-")) {
        const shownService = byId(current);
        const step = action === "zoom-in" ? 1 : action === "zoom-out" ? -1 : 0;
        if (shownService && !overlay) updateService(shownService.id, { zoom: nextZoom(shownService.zoom, step) });
      }
      else if (current && !overlay) invoke("web_action", { id: current, action });
    },
  };

  useEffect(() => {
    const unlisten = [
      listen<string>("menu", (e) => handlers.current.menu(e.payload)),
      listen("control-released", () => handlers.current.released()),
      listen<BarMode>("bar", (e) => setBar(e.payload)),
      listen<{ id: string; beside: boolean }>("dock", (e) => handlers.current.dock(e.payload.id, e.payload.beside)),
      listen<string>("dock-menu", (e) => handlers.current.dockMenu(e.payload)),
      listen<string | null>("dock-hover", (e) => setHovered(e.payload)),
      listen<{ id: string; state: "unloaded" | "closed" | "restored" }>("unloaded", ({ payload: { id, state } }) => {
        const without = <T,>(old: Record<string, T>) => Object.fromEntries(Object.entries(old).filter(([key]) => key !== id));
        // La miniature reste : le Plan la montre encore.
        if (state !== "restored") setPages(without);
        setUnloaded((old) => (state === "unloaded" ? { ...old, [id]: true } : without(old)));
      }),
      listen<PageState>("page", (e) => setPages((old) => ({ ...old, [e.payload.id]: e.payload }))),
      listen<boolean>("download", (e) => {
        notify(e.payload ? t("Téléchargement terminé") : t("Le téléchargement a échoué"));
      }),
      // L'action est faite, mais une partie a échoué (refus du trousseau).
      listen<string>("problem", (e) => report(e.payload)),
    ];
    return () => unlisten.forEach((promise) => promise.then((stop) => stop()));
  }, []);

  useEffect(() => {
    const element = content.current;
    if (!element) return;
    const observer = new ResizeObserver(() => setSize({ width: element.clientWidth, height: element.clientHeight }));
    observer.observe(element);
    return () => observer.disconnect();
  }, [services]);

  // Place les pages natives. Elles couvrent tout ce qui est en HTML : on les retire sous un écran
  // plein cadre, et à l'endroit d'une page en erreur.
  useLayoutEffect(() => {
    const element = content.current;
    if (!element || !services) return;
    const box = element.getBoundingClientRect();
    const width = shown.length > 1 ? (box.width - GAP) / 2 : box.width;
    const panes = covered
      ? []
      : shown
          .map((id, i) => ({ id, x: box.left + i * (width + GAP), y: box.top, width, height: box.height }))
          .filter((pane) => !pages[pane.id]?.error);
    const target = covered ? "ui" : (current ?? "");
    const moved = focused.current !== target;
    focused.current = target;
    invoke("web_layout", { panes, keep: shown })
      .then(() => {
        if (!moved) return;
        return covered ? invoke("ui_focus") : invoke("web_focus", { id: target });
      })
      .catch(report);
  }, [services, current, side, covered, pages, size]);

  if (!services) return null;

  const named = bar === "dock" ? byId(hovered ?? current) : undefined;
  const namedState = named && status[named.id];
  const badge = versionBadge(update, updater);

  return (
    <>
      <header data-tauri-drag-region>
        <button className={current && pages[current]?.loading ? "tab loading" : "tab"} disabled={!current || !!overlay}
          title={t("Recharger la page (⌘R)")} aria-label={t("Recharger la page")} onClick={reload}>
          <Reload />
        </button>
        {bar === "dock" ? (
          <div className="title" data-tauri-drag-region>
            {named && (
              <>
                <ServiceIcon service={named} size={16} />
                <strong>{named.name}</strong>
                <span>{[named.host, namedState && statusLabel(namedState)].filter(Boolean).join(" · ")}</span>
              </>
            )}
          </div>
        ) : (
          <TabBar mode={bar} unloaded={unloaded} services={services} current={current} side={side} status={status}
            onOpen={open} onMenu={showMenu} onMore={(ids) => invoke("overflow_menu", { ids }).catch(report)} />
        )}
        <button className="tab version-badge" title={badge.title} disabled={!update.enabled || updateBusy(update)}
          onClick={() => void (update.installed ? updater.install() : updater.check("row"))}>
          <span className={`dot ${badge.dot}`} />
          {badge.label}
        </button>
        <button className="tab" title={shortcut === "none" ? t("Aller à un service") : t("Aller à un service ({keys})", { keys: shortcutLabel(shortcut) })}
          aria-label={t("Aller à un service")} onClick={toggleSwitcher}>
          <Search />
        </button>
        <button className="tab" onClick={togglePlan}>{t("Plan")} {planShortcut !== "none" && <kbd>{shortcutLabel(planShortcut)}</kbd>}</button>
        <button className="tab" title={t("Réglages (⌘,)")} aria-label={t("Réglages")} onClick={toggleSettings}>
          <Gear />
        </button>
      </header>

      <main ref={content}>
        {services.length === 0 && (
          <p className="empty">
            {t("Aucun service avec une adresse. Ouvre les réglages (⌘,) pour en ajouter une.")}
          </p>
        )}
        <div className="panes">
          {shown.map((id) => {
            const page = pages[id];
            const service = byId(id);
            return (
              <div key={id} className="pane">
                {page?.error?.change && service ? (
                  <CertificateChanged service={service} change={page.error.change}
                    onRetry={() => invoke("web_action", { id, action: "home" })}
                    onTrust={({ address, current: fingerprint }) => invoke("trust_certificate", { id, address, fingerprint }).catch(report)} />
                ) : page?.error && service ? (
                  <div className="failure">
                    <ServiceIcon service={service} size={44} />
                    <h1>{t("{name} ne répond pas comme prévu", { name: service.name })}</h1>
                    <p>{page.error.message}{page.error.code !== null && ` (${page.error.code})`}</p>
                    <div>
                      <button onClick={() => invoke("web_action", { id, action: "home" })}>{t("Réessayer")}</button>
                      {page.error.certificate && !service.allowsSelfSignedCertificate && (
                        <button className="primary" onClick={() => updateService(id, { allowsSelfSignedCertificate: true })}>{t("Faire confiance")}</button>
                      )}
                    </div>
                  </div>
                ) : (
                  page?.loading && <p className="empty">{t("Chargement…")}</p>
                )}
              </div>
            );
          })}
        </div>

        {/* Les pages sont masquées sous la fenêtre de mise à jour : leur image les remplace. */}
        {updateOpen && !overlay && (
          <div className="backdrop still">
            {shown.map((id) => <span key={id}>{thumbs[id] && <img src={thumbs[id]} alt="" />}</span>)}
          </div>
        )}
        {overlay?.kind === "about" && (
          <About version={version} backdrop={shown.map((id) => thumbs[id])} onClose={() => setOverlay(null)} />
        )}
        {overlay?.kind === "switcher" && (
          <Switcher unloaded={unloaded} services={services} status={status} backdrop={shown.map((id) => thumbs[id])}
            current={current} side={side} loaded={isLoaded}
            onOpen={open} onAction={runAction} onClose={() => setOverlay(null)} />
        )}
        {overlay?.kind === "plan" && (
          <Plan unloaded={unloaded} services={services} current={current} thumbs={thumbs} status={status}
            onOpen={open} onReorder={reorder} onClose={() => setOverlay(null)} />
        )}
        {overlay?.kind === "recent" && (
          <div className="overlay recent">
            <div className="strip">
              {overlay.order.slice(0, 6).concat(overlay.index >= 6 ? [overlay.order[overlay.index]] : []).map((id) => {
                const service = byId(id)!;
                return (
                  <button key={id} className={id === overlay.order[overlay.index] ? "tile selected" : "tile"}
                    onClick={() => { cycling.current = null; open(id); }}>
                    <span className="thumb">
                      {thumbs[id] ? <img src={thumbs[id]} alt="" /> : <ServiceIcon service={service} size={34} />}
                    </span>
                    <span className="caption">
                      <ServiceIcon service={service} size={14} />
                      <span className="name">{service.name}</span>
                    </span>
                  </button>
                );
              })}
            </div>
          </div>
        )}
      </main>

      {bar === "dock" && (
        <Dock unloaded={unloaded} services={services} current={current} side={side} status={status} hidden={covered}
          autoHides={dockHides} delay={Number(dockDelay)}
          width={size.width} />
      )}

      {overlay?.kind === "settings" && (
        <Settings services={all!} kinds={kinds} status={status} initial={overlay.id ?? current} bar={bar}
          language={language}
          onLanguage={(value) => {
            setLanguage(value);
            invoke<Lang>("set_language", { language: value }).then(setCurrentLang).catch(report);
          }}
          appearance={appearance} availability={availability} dockHides={dockHides}
          dockDelay={dockDelay} onDockDelay={(delay) => { setDockDelay(delay); choose("dockdelay", delay); }}
          unload={unload} onUnload={(value) => { setUnload(value); choose("unload", value); }}
          shortcut={shortcut}
          onShortcut={(value) => { setShortcut(value); invoke("set_shortcut", { target: "switcher", value }).catch(report); }}
          planShortcut={planShortcut}
          onPlanShortcut={(value) => { setPlanShortcut(value); invoke("set_shortcut", { target: "plan", value }).catch(report); }}
          onDockHides={(on) => { setDockHides(on); choose("dockhide", on ? "on" : "off"); }}
          onUpdate={updateService} onAdd={addService} onRemove={removeService} onForget={forget} onReset={resetServices}
          onBar={(value) => { setBar(value); choose("bar", value); }}
          onAppearance={(value) => { setAppearance(value); choose("appearance", value); }}
          onAvailability={(on) => { setAvailability(on); choose("availability", on ? "on" : "off"); }}
          request={overlay} onClose={() => setOverlay(null)} />
      )}

      {updateOpen && <UpdateDialog />}
      {/* Le message affiché par la vue native, pour VoiceOver. */}
      <div className="announcement" role="status">{notice}</div>
    </>
  );
}
