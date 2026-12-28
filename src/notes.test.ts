import { describe, expect, it } from "vitest";
import { notesFor, parseNotes } from "./notes";

describe("notes de version", () => {
  const both = "<!-- lang:en -->\n- Fix\n<!-- lang:fr -->\n- Correction\n";

  it("garde la section de la langue, ou l'anglais", () => {
    expect(notesFor(both, "fr")).toBe("- Correction");
    expect(notesFor(both, "en")).toBe("- Fix");
    expect(notesFor(both, "de")).toBe("- Fix");
  });

  it("accepte les notes sans section (versions jusqu'à la 0.3.3)", () => {
    expect(notesFor("- Une ligne\n", "fr")).toBe("- Une ligne");
    expect(notesFor("", "fr")).toBe("");
  });

  it("lit les listes, le gras, le code et les liens", () => {
    expect(parseNotes("Intro\n\n- Le **Plan** et `ha`, [détails](https://exemple.fr).")).toEqual([
      { kind: "para", parts: [{ text: "Intro" }] },
      { kind: "item", parts: [
        { text: "Le " }, { text: "Plan", bold: true }, { text: " et " }, { text: "ha", code: true },
        { text: ", " }, { text: "détails" }, { text: "." },
      ] },
    ]);
  });
});
