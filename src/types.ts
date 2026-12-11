export type Status = { state: "online"; ms: number } | { state: "certificate" } | { state: "offline"; code: number };

export interface PageError {
  message: string;
  code: number;
  certificate: boolean;
}

export interface PageState {
  id: string;
  loading: boolean;
  error: PageError | null;
}
