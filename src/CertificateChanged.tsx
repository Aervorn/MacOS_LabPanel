import { t } from "./i18n";
import type { Service } from "./lib";
import { ServiceIcon } from "./ServiceIcon";
import type { PageError } from "./types";

type Change = NonNullable<PageError["change"]>;

interface Props {
  service: Service;
  change: Change;
  onRetry: () => void;
  onTrust: (change: Change) => void;
}

/** Deux lignes de seize octets : plus simple à comparer, et jamais coupées au milieu d'un octet. */
const twoLines = (fingerprint: string) => fingerprint.replace(/^((?:\w\w:){16})/, "$1\n");

/** Le certificat d'un service n'est plus celui retenu : rien ne passe sans accord. */
export function CertificateChanged({ service, change, onRetry, onTrust }: Props) {
  return (
    <div className="failure certificate-changed">
      <ServiceIcon service={service} size={44} />
      <h1>{t("Le certificat de {name} a changé", { name: service.name })}</h1>
      <p>{t("C'est normal si tu viens de le renouveler ou de réinstaller le service. Sinon, un autre appareil se fait peut-être passer pour lui : vérifie l'empreinte avant d'accepter.")}</p>
      <dl>
        <dt>{t("Adresse")}</dt>
        <dd>{change.address}</dd>
        <dt>{t("Ancienne empreinte (SHA-256)")}</dt>
        <dd className="mono">{twoLines(change.known)}</dd>
        <dt>{t("Nouvelle empreinte (SHA-256)")}</dt>
        <dd className="mono">{twoLines(change.current)}</dd>
      </dl>
      <div>
        <button onClick={onRetry}>{t("Réessayer")}</button>
        <button onClick={() => onTrust(change)}>{t("Faire confiance au nouveau certificat")}</button>
      </div>
    </div>
  );
}
