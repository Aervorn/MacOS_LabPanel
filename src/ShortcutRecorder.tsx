import { t } from "./i18n";
import { useEffect, useState } from "react";
import { isReservedShortcut, shortcutFromKey, shortcutLabel } from "./lib";

/** Choix d'un raccourci : clic, puis la combinaison voulue (Échap annule). `taken` : celui de l'autre réglage. */
export function ShortcutRecorder({ value, fallback, taken, onChange }: {
  value: string; fallback: string; taken: string; onChange: (value: string) => void;
}) {
  const [recording, setRecording] = useState(false);
  const [refused, setRefused] = useState("");

  useEffect(() => {
    if (!recording) return;
    // En capture : ni les réglages (Échap) ni les menus ne doivent voir ces touches.
    const key = (event: KeyboardEvent) => {
      event.preventDefault();
      event.stopPropagation();
      if (event.key === "Escape") return setRecording(false);
      const shortcut = shortcutFromKey(event);
      if (!shortcut) return;
      if (isReservedShortcut(shortcut) || shortcut === taken) return setRefused(t("{keys} est déjà pris.", { keys: shortcutLabel(shortcut) }));
      setRefused("");
      setRecording(false);
      onChange(shortcut);
    };
    window.addEventListener("keydown", key, true);
    return () => window.removeEventListener("keydown", key, true);
  }, [recording, onChange, taken]);

  const set = (shortcut: string) => { setRecording(false); setRefused(""); onChange(shortcut); };

  return (
    <>
      <div className="row">
        <button className="tab mono" onClick={() => { setRefused(""); setRecording(!recording); }}>
          {recording ? t("Tape le raccourci…") : shortcutLabel(value)}
        </button>
        {value !== "none" && <button className="tab" onClick={() => set("none")}>{t("Aucun")}</button>}
        {value !== fallback && fallback !== taken && (
          <button className="tab" onClick={() => set(fallback)}>{t("Rétablir {keys}", { keys: shortcutLabel(fallback) })}</button>
        )}
      </div>
      {refused && <p className="note bad">{refused}</p>}
    </>
  );
}
