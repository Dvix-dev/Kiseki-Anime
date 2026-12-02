import { invoke } from "@tauri-apps/api/core";

/** Estado de la conexión con AniList devuelto por el backend. */
export interface AniListStatus {
  configured: boolean;
  connected: boolean;
  expiresAt: number | null;
}

/** Cuenta autenticada en AniList. */
export interface AniListViewer {
  id: number;
  name: string;
  avatarUrl: string | null;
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

/** Resultado de un intento de sincronización. */
export interface SyncOutcome {
  synced: number;
  pending: number;
  lastError: string | null;
}

/** Obtiene la cuenta conectada; `null` si no hay sesión. */
export async function fetchAniListViewer(): Promise<AniListViewer | null> {
  if (!isDesktopRuntime()) {
    return null;
  }

  return invoke<AniListViewer | null>("anilist_viewer");
}

/** Abre el navegador para autorizar la cuenta y guarda el token. */
export async function connectAniList(): Promise<AniListStatus> {
  if (!isDesktopRuntime()) {
    throw new Error("La conexión con AniList requiere la app de escritorio");
  }

  return invoke<AniListStatus>("anilist_connect");
}

/** Envía el progreso local pendiente a AniList. */
export async function syncAniListProgress(): Promise<SyncOutcome> {
  if (!isDesktopRuntime()) {
    throw new Error("La sincronización con AniList requiere la app de escritorio");
  }

  return invoke<SyncOutcome>("anilist_sync_progress");
}

/** Elimina el token de AniList del equipo. */
export async function disconnectAniList(): Promise<AniListStatus> {
  if (!isDesktopRuntime()) {
    throw new Error("La conexión con AniList requiere la app de escritorio");
  }

  return invoke<AniListStatus>("anilist_disconnect");
}
