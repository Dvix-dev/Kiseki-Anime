import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";

/** Resumen de un anime del catálogo, sin datos de la lista del usuario. */
export interface AiringAnime {
  id: number;
  title: string;
  coverUrl: string | null;
  episodes: number | null;
}

/**
 * Anime en emisión según AniList, ordenado por popularidad.
 * Fuera de Tauri devuelve una lista vacía: el catálogo lo sirve el backend.
 */
export async function fetchAiringAnime(): Promise<AiringAnime[]> {
  if (!isDesktopRuntime()) {
    return [];
  }

  return invoke<AiringAnime[]>("anilist_trending");
}
