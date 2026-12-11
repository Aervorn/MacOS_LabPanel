import { t } from "./i18n";
import { invoke } from "@tauri-apps/api/core";
import { useEffect } from "react";
import appIcon from "../src-tauri/icons/128x128@2x.png";

// « À propos de LabPanel » (`AboutView.swift`, même style que Flux et Nuvora). Une fenêtre dans la page
// plutôt qu'une seconde fenêtre de macOS.

interface Props {
  version: string;
  /** Images des pages affichées, pour les garder visibles derrière. */
  backdrop: (string | undefined)[];
  onClose: () => void;
}

const open = (link: "github" | "dashboard") => invoke("open_link", { link }).catch(() => undefined);

export function About({ version, backdrop, onClose }: Props) {
  useEffect(() => {
    const key = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      event.preventDefault();
      onClose();
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, [onClose]);

  return (
    <div className="switcher">
      <div className="backdrop" onClick={onClose}>
        {backdrop.map((image, i) => <span key={i}>{image && <img src={image} alt="" />}</span>)}
      </div>
      <div className="about">
        <img src={appIcon} alt="" width={112} height={112} draggable={false} />
        <h2>LabPanel</h2>
        <p className="version">Version {version}</p>
        <p>{t("Les interfaces web de ton homelab réunies dans une seule fenêtre, un onglet par service.")}</p>
        <div className="credits">
          <span>{t("Créé par Aervorn, avec l'aide de Claude.")}</span>
          <span>{t("Fait avec Tauri, Rust et React.")}</span>
          <span>
            {t("Icônes des services :")} <button onClick={() => open("dashboard")}>Dashboard Icons</button> (Apache 2.0)
          </span>
          <span>{t("Sans lien avec les éditeurs des services affichés ; leurs logos leur appartiennent.")}</span>
        </div>
        <button className="source" onClick={() => open("github")}>{t("Code source sur GitHub")}</button>
      </div>
    </div>
  );
}
