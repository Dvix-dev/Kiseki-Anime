import type { AnimeProgress } from "../types";

/** Resumen numérico de la biblioteca local. */
export interface LibraryStats {
  total: number;
  watching: number;
  completed: number;
  episodes: number;
}

/** Cuenta títulos por estado y episodios vistos en total. */
export function libraryStats(items: AnimeProgress[]): LibraryStats {
  return items.reduce<LibraryStats>(
    (stats, item) => ({
      total: stats.total + 1,
      watching: stats.watching + (item.status === "watching" ? 1 : 0),
      completed: stats.completed + (item.status === "completed" ? 1 : 0),
      episodes: stats.episodes + Math.max(0, item.episode),
    }),
    { total: 0, watching: 0, completed: 0, episodes: 0 },
  );
}

/**
 * Título que el usuario debería retomar: el último «Viendo» con algún episodio
 * empezado. No modifica la lista recibida.
 */
export function resumeTarget(items: AnimeProgress[]): AnimeProgress | null {
  let latest: AnimeProgress | null = null;

  for (const item of items) {
    if (item.status !== "watching" || item.episode <= 0) {
      continue;
    }

    if (latest === null || Date.parse(item.updatedAt) > Date.parse(latest.updatedAt)) {
      latest = item;
    }
  }

  return latest;
}

/** Progreso del título entre 0 y 1; 0 si se desconoce el total de episodios. */
export function episodeProgress(item: AnimeProgress): number {
  if (item.totalEpisodes === null || item.totalEpisodes <= 0) {
    return 0;
  }

  const ratio = item.episode / item.totalEpisodes;

  return Math.min(1, Math.max(0, ratio));
}
