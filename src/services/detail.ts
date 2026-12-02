import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";

/** Ficha completa de un anime del catálogo. */
export interface AnimeDetail {
  id: number;
  title: string;
  description: string | null;
  coverUrl: string | null;
  bannerUrl: string | null;
  episodes: number | null;
  duration: number | null;
  format: string | null;
  status: string | null;
  seasonYear: number | null;
  averageScore: number | null;
  genres: string[];
}

/**
 * Recupera la ficha de un anime desde AniList.
 * Fuera de Tauri devuelve `null`: la consulta la hace el backend.
 */
export async function fetchAnimeDetail(animeId: number): Promise<AnimeDetail | null> {
  if (!isDesktopRuntime()) {
    return null;
  }

  return invoke<AnimeDetail>("anime_detail", { animeId });
}
