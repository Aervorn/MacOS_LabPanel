import { progressLabel, updateLang, useUpdater } from "aervorn-ui/updates";
import { t, type Language } from "./i18n";
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { cleanSlug, DEFAULT_PLAN_SHORTCUT, DEFAULT_SHORTCUT, nextZoom, searchIcons, statusLabel, updateBusy, type AutoLogin, type Kind, type Service } from "./lib";
import { CDN, loadCatalog } from "./iconCatalog";
import { useDraft } from "./drafts";
import { ServiceIcon } from "./ServiceIcon";
import type { BarMode } from "./TabBar";
import type { Status } from "./types";
import { ShortcutRecorder } from "./ShortcutRecorder";
import { updater } from "./updates";

export type Appearance = "system" | "light" | "dark";
export type SettingsTab = "services" | "general" | "updates";

interface Props {
  services: Service[];
  kinds: Kind[];
  status: Record<string, Status>;
  initial: string | null;
  bar: BarMode;
  appearance: Appearance;
  language: Language;
  onLanguage: (language: Language) => void;
  availability: boolean;
  dockHides: boolean;
  onDockHides: (on: boolean) => void;
  dockDelay: string;
  shortcut: string;
  onShortcut: (value: string) => void;
  unload: string;
  onUnload: (minutes: string) => void;
  planShortcut: string;
  onPlanShortcut: (value: string) => void;
  onDockDelay: (delay: string) => void;
  /** Renvoie l'erreur, déjà affichée. */
  onUpdate: (id: string, patch: Partial<Service>) => Promise<string | null>;
  /** `null` : l'ajout a échoué. */
  onAdd: (kind: string) => Promise<string | null>;
  onRemove: (id: string) => void;
  onForget: (id: string) => void;
  onReset: () => void;
  onBar: (bar: BarMode) => void;
  onAppearance: (appearance: Appearance) => void;
  onAvailability: (on: boolean) => void;
  /** Page demandée à l'ouverture ; un nouvel objet à chaque demande. */
  request: { tab?: SettingsTab; id?: string };
  onClose: () => void;
}

/** Réglages (⌘,), affichés à la place des pages. Chaque choix s'enregistre tout de suite. */
export function Settings(props: Props) {
  const { services, kinds, onClose } = props;
  const [tab, setTab] = useState<SettingsTab>(props.request.tab ?? "services");
  const [editing, setEditing] = useState(props.initial ?? services[0]?.id ?? null);
  // « Modifier » sur un service, réglages déjà ouverts : on passe à ce service.
  useEffect(() => {
    const { tab, id } = props.request;
    if (tab) setTab(tab);
    else if (id) {
      setTab("services");
      setEditing(id);
    }
  }, [props.request]);
  const [adding, setAdding] = useState(false);
  const service = services.find((s) => s.id === editing) ?? services[0];
  const update = useUpdater(updater);

  /** Un champ en cours de saisie s'enregistre en perdant le clavier. */
  const close = () => {
    (document.activeElement as HTMLElement | null)?.blur();
    onClose();
  };

  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      if (adding) setAdding(false);
      else close();
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });

  return (
    <div className="settings">
      <header data-tauri-drag-region>
        <h1 data-tauri-drag-region>{t("Réglages")}</h1>
        <Segmented value={tab} onChange={setTab}
          options={[["services", "Services"], ["general", t("Général")], ["updates", updater.texts().rest]]} />
        <span className="spacer" data-tauri-drag-region />
        {/* La pastille de version est cachée par cet écran : sans ce bouton, rien ne dirait comment relancer. */}
        {update.installed && (
          <button className="tab active" disabled={updateBusy(update)} onClick={() => void updater.install()}>
            {progressLabel(update, updater)}
          </button>
        )}
        <button className="tab" onClick={close}>{t("Terminé")}</button>
      </header>

      <div className="settings-body">
        {tab === "general" ? <General {...props} /> : tab === "updates" ? <UpdatesPage /> : (
          <>
            <div className="chips">
              {services.map((s) => (
                <button key={s.id} className={s.id === service?.id ? "tab active" : s.isVisible ? "tab" : "tab hidden-service"}
                  title={s.url ?? t("Adresse à saisir")} onClick={() => setEditing(s.id)}>
                  <ServiceIcon service={s} size={16} />
                  {s.name}
                  {!s.url && <span className="dot certificate" />}
                </button>
              ))}
              <button className="tab" aria-expanded={adding} onClick={() => setAdding(!adding)}>{t("+ Ajouter")}</button>
            </div>
            {adding && (
              <div className="chips choices">
                {kinds.map((kind) => (
                  <button key={kind.id} className="tab"
                    onClick={() => { setAdding(false); props.onAdd(kind.id).then((id) => id && setEditing(id)); }}>
                    {kind.id === "custom" ? t("Service personnalisé") : kind.name}
                  </button>
                ))}
              </div>
            )}
            {service
              ? <Editor key={service.id} {...props} service={service}
                  kind={kinds.find((k) => k.id === service.kind) ?? kinds[kinds.length - 1]} />
              : <p className="note">{t("Aucun service : ajoutes-en un.")}</p>}
          </>
        )}
      </div>
    </div>
  );
}

function General({ onReset, unload, onUnload, language, onLanguage, bar, appearance, availability, dockHides, onDockHides, dockDelay, onDockDelay, shortcut, onShortcut, planShortcut, onPlanShortcut, onBar, onAppearance, onAvailability }: Props) {
  return (
    <div className="column">
      <Section title={t("Apparence")}
        footer={t("Les pages qui le permettent (Home Assistant, AdGuard, Zigbee2MQTT…) suivent aussi le mode clair ou sombre.")}>
        <Line label={t("Thème")}>
          <Segmented value={appearance} onChange={onAppearance}
            options={[["system", t("Système")], ["light", t("Clair")], ["dark", t("Sombre")]]} />
        </Line>
      </Section>
      <Section title={t("Langue")}
        footer={t("Système suit la langue du Mac. Les boîtes de dialogue de macOS suivent ce choix au prochain lancement.")}>
        <Line label={t("Langue de l'interface")}>
          <Segmented value={language} onChange={onLanguage}
            options={[["system", t("Système")], ["fr", "Français"], ["en", "English"]]} />
        </Line>
      </Section>
      <Section title={t("Navigation")}
        footer={bar === "dock" ? t("Masqué, le dock apparaît quand le pointeur touche le bas de la fenêtre. Toujours affiché, il cache le bas de la page.") : undefined}>
        <Line label={t("Style")}>
          <Segmented value={bar} onChange={onBar}
            options={[["icons", t("Icônes")], ["names", t("Noms")], ["dock", t("Dock en bas")]]} />
        </Line>
        {bar === "dock" && <Toggle label={t("Masquer le dock automatiquement")} checked={dockHides} onChange={onDockHides} />}
        {bar === "dock" && dockHides && (
          <Line label={t("Délai avant de se masquer")}>
            <Segmented value={dockDelay} onChange={onDockDelay}
              options={[["0.2", t("0,2 s")], ["0.5", t("0,5 s")], ["1", t("1 s")], ["2", t("2 s")]]} />
          </Line>
        )}
      </Section>
      <Section title={t("Raccourcis clavier")}
        footer={t("Si une page utilise déjà un raccourci (⌘K dans Dockhand, par exemple), choisis-en un autre ou aucun : la touche reviendra à la page.")}>
        <Line label={t("Sélecteur rapide")}>
          <ShortcutRecorder value={shortcut} fallback={DEFAULT_SHORTCUT} taken={planShortcut} onChange={onShortcut} />
        </Line>
        <Line label={t("Le Plan")}>
          <ShortcutRecorder value={planShortcut} fallback={DEFAULT_PLAN_SHORTCUT} taken={shortcut} onChange={onPlanShortcut} />
        </Line>
      </Section>
      <Section title={t("Mémoire")}
        footer={t("Un onglet déchargé libère sa mémoire et apparaît atténué ; il se rouvre à la même page. Si le Mac manque de mémoire, les onglets en arrière-plan sont déchargés sans attendre.")}>
        <Line label={t("Décharger les onglets inactifs")}>
          <Segmented value={unload} onChange={onUnload}
            options={[["0", t("Jamais")], ["5", t("5 min")], ["15", t("15 min")], ["30", t("30 min")], ["60", t("1 h")]]} />
        </Line>
      </Section>
      <Section title={t("Disponibilité")}
        footer={t("Pastille verte si le service répond, orange si son certificat n'est pas accepté, rouge s'il ne répond pas.")}>
        <Toggle label={t("Vérifier chaque minute que les services répondent")} checked={availability} onChange={onAvailability} />
      </Section>
      <div className="remove">
        <Confirm label={t("Rétablir les services par défaut…")} confirm={t("Rétablir")}
          warning={t("Les neuf services de départ reviennent, sans adresse. Les adresses, l'ordre des onglets et les services ajoutés sont perdus ; les cookies et les identifiants enregistrés sont effacés, aussi pour LabPanel 0.2.3.")}
          onConfirm={onReset} />
      </div>
    </div>
  );
}

function UpdatesPage() {
  const state = useUpdater(updater);
  const { enabled, current, phase, found, installed, upToDate, lastCheck, auto } = state;
  const texts = updater.texts();
  const date = lastCheck
    && new Date(lastCheck).toLocaleString(updateLang(updater.language()), { dateStyle: "medium", timeStyle: "short" });
  const busy = updateBusy(state);
  const progress = progressLabel(state, updater);
  return (
    <div className="column">
      <Section title={texts.rest} footer={enabled ? texts.help(updater.name) : texts.disabled}>
        <Line label={texts.installed(current)}>
          <span className="note">
            {found && !installed ? texts.availableRow(found.version) : upToDate && !busy ? texts.upToDateRow(updater.name) : ""}
          </span>
          <button className={found && !busy ? "tab active" : progress ? "tab progress" : "tab"} disabled={!enabled || busy}
            onClick={() => void (installed ? updater.install() : updater.check("request"))}>
            {progress ?? (found ? texts.show : phase === "checking" ? texts.checking : texts.checkNow)}
          </button>
        </Line>
        <Toggle label={texts.auto} checked={auto} disabled={!enabled} onChange={updater.setAuto} />
        <div className="row"><span className="value">{date ? texts.lastCheck(date) : texts.neverChecked}</span></div>
      </Section>
    </div>
  );
}

function Editor({ service, kind, status, onUpdate, onRemove, onForget }: Props & { service: Service; kind: Kind }) {
  const id = service.id;
  const update = (patch: Partial<Service>) => onUpdate(id, patch);
  const [name, setName] = useState(service.name);
  // L'adresse n'est appliquée qu'à la validation : sinon chaque frappe rechargerait la page.
  const [address, setAddress] = useState(service.address);
  const [preview, setPreview] = useState<string | null>(null);
  const changed = address.trim() !== service.address;
  const valid = !address.trim() || !!preview;

  useEffect(() => {
    invoke<string | null>("complete_address", { address, kind: service.kind }).then(setPreview);
  }, [address]);

  const apply = () => valid && update({ address: address.trim() });
  /** Un onglet garde toujours un nom : un champ vidé reprend l'ancien. */
  const saveName = async () => {
    const clean = name.trim() || service.name;
    setName(clean);
    return clean !== service.name ? update({ name: clean }) : null;
  };
  useDraft(name !== service.name ? { save: saveName } : null);
  useDraft(changed ? { lost: t("l'adresse de {name} n'est pas appliquée.", { name: service.name }) } : null);
  const state = status[id];

  return (
    <div className="columns">
      <div className="column">
      <Section title={t("Service")} aside={state && (
        <span className="note"><span className={`dot ${state.state}`} /> {statusLabel(state)}</span>
      )}>
        <label className="field">
          {t("Nom")}
          <input value={name} onChange={(e) => setName(e.target.value)} onBlur={saveName}
            onKeyDown={(e) => e.key === "Enter" && saveName()} />
        </label>
        <label className="field">
          {t("Adresse")}
          <input value={address} placeholder={kind.example} spellCheck={false} autoCapitalize="off" autoCorrect="off"
            onChange={(e) => setAddress(e.target.value)} onKeyDown={(e) => e.key === "Enter" && apply()} />
        </label>
        {changed && (
          <div className="row">
            <span className={valid ? "note mono" : "note bad"}>
              {valid ? (preview ? `→ ${preview}` : "") : t("Adresse non valable : http(s)://hôte[:port]")}
            </span>
            <span className="spacer" />
            <button className="tab" onClick={() => setAddress(service.address)}>{t("Annuler")}</button>
            <button className="tab active" disabled={!valid} onClick={apply}>{t("Appliquer")}</button>
          </div>
        )}
        <Toggle label={t("Afficher l'onglet")} checked={service.isVisible} onChange={(isVisible) => update({ isVisible })} />
      </Section>

      <Autofill service={service} update={update} />
      </div>

      <div className="column">
        <Section title={t("Icône et couleur")}>
          <IconRows service={service} kind={kind} update={update} />
        </Section>
        <Section title={t("Avancé")}>
          <div>
            <Toggle label={t("Accepter un certificat auto-signé")} checked={service.allowsSelfSignedCertificate}
              onChange={(allowsSelfSignedCertificate) => update({ allowsSelfSignedCertificate })} />
            <p className="note">{t("Le certificat est retenu à la première connexion. S'il change, LabPanel te demande avant de l'accepter.")}</p>
          </div>
          <Toggle label={t("Ne jamais décharger cet onglet")} checked={service.keepsAlive}
            onChange={(keepsAlive) => update({ keepsAlive })} />
          <div>
            <Toggle label={t("Assombrir la page en mode sombre")} checked={service.darkens} onChange={(darkens) => update({ darkens })} />
            <p className="note">{t("Pour une page qui reste blanche. À laisser décoché si elle a son propre thème sombre.")}</p>
          </div>
          <div className="row">
            {t("Zoom de la page")}
            <span className="spacer" />
            <span className="value">{t("{percent} %", { percent: Math.round(service.zoom * 100) })}</span>
            <button className="tab" aria-label={t("Réduire")} disabled={service.zoom <= 0.5}
              onClick={() => update({ zoom: nextZoom(service.zoom, -1) })}>−</button>
            <button className="tab" aria-label={t("Agrandir")} disabled={service.zoom >= 2}
              onClick={() => update({ zoom: nextZoom(service.zoom, 1) })}>+</button>
          </div>
          <div>
            <Confirm label={t("Effacer les cookies et les données…")} confirm={t("Effacer")}
              warning={t("Tu seras déconnecté de ce service, aussi dans LabPanel 0.2.3. L'identifiant enregistré est gardé.")} onConfirm={() => onForget(id)} />
          </div>
        </Section>
      </div>

      <div className="remove">
        <Confirm label={t("Supprimer {name}…", { name: service.name })} confirm={t("Supprimer")}
          warning={t("Son onglet disparaît, et ses cookies et son identifiant enregistré sont effacés, aussi pour LabPanel 0.2.3.")}
          onConfirm={() => onRemove(id)} />
      </div>
    </div>
  );
}

function IconRows({ service, kind, update }: { service: Service; kind: Kind; update: (patch: Partial<Service>) => Promise<string | null> }) {
  const mode = "dashboard" in service.icon ? "official" : "symbol" in service.icon ? "symbol" : "image";
  const current = "dashboard" in service.icon ? service.icon.dashboard.slug : "";
  const suggested = kind.slug ?? cleanSlug(service.name).replace(/ /g, "-");
  const [browsing, setBrowsing] = useState(false);
  const [symbol, setSymbol] = useState(service.symbolName);
  const [error, setError] = useState("");

  const saveSymbol = async () => (symbol !== service.symbolName ? update({ symbolName: symbol.trim() }) : null);
  useDraft(symbol !== service.symbolName ? { save: saveSymbol } : null);

  const choose = () =>
    invoke<string | null>("choose_icon")
      .then((name) => { setError(""); if (name) update({ icon: { file: { name } } }); })
      .catch((e) => setError(String(e)));

  function select(next: "official" | "symbol" | "image") {
    setBrowsing(false);
    if (next === "official") update({ icon: { dashboard: { slug: suggested } } });
    else if (next === "symbol") update({ icon: { symbol: {} } });
    else choose();
  }

  return (
    <>
      <Line label={t("Icône")}>
        <ServiceIcon service={service} size={26} />
        <Segmented value={mode} onChange={select}
          options={[["official", t("Officielle")], ["symbol", t("Symbole")], ["image", "Image"]]} />
      </Line>
      {mode === "official" && (
        <>
          <div className="row">
            <span className="mono">{current}</span>
            <span className="spacer" />
            <button className="tab" onClick={() => setBrowsing(!browsing)}>{browsing ? t("Fermer") : t("Parcourir…")}</button>
          </div>
          {browsing && <IconBrowser initial={current} onPick={(slug) => { setBrowsing(false); update({ icon: { dashboard: { slug } } }); }} />}
        </>
      )}
      {mode === "symbol" && (
        <label className="field">
          {t("Symbole SF")}
          <input className="mono" value={symbol} spellCheck={false} autoCapitalize="off" autoCorrect="off"
            onChange={(e) => setSymbol(e.target.value)}
            onBlur={saveSymbol} onKeyDown={(e) => e.key === "Enter" && saveSymbol()} />
        </label>
      )}
      {mode === "image" && <div className="row"><button className="tab" onClick={choose}>{t("Choisir une autre image…")}</button></div>}
      {error && <p className="note bad">{error}</p>}
      <label className="row">
        {t("Couleur")}
        <span className="spacer" />
        <input type="color" value={service.colorHex.toLowerCase()}
          onChange={(e) => update({ colorHex: e.target.value.toUpperCase() })} />
      </label>
      <div className="row">
      <button className="tab" onClick={() => {
        setSymbol(kind.symbol);
        update({
          icon: kind.slug ? { dashboard: { slug: kind.slug } } : { symbol: {} },
          symbolName: kind.symbol,
          colorHex: kind.color,
        });
      }}>{t("Icône et couleur par défaut")}</button>
      </div>
    </>
  );
}

function IconBrowser({ initial, onPick }: { initial: string; onPick: (slug: string) => void }) {
  const [query, setQuery] = useState(initial);
  const [names, setNames] = useState<string[] | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    loadCatalog().then(setNames).catch(() => setFailed(true));
  }, []);

  const results = names ? searchIcons(query, names) : [];

  return (
    <div className="browser">
      <input autoFocus value={query} placeholder={t("Rechercher une icône")} spellCheck={false}
        onFocus={(e) => e.currentTarget.select()} onChange={(e) => setQuery(e.target.value)} />
      {failed && <p className="note bad">{t("La liste des icônes n'a pas pu être téléchargée.")}</p>}
      {names && results.length === 0 && <p className="note">{t("Aucune icône ne correspond.")}</p>}
      <div className="icons">
        {results.map((name) => (
          <button key={name} title={name} onClick={() => onPick(name)}>
            <img src={`${CDN}/png/${name}.png`} width={32} height={32} alt={name} loading="lazy" />
          </button>
        ))}
      </div>
    </div>
  );
}

function Autofill({ service, update }: { service: Service; update: (patch: Partial<Service>) => void }) {
  const id = service.id;
  /** Identifiant enregistré ; `null` : rien dans le trousseau. */
  const [stored, setStored] = useState<string | null>(null);
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [message, setMessage] = useState<{ text: string; bad?: boolean } | null>(null);
  /** « Supprimer » demande d'abord confirmation. */
  const [removing, setRemoving] = useState(false);
  const typed = username !== (stored ?? "") || !!password;
  useDraft(typed ? { lost: t("l'identifiant de {name} n'est pas enregistré.", { name: service.name }) } : null);
  const canSave = stored === null ? !!password : username !== stored || !!password;

  useEffect(() => {
    invoke<string | null>("credential_username", { id }).then((name) => {
      setStored(name);
      setUsername(name ?? "");
    });
  }, [id]);

  function save() {
    if (!canSave) return;
    invoke("credential_save", { id, username, password: password || null })
      .then(() => {
        setStored(username.trim());
        setUsername(username.trim());
        setPassword("");
        // Un premier identifiant sert à être rempli : sans cela, le mode resterait sur « Désactivé »
        // (réglage d'origine, ou remis par une suppression) et rien ne se passerait.
        if (stored === null && service.autoLogin === "off") update({ autoLogin: "fill" });
        setMessage({ text: t("Enregistré dans le trousseau") });
      })
      .catch((error) => setMessage({ text: String(error), bad: true }));
  }

  function remove() {
    setRemoving(false);
    invoke("credential_delete", { id })
      .then(() => {
        setStored(null);
        setUsername("");
        setPassword("");
        setMessage(null);
        update({ autoLogin: "off" });
      })
      .catch((error) => setMessage({ text: String(error), bad: true }));
  }

  return (
    <Section title={t("Connexion automatique")}
      footer={t("L'identifiant reste dans le trousseau de ton Mac et n'est donné qu'à l'adresse de ce service (protocole, hôte et port). Après un échec, pas de nouvel envoi avant deux minutes. ⌥⌘L remplit la page à tout moment.")}>
      <Line label={t("Mode")}>
        <Segmented value={service.autoLogin} onChange={(autoLogin: AutoLogin) => update({ autoLogin })}
          options={[["off", t("Désactivé")], ["fill", t("Remplir")], ["fillAndSubmit", t("Remplir et valider")]]} />
      </Line>
      <label className="field">
        {t("Identifiant")}
        <input value={username} autoComplete="username" spellCheck={false} autoCapitalize="off" autoCorrect="off"
          onChange={(e) => { setUsername(e.target.value); setMessage(null); }} />
      </label>
      <label className="field">
        {t("Mot de passe")}
        <input type="password" value={password} autoComplete="current-password"
          placeholder={stored === null ? "" : t("Inchangé")}
          onChange={(e) => { setPassword(e.target.value); setMessage(null); }}
          onKeyDown={(e) => e.key === "Enter" && save()} />
      </label>
      {removing ? (
        <div className="confirm">
          <p className="note">{t("L'identifiant est effacé du trousseau et la connexion automatique de ce service est désactivée.")}</p>
          <div className="row">
            <span className="spacer" />
            <button className="tab" onClick={() => setRemoving(false)}>{t("Annuler")}</button>
            <button className="tab danger" onClick={remove}>{t("Supprimer")}</button>
          </div>
        </div>
      ) : (
        <div className="row">
          <span className={message?.bad ? "note bad" : "note"}>
            {message?.text ?? (stored !== null ? t("Rangé dans le trousseau") : "")}
          </span>
          <span className="spacer" />
          {stored !== null && <button className="tab danger" onClick={() => setRemoving(true)}>{t("Supprimer…")}</button>}
          <button className="tab active" disabled={!canSave} onClick={save}>{t("Enregistrer")}</button>
        </div>
      )}
    </Section>
  );
}

/** Un groupe de réglages : un titre, une boîte dont chaque enfant est une ligne, une explication. */
function Section({ title, aside, footer, children }: {
  title?: string; aside?: ReactNode; footer?: string; children: ReactNode;
}) {
  return (
    <section>
      {title && <h2>{title}{aside}</h2>}
      <div className="box">{children}</div>
      {footer && <p className="note">{footer}</p>}
    </section>
  );
}

/** Libellé à gauche, réglage à droite. */
function Line({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="row">
      {label}
      <span className="spacer" />
      {children}
    </div>
  );
}

function Segmented<T extends string>({ value, options, onChange }: {
  value: T;
  options: [T, string][];
  onChange: (value: T) => void;
}) {
  return (
    <div className="segmented">
      {options.map(([option, label]) => (
        <button key={option} aria-pressed={option === value} onClick={() => option !== value && onChange(option)}>
          {label}
        </button>
      ))}
    </div>
  );
}

function Toggle({ label, checked, disabled, onChange }: {
  label: string;
  checked: boolean;
  disabled?: boolean;
  onChange: (on: boolean) => void;
}) {
  return (
    <label className="row">
      {label}
      <span className="spacer" />
      <input type="checkbox" checked={checked} disabled={disabled} onChange={(e) => onChange(e.target.checked)} />
    </label>
  );
}

/** Action destructrice : un premier clic explique, un second confirme. */
function Confirm({ label, warning, confirm, onConfirm }: { label: string; warning: string; confirm: string; onConfirm: () => void }) {
  const [asking, setAsking] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  // En bas de page, l'explication et ses boutons doivent rester visibles.
  useEffect(() => { if (asking) box.current?.scrollIntoView({ block: "nearest" }); }, [asking]);
  if (!asking) return <button className="tab danger" onClick={() => setAsking(true)}>{label}</button>;
  return (
    <div className="confirm" ref={box}>
      <p className="note">{warning}</p>
      <div className="row">
        <span className="spacer" />
        <button className="tab" onClick={() => setAsking(false)}>{t("Annuler")}</button>
        <button className="tab danger" onClick={() => { setAsking(false); onConfirm(); }}>{confirm}</button>
      </div>
    </div>
  );
}
