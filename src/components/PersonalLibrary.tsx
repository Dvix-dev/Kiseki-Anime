import { useEffect, useState } from "react";

import { fetchLocalProgress } from "../services/library";
import {
  filterByStatus,
  statusFilters,
  STATUS_LABELS,
  type StatusFilter,
} from "../services/libraryFilters";
import type { AnimeProgress } from "../types";

function progressLabel(item: AnimeProgress): string {
  const progress = `Episodio ${item.episode} / ${item.totalEpisodes ?? "?"}`;

  return item.score === null ? progress : `${progress} · ★ ${item.score}`;
}

interface PersonalLibraryProps {
  onSelect?: (animeId: number) => void;
}

/** Biblioteca personal con filtros por estado sobre el progreso local. */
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
    <section className="card space-y-4">
      <div className="flex items-center justify-between gap-4">
        <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
          Mi biblioteca
        </h2>
        {items !== null && items.length > 0 ? (
          <p className="text-xs text-slate-500">
            {items.length} {items.length === 1 ? "título" : "títulos"}
          </p>
        ) : null}
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}

      {items === null ? (
        <p className="text-sm text-slate-500">Cargando biblioteca…</p>
      ) : items.length === 0 ? (
        <p className="text-sm text-slate-500">
          Tu biblioteca está vacía. Añade títulos o importa tu lista desde AniList o MyAnimeList.
        </p>
      ) : (
        <>
          <div className="flex flex-wrap gap-2">
            {filters.map(({ status, label, count }) => (
              <button
                key={status}
                type="button"
                aria-pressed={filter === status}
                className={`rounded-full border px-3 py-1 text-xs font-medium transition-colors ${
                  filter === status
                    ? "border-kiseki-500 bg-kiseki-500/20 text-white"
                    : "border-oled-border bg-oled-raised text-slate-300 hover:text-white"
                }`}
                onClick={() => setFilter(status)}
              >
                {label} · {count}
              </button>
            ))}
          </div>

          {visible.length === 0 ? (
            <p className="text-sm text-slate-500">No hay títulos con este filtro.</p>
          ) : (
            <ul className="divide-y divide-oled-border">
              {visible.map((item) => (
                <li key={item.animeId}>
                  <button
                    type="button"
                    className="flex w-full items-center justify-between gap-4 py-3 text-left"
                    onClick={() => onSelect?.(item.animeId)}
                  >
                    <div>
                      <p className="text-sm text-white">{item.title}</p>
                      <p className="text-xs text-slate-500">{progressLabel(item)}</p>
                    </div>
                    <span className="badge">{STATUS_LABELS[item.status]}</span>
                  </button>
                </li>
              ))}
            </ul>
          )}
        </>
      )}
    </section>
  );
}
