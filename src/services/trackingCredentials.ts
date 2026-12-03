import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";

/** Proveedor de tracking con credenciales OAuth. */
export type CredentialsProvider = "anilist" | "mal";

/** Vista segura de las credenciales, sin el secreto. */
export interface TrackingCredentials {
  provider: CredentialsProvider;
  clientId: string;
  redirectUri: string;
  hasSecret: boolean;
  configured: boolean;
}

/** Datos editables de las credenciales. */
export interface TrackingCredentialsInput {
  clientId: string;
  clientSecret: string;
  redirectUri: string;
}

/** Credenciales efectivas; fuera de Tauri no hay ninguna. */
export async function fetchTrackingCredentials(
  provider: CredentialsProvider,
): Promise<TrackingCredentials | null> {
  if (!isDesktopRuntime()) {
    return null;
  }

  return invoke<TrackingCredentials>("tracking_credentials", { provider });
}

/** Guarda las credenciales; un secreto vacío conserva el actual. */
export async function saveTrackingCredentials(
  provider: CredentialsProvider,
  input: TrackingCredentialsInput,
): Promise<TrackingCredentials> {
  if (!isDesktopRuntime()) {
    throw new Error("Las credenciales de tracking requieren la app de escritorio");
  }

  return invoke<TrackingCredentials>("set_tracking_credentials", { provider, input });
}
