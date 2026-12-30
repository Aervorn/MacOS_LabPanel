import { afterEach, expect, it } from "vitest";
import { addDraft, settleDrafts, type Draft } from "./drafts";

const stops: (() => void)[] = [];
const add = (draft: Draft | null) => stops.push(addDraft(() => draft));
afterEach(() => stops.splice(0).forEach((stop) => stop()));

it("rien en cours : la relance peut avoir lieu", async () => {
  add(null);
  expect(await settleDrafts()).toBeNull();
});

it("enregistre ce qui peut l'être, même si autre chose empêche de relancer", async () => {
  const saved: string[] = [];
  add({ lost: "adresse" });
  add({ save: async () => (saved.push("nom"), null) });
  add({ save: async () => (saved.push("symbole"), null) });
  expect(await settleDrafts()).toBe("adresse");
  expect(saved).toEqual(["nom", "symbole"]);
});

it("un enregistrement raté empêche de relancer", async () => {
  add({ save: async () => "disque plein" });
  add({ save: async () => null });
  expect(await settleDrafts()).toBe("disque plein");
});

it("une saisie quittée ne compte plus", async () => {
  addDraft(() => ({ lost: "adresse" }))();
  expect(await settleDrafts()).toBeNull();
});
