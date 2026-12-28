// Notes de version des mises à jour, au format commun des apps Aervorn (repris de `aervorn-ui`) :
//
//     <!-- lang:en -->
//     - Fix: …
//     <!-- lang:fr -->
//     - Correction : …

/** La section de la langue choisie (l'anglais si elle manque) ; un texte sans section est rendu tel quel. */
export function notesFor(notes: string, lang: string): string {
  const sections = new Map<string, string>();
  const parts = notes.split(/<!--\s*lang:([a-z]{2})\s*-->/);
  // parts = [avant, langue, texte, langue, texte…]
  for (let i = 1; i < parts.length; i += 2) sections.set(parts[i], parts[i + 1].trim());
  if (sections.size === 0) return notes.trim();
  return sections.get(lang) ?? sections.get("en") ?? [...sections.values()][0];
}

export type Inline = { text: string; bold?: boolean; code?: boolean };
export type NoteBlock = { kind: "item" | "para"; parts: Inline[] };

/** Markdown très simple des notes : listes « - », **gras**, `code` et liens (texte seul). */
export function parseNotes(text: string): NoteBlock[] {
  return text
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => {
      const item = line.startsWith("- ") || line.startsWith("* ");
      return { kind: item ? "item" : "para", parts: inline(item ? line.slice(2) : line) };
    });
}

function inline(text: string): Inline[] {
  const out: Inline[] = [];
  let last = 0;
  for (const found of text.matchAll(/\*\*([^*]+)\*\*|`([^`]+)`|\[([^\]]+)\]\([^)]+\)/g)) {
    if (found.index > last) out.push({ text: text.slice(last, found.index) });
    if (found[1]) out.push({ text: found[1], bold: true });
    else if (found[2]) out.push({ text: found[2], code: true });
    else out.push({ text: found[3] });
    last = found.index + found[0].length;
  }
  if (last < text.length) out.push({ text: text.slice(last) });
  return out;
}
