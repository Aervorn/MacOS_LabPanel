import { notesFor, parseNotes, updateLang, useUpdater } from "aervorn-ui/updates";
import { useEffect } from "react";
import { updater } from "./updates";

/** Mise à jour disponible, avec ses notes, ou déjà installée et à relancer. */
export function UpdateDialog() {
  const { found, current, installed } = useUpdater(updater);

  useEffect(() => {
    const key = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      event.preventDefault();
      // Avant les réglages, qui se fermeraient aussi derrière.
      event.stopImmediatePropagation();
      updater.closeDialog();
    };
    window.addEventListener("keydown", key, true);
    return () => window.removeEventListener("keydown", key, true);
  }, []);

  if (!found) return null;
  const texts = updater.texts();
  const title = installed ? texts.installedTitle : texts.title;
  const blocks = parseNotes(notesFor(found.notes, updateLang(updater.language())));
  return (
    <div className="modal" onMouseDown={updater.closeDialog}>
      <div className="dialog" role="dialog" aria-modal aria-label={title} onMouseDown={(e) => e.stopPropagation()}>
        <h2>{title}</h2>
        <p>{installed ? texts.installedMessage(updater.name, found.version) : texts.message(updater.name, found.version, current || "?")}</p>
        {blocks.length > 0 && (
          <div className="update-notes">
            <h3>{texts.notes}</h3>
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
          <button onClick={updater.closeDialog}>{texts.later}</button>
          <button className="primary" autoFocus onClick={() => void updater.install()}>
            {installed ? texts.relaunch(updater.name) : texts.install}
          </button>
        </div>
      </div>
    </div>
  );
}
