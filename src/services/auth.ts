import { invoke } from "@tauri-apps/api/core";

/** Estado de la conexión con AniList devuelto por el backend. */
export interface AniListStatus {
  configured: boolean;
  connected: boolean;
  expiresAt: number | null;
}

const DISCONNECTED: AniListStatus = {
  configured: false,
  connected: false,
  expiresAt: null,
};

/** Indica si la app corre dentro de Tauri (y no en un navegador). */
export function isDesktopRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/** Consulta el estado de la conexión; fuera de Tauri devuelve "sin conectar". */
export async function fetchAniListStatus(): Promise<AniListStatus> {
  if (!isDesktopRuntime()) {
    return DISCONNECTED;
  }

  return invoke<AniListStatus>("anilist_auth_status");
}

/** Abre el navegador para autorizar la cuenta y guarda el token. */
export async function connectAniList(): Promise<AniListStatus> {
  if (!isDesktopRuntime()) {
    throw new Error("La conexión con AniList requiere la app de escritorio");
  }

  return invoke<AniListStatus>("anilist_connect");
}

/** Elimina el token de AniList del equipo. */
export async function disconnectAniList(): Promise<AniListStatus> {
  if (!isDesktopRuntime()) {
    throw new Error("La conexión con AniList requiere la app de escritorio");
  }

  return invoke<AniListStatus>("anilist_disconnect");
}
