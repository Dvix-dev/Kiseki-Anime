import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";
import type { AiringAnime } from "./catalog";

/** Filtros del buscador global; `null` deja el filtro sin aplicar. */
export interface SearchFilters {
  search: string;
  genre: string | null;
  year: number | null;
  format: string | null;
  status: string | null;
}

/** Resultado del buscador con los metadatos que muestra la ficha resumida. */
export interface SearchResult extends AiringAnime {
  format: string | null;
  status: string | null;
  seasonYear: number | null;
  averageScore: number | null;
}

/** Filtros vacíos: los títulos más populares del catálogo. */
export const EMPTY_SEARCH_FILTERS: SearchFilters = Object.freeze({
  search: "",
  genre: null,
  year: null,
  format: null,
  status: null,
});

/** Géneros oficiales de AniList con su etiqueta en español. */
export const SEARCH_GENRES: ReadonlyArray<{ value: string; label: string }> = [
  { value: "Action", label: "Acción" },
  { value: "Adventure", label: "Aventura" },
  { value: "Comedy", label: "Comedia" },
  { value: "Drama", label: "Drama" },
  { value: "Ecchi", label: "Ecchi" },
  { value: "Fantasy", label: "Fantasía" },
  { value: "Horror", label: "Terror" },
  { value: "Mahou Shoujo", label: "Mahou Shoujo" },
  { value: "Mecha", label: "Mecha" },
  { value: "Music", label: "Música" },
  { value: "Mystery", label: "Misterio" },
  { value: "Psychological", label: "Psicológico" },
  { value: "Romance", label: "Romance" },
  { value: "Sci-Fi", label: "Ciencia ficción" },
  { value: "Slice of Life", label: "Recuentos de la vida" },
  { value: "Sports", label: "Deportes" },
  { value: "Supernatural", label: "Sobrenatural" },
  { value: "Thriller", label: "Suspense" },
];

/** Formatos de AniList con su etiqueta en español. */
export const SEARCH_FORMATS: ReadonlyArray<{ value: string; label: string }> = [
  { value: "TV", label: "Serie TV" },
  { value: "TV_SHORT", label: "Cortos TV" },
  { value: "MOVIE", label: "Película" },
  { value: "SPECIAL", label: "Especial" },
  { value: "OVA", label: "OVA" },
  { value: "ONA", label: "ONA" },
  { value: "MUSIC", label: "Música" },
];

/** Estados de emisión de AniList con su etiqueta en español. */
export const SEARCH_STATUSES: ReadonlyArray<{ value: string; label: string }> = [
  { value: "RELEASING", label: "En emisión" },
  { value: "FINISHED", label: "Finalizado" },
  { value: "NOT_YET_RELEASED", label: "Próximamente" },
  { value: "CANCELLED", label: "Cancelado" },
  { value: "HIATUS", label: "En pausa" },
];

/**
 * Busca anime en el catálogo público de AniList.
 * Fuera de Tauri devuelve una lista vacía: la consulta la hace el backend.
 */
export async function searchAnime(filters: SearchFilters): Promise<SearchResult[]> {
  if (!isDesktopRuntime()) {
    return [];
  }

  return invoke<SearchResult[]>("anilist_search", { filters });
}
