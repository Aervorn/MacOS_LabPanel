import { useEffect } from "react";
import { currentLang, t } from "./i18n";
import { notesFor, parseNotes } from "./notes";

interface Props {
  /** Version proposée. */
  version: string;
  /** Version installée. */
  current: string;
  notes: string | null;
  onInstall: () => void;
  onClose: () => void;
}

/** Mise à jour disponible, avec ses notes : la même fenêtre que dans Glypho. */
export function UpdateDialog({ version, current, notes, onInstall, onClose }: Props) {
  useEffect(() => {
    const key = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      event.preventDefault();
      // Avant les réglages, qui se fermeraient aussi derrière.
      event.stopImmediatePropagation();
      onClose();
    };
    window.addEventListener("keydown", key, true);
    return () => window.removeEventListener("keydown", key, true);
  }, [onClose]);

  const blocks = parseNotes(notesFor(notes ?? "", currentLang()));
  return (
    <div className="modal" onMouseDown={onClose}>
      <div className="dialog" role="dialog" aria-modal aria-label={t("Mise à jour disponible")} onMouseDown={(e) => e.stopPropagation()}>
        <h2>{t("Mise à jour disponible")}</h2>
        <p>{t("LabPanel {version} est disponible — tu as la {current}.", { version, current })}</p>
        {blocks.length > 0 && (
          <div className="update-notes">
            <h3>{t("Nouveautés")}</h3>
            <ul>
              {blocks.map((block, i) => (
                <li key={i} className={block.kind === "item" ? undefined : "plain"}>
                  {block.parts.map((part, j) =>
                    part.bold ? <strong key={j}>{part.text}</strong> : part.code ? <code key={j}>{part.text}</code> : part.text)}
                </li>
              ))}
            </ul>
          </div>
        )}
        <div className="actions">
          <button onClick={onClose}>{t("Plus tard")}</button>
          <button className="primary" autoFocus onClick={onInstall}>{t("Installer et relancer")}</button>
        </div>
      </div>
    </div>
  );
}
