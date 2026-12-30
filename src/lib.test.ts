import { updateTexts, type Updater, type UpdaterState } from "aervorn-ui/updates";
import { describe, expect, it } from "vitest";
import {
  bestGrid, filterServices, fitTabs, isReservedShortcut, moveTo, quickScore, rankServices, recentOrder,
  iconVariant, nextZoom, searchIcons, shortcutFromKey, shortcutLabel, touch, updateBusy, versionBadge, wrap, type Service,
} from "./lib";

const service = (id: string, name: string, host: string): Service => ({
  id, name, host, url: `http://${host}`, kind: "custom", address: host, icon: { symbol: {} }, symbolName: "globe", colorHex: "#000000",
  isVisible: true, allowsSelfSignedCertificate: false, zoom: 1, keepsAlive: false, autoLogin: "off", darkens: false,
});
const list = [service("a", "DSM", "nas"), service("b", "Home Assistant", "ha"), service("c", "Dockhand", "nas")];

describe("Plan et bascule", () => {
  it("cherche par nom, initiales et machine", () => {
    // « ha » : initiales de Home Assistant, et aussi « DockHAnd »
    expect(filterServices(list, "ha").map((s) => s.id)).toEqual(["b", "c"]);
    expect(filterServices(list, "assist").map((s) => s.id)).toEqual(["b"]);
    expect(filterServices(list, "nas").map((s) => s.id)).toEqual(["a", "c"]);
    expect(filterServices(list, " DOCK ").map((s) => s.id)).toEqual(["c"]);
  });
  it("déplace une carte", () => {
    expect(moveTo(["a", "b", "c"], "a", 2)).toEqual(["b", "c", "a"]);
    expect(moveTo(["a", "b", "c"], "c", 0)).toEqual(["c", "a", "b"]);
  });
  it("range douze services en 4 × 3 sans défiler", () => {
    expect(bestGrid(12, 1400, 750).columns).toBe(4);
    expect(bestGrid(40, 800, 400).tile).toBe(170);
  });
  it("garde le service actif dans la barre", () => {
    expect(fitTabs([50, 50, 50], 170, 2, 5, 40)).toEqual([0, 1, 2]);
    expect(fitTabs([50, 50, 50, 50], 170, 3, 5, 40)).toEqual([0, 3]);
    expect(fitTabs([50, 50, 50, 50], 170, 0, 5, 40)).toEqual([0, 1]);
  });
  it("suit l'ordre de dernière utilisation", () => {
    expect(touch(["a", "b"], "b")).toEqual(["b", "a"]);
    expect(recentOrder(["c", "x"], ["a", "b", "c"])).toEqual(["c", "a", "b"]);
    expect(wrap(-1, 3)).toBe(2);
  });
});

it("cherche une icône officielle", () => {
  const names = ["adguard-home", "home-assistant", "homarr", "proxmox"];
  expect(searchIcons("Home", names)).toEqual(["home-assistant", "adguard-home"]);
  expect(searchIcons("Proxmox.PNG ", names)).toEqual(["proxmox"]);
  expect(searchIcons("", names, 2)).toHaveLength(2);
});

describe("Sélecteur rapide", () => {
  it("classe comme la version Swift", () => {
    expect(quickScore("dsm", "DSM")).toBe(1000);
    expect(quickScore("assist", "Home Assistant")).toBe(600);
    expect(quickScore("ha", "Home Assistant")).toBe(500);
    expect(quickScore("pmx", "Proxmox")).toBe(100);
    expect(quickScore("zzz", "Proxmox")).toBeNull();
    expect(rankServices(list, "ha").map((s) => s.id)).toEqual(["b", "c"]);
    expect(rankServices(list, "nas").map((s) => s.id)).toEqual(["a", "c"]);
  });

  it("lit et affiche les raccourcis", () => {
    const key = { keyCode: 75, metaKey: true, ctrlKey: false, altKey: false, shiftKey: false };
    expect(shortcutFromKey(key)).toBe("Cmd+K");
    expect(shortcutFromKey({ ...key, altKey: true, shiftKey: true })).toBe("Alt+Shift+Cmd+K");
    expect(shortcutFromKey({ ...key, metaKey: false })).toBeNull();
    expect(shortcutLabel("Alt+Shift+Cmd+K")).toBe("⌥⇧⌘K");
    expect(isReservedShortcut("Shift+Cmd+H")).toBe(true);
    expect(isReservedShortcut("Cmd+K")).toBe(false);
  });
});

it("iconVariant ne change de logo qu'en mode sombre", () => {
  const names = new Set(["unifi", "unifi-dark", "proxmox-light"]);
  expect(iconVariant("proxmox", true, names)).toBe("proxmox-light");
  expect(iconVariant("proxmox", false, names)).toBe("proxmox");
  expect(iconVariant("unifi", false, names)).toBe("unifi");
  expect(iconVariant("unifi", true, new Set())).toBe("unifi");
});

it("nextZoom avance par pas de 5 %, dans les limites", () => {
  expect(nextZoom(1, 1)).toBe(1.05);
  expect(nextZoom(1.1, 1)).toBe(1.15);
  expect(nextZoom(1, -1)).toBe(0.95);
  expect(nextZoom(0.5, -1)).toBe(0.5);
  expect(nextZoom(2, 1)).toBe(2);
  expect(nextZoom(1.7, 0)).toBe(1);
});

describe("indicateur de version", () => {
  const updater = { name: "LabPanel", texts: () => updateTexts("fr") } as Updater;
  const rest: UpdaterState = {
    enabled: true, current: "0.3.4", phase: "idle", percent: null, found: null, installed: false, upToDate: false,
    lastCheck: null, auto: true, dialogOpen: false,
  };
  const found = { version: "0.4.0", notes: "" };
  const badge = (state: Partial<UpdaterState>) => {
    const { dot, label } = versionBadge({ ...rest, ...state }, updater);
    return [dot, label];
  };

  it("vert à jour, rouge si une mise à jour attend", () => {
    expect(badge({ upToDate: true })).toEqual(["online", "0.3.4"]);
    expect(badge({ found })).toEqual(["offline", "Mise à jour 0.4.0"]);
    expect(badge({ found, phase: "checking" })).toEqual(["offline", "Mise à jour 0.4.0"]);
    expect(badge({ found, phase: "downloading", percent: 42 })).toEqual(["offline", "Téléchargement… 42 %"]);
    expect(badge({ found, phase: "installing" })).toEqual(["offline", "Installation…"]);
  });

  it("propose de relancer une version déjà installée", () => {
    expect(badge({ found, installed: true })).toEqual(["offline", "Relancer LabPanel"]);
  });

  it("n'annonce pas « à jour » sans l'avoir vérifié", () => {
    expect(badge({})).toEqual(["unknown", "0.3.4"]);
    expect(badge({ upToDate: true, phase: "checking" })).toEqual(["unknown", "0.3.4"]);
    expect(badge({ enabled: false, upToDate: true })).toEqual(["unknown", "0.3.4"]);
  });

  it("ne répond plus pendant une installation, mais montre une version trouvée pendant une recherche", () => {
    expect(updateBusy({ ...rest, phase: "checking" })).toBe(true);
    expect(updateBusy({ ...rest, phase: "checking", found })).toBe(false);
    expect(updateBusy({ ...rest, phase: "downloading", found })).toBe(true);
    expect(updateBusy({ ...rest, found })).toBe(false);
  });
});
