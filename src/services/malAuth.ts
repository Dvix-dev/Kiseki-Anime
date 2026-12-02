import { invoke } from "@tauri-apps/api/core";

import {
  isDesktopRuntime,
  type SyncOutcome,
  type TrackingStatus,
  type TrackingViewer,
} from "./auth";

const DISCONNECTED: TrackingStatus = {
  configured: false,
  connected: false,
  expiresAt: null,
};

/** Consulta la conexión con MAL; fuera de Tauri devuelve "sin conectar". */
export async function fetchMalStatus(): Promise<TrackingStatus> {
  if (!isDesktopRuntime()) {
    return DISCONNECTED;
  }

  return invoke<TrackingStatus>("mal_auth_status");
}

/** Obtiene la cuenta de MAL conectada; `null` si no hay sesión. */
export async function fetchMalViewer(): Promise<TrackingViewer | null> {
  if (!isDesktopRuntime()) {
    return null;
  }

  return invoke<TrackingViewer | null>("mal_viewer");
}

/** Abre el navegador para autorizar la cuenta de MAL y guarda el token. */
export async function connectMal(): Promise<TrackingStatus> {
  if (!isDesktopRuntime()) {
    throw new Error("La conexión con MyAnimeList requiere la app de escritorio");
  }

  return invoke<TrackingStatus>("mal_connect");
}

/** Envía el progreso local pendiente a MAL. */
export async function syncMalProgress(): Promise<SyncOutcome> {
  if (!isDesktopRuntime()) {
    throw new Error("La sincronización con MyAnimeList requiere la app de escritorio");
  }

  return invoke<SyncOutcome>("mal_sync_progress");
}

/** Elimina el token de MAL del equipo. */
export async function disconnectMal(): Promise<TrackingStatus> {
  if (!isDesktopRuntime()) {
    throw new Error("La conexión con MyAnimeList requiere la app de escritorio");
  }

  return invoke<TrackingStatus>("mal_disconnect");
}
