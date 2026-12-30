import { useEffect, useRef } from "react";

// Saisies des Réglages pas encore enregistrées : à vérifier avant que LabPanel se relance pour une mise à jour.

export interface Draft {
  /** Enregistre la saisie ; renvoie l'erreur. Absent : c'est à l'utilisateur de décider. */
  save?: () => Promise<string | null>;
  /** Ce qui serait perdu, à la suite de « LabPanel n'a pas pu se relancer : ». */
  lost?: string;
}

const entries = new Set<() => Draft | null>();

/** `read` : la saisie en cours au moment où on la demande, ou `null`. Renvoie de quoi la retirer. */
export function addDraft(read: () => Draft | null) {
  entries.add(read);
  return () => void entries.delete(read);
}

export function useDraft(draft: Draft | null) {
  const latest = useRef(draft);
  latest.current = draft;
  useEffect(() => addDraft(() => latest.current), []);
}

/** Enregistre ce qui peut l'être ; renvoie ce qui empêche de relancer, ou `null`. */
export async function settleDrafts(): Promise<string | null> {
  const drafts = [...entries].map((read) => read()).filter((draft) => draft !== null);
  let reason: string | null = null;
  // L'un après l'autre : chaque enregistrement part du service modifié par le précédent.
  for (const draft of drafts) reason = (await draft.save?.()) ?? reason;
  return reason ?? drafts.find((draft) => draft.lost)?.lost ?? null;
}
