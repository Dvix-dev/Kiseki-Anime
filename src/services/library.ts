import { invoke } from "@tauri-apps/api/core";

import type { AnimeProgress } from "../types";
import { isDesktopRuntime, type SyncOutcome } from "./auth";

/** Resultado de importar la biblioteca del proveedor. */
export interface PullOutcome {
  imported: number;
  skipped: number;
}

/** Lee el progreso guardado en local; fuera de Tauri devuelve una lista vacía. */
export async function fetchLocalProgress(): Promise<AnimeProgress[]> {
  if (!isDesktopRuntime()) {
    return [];
  }

  return invoke<AnimeProgress[]>("list_progress");
}

/** Marca como visto hasta un episodio y encola el cambio para los proveedores conectados. */
export async function recordWatchedEpisode(
  animeId: number,
  title: string,
  episode: number,
  totalEpisodes: number | null,
): Promise<AnimeProgress> {
  if (!isDesktopRuntime()) {
    throw new Error("Marcar episodios requiere la app de escritorio");
  }

  return invoke<AnimeProgress>("record_episode", {
    animeId,
    title,
    episode,
    totalEpisodes,
  });
}

/** Número de cambios locales pendientes de enviar a AniList. */
export async function fetchPendingSyncCount(): Promise<number> {
  if (!isDesktopRuntime()) {
    return 0;
  }

  return invoke<number>("anilist_pending_sync");
}

/**
 * Reintenta solo la cola pendiente, sin volver a encolar el progreso local.
 * Útil al recuperar la conexión o cuando la app vuelve a estar en línea.
 */
export async function retryAniListSync(): Promise<SyncOutcome> {
  if (!isDesktopRuntime()) {
    throw new Error("La sincronización con AniList requiere la app de escritorio");
  }

  return invoke<SyncOutcome>("anilist_retry_sync");
}

/** Importa la biblioteca de AniList al progreso local. */
export async function pullAniListLibrary(): Promise<PullOutcome> {
  if (!isDesktopRuntime()) {
    throw new Error("La importación de la biblioteca requiere la app de escritorio");
  }

  return invoke<PullOutcome>("anilist_pull_list");
}

/** Número de cambios locales pendientes de enviar a MyAnimeList. */
export async function fetchMalPendingSyncCount(): Promise<number> {
  if (!isDesktopRuntime()) {
    return 0;
  }

  return invoke<number>("mal_pending_sync");
}

/** Reintenta solo la cola pendiente de MyAnimeList. */
export async function retryMalSync(): Promise<SyncOutcome> {
  if (!isDesktopRuntime()) {
    throw new Error("La sincronización con MyAnimeList requiere la app de escritorio");
  }

  return invoke<SyncOutcome>("mal_retry_sync");
}

/** Importa la biblioteca de MyAnimeList al progreso local. */
export async function pullMalLibrary(): Promise<PullOutcome> {
  if (!isDesktopRuntime()) {
    throw new Error("La importación de la biblioteca requiere la app de escritorio");
  }

  return invoke<PullOutcome>("mal_pull_list");
}
