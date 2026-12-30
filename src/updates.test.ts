import { beforeEach, describe, expect, it, vi } from "vitest";

// Le branchement de LabPanel sur `aervorn-ui` ; le comportement lui-même est testé là-bas.
type Handler = (args: { onProgress: { onmessage: (message: unknown) => void } }) => unknown;
const commands: Record<string, Handler> = {};
const calls: string[] = [];
const store = new Map<string, string>();

vi.mock("@tauri-apps/api/app", () => ({ getVersion: async () => "0.3.4", getIdentifier: async () => "io.github.aervorn.labpanel" }));
vi.mock("@tauri-apps/api/core", () => ({
  Channel: class { onmessage = () => {}; },
  invoke: async (name: string, args: never) => {
    calls.push(name);
    return commands[name]?.(args) ?? null;
  },
}));

const found = { version: "0.4.0", notes: "<!-- lang:en -->\n- Fix\n<!-- lang:fr -->\n- Correction" };

async function load() {
  vi.resetModules();
  const updates = await import("./updates");
  const messages: string[] = [];
  const cleared = vi.fn();
  updates.showUpdateMessages((text) => messages.push(text), cleared);
  return { ...updates, messages, cleared };
}

beforeEach(() => {
  calls.length = 0;
  store.clear();
  for (const name of Object.keys(commands)) delete commands[name];
  const target = { addEventListener: () => {}, removeEventListener: () => {} };
  vi.stubEnv("DEV", false);
  vi.stubGlobal("window", target);
  vi.stubGlobal("document", { ...target, visibilityState: "visible", documentElement: {} });
  vi.stubGlobal("localStorage", { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => void store.set(k, v) });
});

describe("mises à jour", () => {
  it("installe, montre l'avancement, puis relance", async () => {
    const { updater, messages } = await load();
    const seen: unknown[] = [];
    updater.subscribe(() => seen.push([updater.getState().phase, updater.getState().percent]));
    commands.update_check = () => found;
    commands.update_install = ({ onProgress }) => {
      onProgress.onmessage({ event: "downloading", part: 0.425 });
      onProgress.onmessage({ event: "downloaded" });
    };
    await updater.check("request");
    expect(updater.getState()).toMatchObject({ found, dialogOpen: true });
    await updater.install();
    expect(calls).toEqual(["update_check", "update_install", "downloading", "update_relaunch"]);
    expect(seen).toContainEqual(["downloading", 42]);
    expect(seen).toContainEqual(["installing", 42]);
    expect(messages).toEqual(["Téléchargement de la mise à jour…"]);
  });

  it("relance sans retélécharger si la première relance a échoué", async () => {
    const { updater } = await load();
    commands.update_check = () => found;
    commands.update_relaunch = () => Promise.reject("boom");
    await updater.check("request");
    await updater.install();
    expect(updater.getState()).toMatchObject({ installed: true, phase: "idle" });
    await updater.install();
    expect(calls.filter((name) => name === "update_install")).toHaveLength(1);
    expect(calls.filter((name) => name === "update_relaunch")).toHaveLength(2);
  });

  it("ne se relance pas pendant une saisie ou un téléchargement", async () => {
    const { updater, messages } = await load();
    const { addDraft } = await import("./drafts");
    commands.update_check = () => found;
    const stop = addDraft(() => ({ lost: "l'adresse de DSM n'est pas appliquée." }));
    await updater.check("request");
    await updater.install();
    expect(messages.at(-1)).toBe("La mise à jour est installée, mais LabPanel n'a pas pu se relancer : l'adresse de DSM n'est pas appliquée. Clique ensuite sur « Relancer LabPanel ».");
    stop();
    commands.downloading = () => true;
    await updater.install();
    expect(messages.at(-1)).toContain("un téléchargement est en cours.");
    expect(calls).not.toContain("update_relaunch");
    commands.downloading = () => false;
    await updater.install();
    expect(calls.filter((name) => name === "update_install")).toHaveLength(1);
    expect(calls.at(-1)).toBe("update_relaunch");
  });

  it("retire le message affiché à l'ouverture de la fenêtre", async () => {
    const { updater, cleared } = await load();
    commands.update_check = () => Promise.reject("operation timed out");
    await updater.check("request");
    expect(cleared).not.toHaveBeenCalled();
    commands.update_check = () => found;
    await updater.check("request");
    expect(updater.getState().dialogOpen).toBe(true);
    expect(cleared).toHaveBeenCalledTimes(1);
  });

  it("traduit une erreur du plugin, dans la langue de l'interface", async () => {
    const { updater, messages } = await load();
    commands.update_check = () => Promise.reject("error sending request for url (https://github.com/x)");
    await updater.check("request");
    // `resetModules` : la même instance que celle lue par `updates.ts`.
    (await import("./i18n")).setLang("en");
    await updater.check("request");
    expect(messages).toEqual([
      "Impossible de rechercher les mises à jour : le serveur n'a pas répondu correctement. Vérifie ta connexion.",
      "Couldn't check for updates: the server didn't answer correctly. Check your connection.",
    ]);
  });

  it("reprend une seule fois le choix d'avant", async () => {
    const first = await load();
    first.startUpdates(false)();
    expect(first.updater.getState().auto).toBe(false);
    first.updater.setAuto(true);
    const next = await load();
    next.startUpdates(false)();
    expect(next.updater.getState().auto).toBe(true);
  });

  it("ne cherche rien dans une app compilée avec --debug", async () => {
    vi.stubEnv("TAURI_ENV_DEBUG", "true");
    const { updater, messages } = await load();
    await updater.check("request");
    expect(calls).toEqual([]);
    expect(messages).toEqual(["Désactivées en développement."]);
    vi.unstubAllEnvs();
  });
});
