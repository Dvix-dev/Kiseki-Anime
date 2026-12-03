import { invoke } from "@tauri-apps/api/core";

import type { AnimeProgress } from "../types";
import { isDesktopRuntime } from "./auth";

/** Ficha completa de un anime del catálogo. */
export interface AnimeDetail {
  id: number;
  malId: number | null;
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

function comparableTitle(value: string): string {
  return value
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, " ")
    .trim();
}

/**
 * ID de MyAnimeList de una entrada de la biblioteca, solo si la ficha de
 * AniList corresponde al mismo anime y título.
 *
 * Las entradas importadas de MyAnimeList usan su propio espacio de IDs; sin
 * esta comprobación una colisión numérica asociaría tiempos de AniSkip de otro
 * anime.
 */
export function malIdForTracked(
  detail: AnimeDetail | null,
  tracked: Pick<AnimeProgress, "animeId" | "title"> | null,
): number | null {
  if (detail === null || tracked === null || detail.malId === null) {
    return null;
  }

  if (detail.id !== tracked.animeId) {
    return null;
  }

  return comparableTitle(detail.title) === comparableTitle(tracked.title) ? detail.malId : null;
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
