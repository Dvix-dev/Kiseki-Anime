import { invoke } from "@tauri-apps/api/core";

/** Estado de la conexión con un proveedor de tracking. */
export interface TrackingStatus {
  configured: boolean;
  connected: boolean;
  expiresAt: number | null;
}

/** Cuenta autenticada en un proveedor de tracking. */
export interface TrackingViewer {
  id: number;
  name: string;
  avatarUrl: string | null;
}

const DISCONNECTED: TrackingStatus = {
  configured: false,
  connected: false,
  expiresAt: null,
};

/** Indica si la app corre dentro de Tauri (y no en un navegador). */
export function isDesktopRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/** Consulta el estado de la conexión; fuera de Tauri devuelve "sin conectar". */
export async function fetchAniListStatus(): Promise<TrackingStatus> {
  if (!isDesktopRuntime()) {
    return DISCONNECTED;
  }

  return invoke<TrackingStatus>("anilist_auth_status");
}

/** Resultado de un intento de sincronización. */
export interface SyncOutcome {
  synced: number;
  pending: number;
  lastError: string | null;
}

/** Obtiene la cuenta conectada; `null` si no hay sesión. */
export async function fetchAniListViewer(): Promise<TrackingViewer | null> {
  if (!isDesktopRuntime()) {
    return null;
  }

  return invoke<TrackingViewer | null>("anilist_viewer");
}

/** Abre el navegador para autorizar la cuenta y guarda el token. */
export async function connectAniList(): Promise<TrackingStatus> {
  if (!isDesktopRuntime()) {
    throw new Error("La conexión con AniList requiere la app de escritorio");
  }

  return invoke<TrackingStatus>("anilist_connect");
}

/** Envía el progreso local pendiente a AniList. */
export async function syncAniListProgress(): Promise<SyncOutcome> {
  if (!isDesktopRuntime()) {
    throw new Error("La sincronización con AniList requiere la app de escritorio");
  }

  return invoke<SyncOutcome>("anilist_sync_progress");
}

/** Elimina el token de AniList del equipo. */
export async function disconnectAniList(): Promise<TrackingStatus> {
  if (!isDesktopRuntime()) {
    throw new Error("La conexión con AniList requiere la app de escritorio");
  }

  return invoke<TrackingStatus>("anilist_disconnect");
}
