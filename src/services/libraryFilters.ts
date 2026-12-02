import type { AnimeProgress, MediaStatus } from "../types";

/** Etiquetas en español de los estados de visionado. */
export const STATUS_LABELS: Record<MediaStatus, string> = {
  watching: "Viendo",
  completed: "Terminado",
  paused: "En pausa",
  dropped: "Abandonado",
  planning: "Pendiente",
};

/** Orden estable de los estados en la interfaz. */
export const STATUS_ORDER: readonly MediaStatus[] = [
  "watching",
  "completed",
  "paused",
  "dropped",
  "planning",
];

/** Filtro de la biblioteca: un estado concreto o todos los títulos. */
export type StatusFilter = MediaStatus | "all";

/** Entrada de filtro con su recuento de títulos. */
export interface StatusCount {
  status: StatusFilter;
  label: string;
  count: number;
}

/** Cuenta cuántos títulos hay en cada estado. */
export function countByStatus(items: AnimeProgress[]): Record<StatusFilter, number> {
  const counts: Record<StatusFilter, number> = {
    all: items.length,
    watching: 0,
    completed: 0,
    paused: 0,
    dropped: 0,
    planning: 0,
  };

  for (const item of items) {
    counts[item.status] += 1;
  }

  return counts;
}

/** Devuelve solo los títulos del estado indicado, conservando el orden recibido. */
export function filterByStatus(items: AnimeProgress[], filter: StatusFilter): AnimeProgress[] {
  return filter === "all" ? items : items.filter((item) => item.status === filter);
}

/**
 * Filtros visibles para la biblioteca: «Todos» siempre y, después, solo los
 * estados con algún título, para no llenar la interfaz de chips vacíos.
 */
export function statusFilters(items: AnimeProgress[]): StatusCount[] {
  const counts = countByStatus(items);
  const filters: StatusCount[] = [{ status: "all", label: "Todos", count: counts.all }];

  for (const status of STATUS_ORDER) {
    if (counts[status] > 0) {
      filters.push({ status, label: STATUS_LABELS[status], count: counts[status] });
    }
  }

  return filters;
}
