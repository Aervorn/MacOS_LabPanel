import { describe, expect, it } from "vitest";
import en from "../crates/labpanel-core/src/en.json";
import { setLang, t } from "./i18n";

const sources = import.meta.glob<string>(["./*.{ts,tsx}", "../src-tauri/src/**/*.rs", "!./*.test.ts", "!./i18n.ts"], {
  query: "?raw",
  import: "default",
  eager: true,
});

describe("traductions", () => {
  it("chaque texte de l'interface et des menus a son anglais", () => {
    const missing: string[] = [];
    for (const [file, source] of Object.entries(sources)) {
      for (const [, text] of source.matchAll(/\b(?:t|n|tr)\(\s*"((?:[^"\\]|\\.)*)"/g)) {
        if (!(text in en)) missing.push(`${file} : ${text}`);
      }
    }
    expect(missing).toEqual([]);
    expect(Object.keys(sources).some((file) => file.endsWith("web/dialogs.rs"))).toBe(true);
  });

  it("garde les mêmes variables en anglais", () => {
    const names = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort();
    for (const [french, english] of Object.entries(en)) expect(names(english)).toEqual(names(french));
  });

  it("traduit et remplit les variables", () => {
    setLang("en");
    expect(t("Supprimer {name}…", { name: "DSM" })).toBe("Delete DSM…");
    setLang("fr");
    expect(t("Supprimer {name}…", { name: "DSM" })).toBe("Supprimer DSM…");
  });
});
