export type Status = { state: "online"; ms: number } | { state: "certificate" } | { state: "offline"; code: number };

export interface PageError {
  message: string;
  /** Code d'erreur de macOS, s'il y en a un. */
  code: number | null;
  certificate: boolean;
  /** Le certificat n'est plus celui que LabPanel a retenu. */
  change: { address: string; known: string; current: string } | null;
}

export interface PageState {
  id: string;
  loading: boolean;
  error: PageError | null;
}
