import { useEffect, useState } from "react";

import { fetchLocalProgress } from "../services/library";
import {
  filterByStatus,
  statusFilters,
  STATUS_LABELS,
  type StatusFilter,
} from "../services/libraryFilters";
import type { AnimeProgress } from "../types";
import { Icon } from "./Icon";

function progressLabel(item: AnimeProgress): string {
  const progress = `Episodio ${item.episode} de ${item.totalEpisodes ?? "?"}`;

  return item.score === null ? progress : `${progress} · ${item.score} puntos`;
}

interface PersonalLibraryProps {
  onSelect?: (animeId: number) => void;
}

/** Biblioteca personal: lista de títulos con filtros por estado. */
export function PersonalLibrary({ onSelect }: PersonalLibraryProps = {}) {
  const [items, setItems] = useState<AnimeProgress[] | null>(null);
  const [filter, setFilter] = useState<StatusFilter>("all");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    fetchLocalProgress()
      .then((value) => {
        if (active) {
          setItems(value);
        }
      })
      .catch((cause: unknown) => {
        if (active) {
          setError(cause instanceof Error ? cause.message : String(cause));
        }
      });

    return () => {
      active = false;
    };
  }, []);

  const filters = items === null ? [] : statusFilters(items);
  const visible = items === null ? [] : filterByStatus(items, filter);

  return (
    <section aria-labelledby="my-library-title" className="space-y-3">
      <div className="flex items-end justify-between gap-4">
        <h2 id="my-library-title" className="subhead">
          Tu progreso
        </h2>
        {items !== null && items.length > 0 ? (
          <p className="text-[12px] text-slate-500">
            {items.length} {items.length === 1 ? "título" : "títulos"}
          </p>
        ) : null}
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}

      {items === null ? (
        <p className="text-sm text-slate-500">Cargando biblioteca…</p>
      ) : items.length === 0 ? (
        <p className="text-sm text-slate-500">
          Tu biblioteca está vacía. Busca un título en el catálogo o importa tu lista desde AniList
          o MyAnimeList.
        </p>
      ) : (
        <>
          <div className="segmented flex-wrap">
            {filters.map(({ status, label, count }) => (
              <button
                key={status}
                type="button"
                aria-pressed={filter === status}
                className={`chip ${filter === status ? "chip-active" : ""}`}
                onClick={() => setFilter(status)}
              >
                {label}
                <span className="ml-1.5 text-[11px] text-slate-500">{count}</span>
              </button>
            ))}
          </div>

          {visible.length === 0 ? (
            <p className="text-sm text-slate-500">No hay títulos con este filtro.</p>
          ) : (
            <div className="card overflow-hidden p-0">
              <ul className="divide-y divide-white/5">
                {visible.map((item) => (
                  <li key={item.animeId}>
                    <button
                      type="button"
                      className="group flex w-full items-center justify-between gap-6 px-4 py-3 text-left transition-colors hover:bg-white/5"
                      onClick={() => onSelect?.(item.animeId)}
                    >
                      <div className="min-w-0">
                        <p className="truncate text-[15px] text-paper">{item.title}</p>
                        <p className="mt-0.5 text-[12px] text-slate-500">{progressLabel(item)}</p>
                      </div>

                      <div className="flex shrink-0 items-center gap-3">
                        <span className="hidden text-[12px] text-slate-500 sm:inline">
                          {STATUS_LABELS[item.status]}
                        </span>
                        <Icon
                          name="chevron-right"
                          className="h-3.5 w-3.5 text-slate-600 transition-colors group-hover:text-slate-300"
                        />
                      </div>
                    </button>
                  </li>
                ))}
              </ul>
            </div>
          )}
        </>
      )}
    </section>
  );
}
