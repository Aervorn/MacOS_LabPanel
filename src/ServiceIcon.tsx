import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { CDN, useDark, useIconNames } from "./iconCatalog";
import { iconVariant, type Service } from "./lib";

/** Images fournies par l'app (symboles SF, fichiers importés), demandées une seule fois. */
const cache = new Map<string, Promise<string | null>>();

function useNative(command: "symbol_icon" | "file_icon", name: string | null) {
  const [image, setImage] = useState<{ key: string; data: string | null }>({ key: "", data: null });
  const key = name ? `${command}:${name}` : "";
  useEffect(() => {
    if (!name) return;
    let request = cache.get(key);
    if (!request) {
      request = invoke<string | null>(command, { name }).catch(() => null);
      cache.set(key, request);
    }
    request.then((data) => setImage({ key, data }));
  }, [key]);
  return image.key === key ? image.data : null;
}

/** Icône officielle, image importée ou symbole SF sur la couleur du service ; l'initiale à défaut. */
export function ServiceIcon({ service, size }: { service: Service; size: number }) {
  const { icon } = service;
  const dark = useDark();
  const names = useIconNames("dashboard" in icon);
  const slug = "dashboard" in icon ? iconVariant(icon.dashboard.slug, dark, names) : null;
  /** Nom d'icône officielle introuvable. */
  const [failed, setFailed] = useState<string | null>(null);
  const file = useNative("file_icon", "file" in icon ? icon.file.name : null);
  const symbol = useNative("symbol_icon", "symbol" in icon || slug === failed ? service.symbolName : null);

  if (slug && slug !== failed) {
    return (
      <img className="icon" src={`${CDN}/png/${slug}.png`} width={size} height={size} alt=""
        onError={() => setFailed(slug)} />
    );
  }
  if (file) return <img className="icon" src={file} width={size} height={size} alt="" />;
  return (
    <span className="icon letter" style={{ width: size, height: size, background: service.colorHex, fontSize: size * 0.55 }}>
      {symbol ? <span className="symbol" style={{ maskImage: `url(${symbol})` }} /> : service.name.slice(0, 1)}
    </span>
  );
}
