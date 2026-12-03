import { useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import { fetchAiringAnime, type AiringAnime } from "../services/catalog";
import { AnimeGrid } from "./AnimeGrid";

interface AiringNowProps {
  onSelect?: (animeId: number) => void;
}

/** Sección «En emisión» con el catálogo de AniList, ordenado por popularidad. */
export function AiringNow({ onSelect }: AiringNowProps = {}) {
  const desktop = isDesktopRuntime();
  const [items, setItems] = useState<AiringAnime[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    fetchAiringAnime()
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

  return (
    <section aria-labelledby="airing-title" className="space-y-5">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h2 id="airing-title" className="subhead">
            En emisión
          </h2>
          <p className="mt-1 text-[12px] text-slate-500">
            Catálogo público de AniList, ordenado por popularidad.
          </p>
        </div>
        {items !== null && items.length > 0 ? (
          <p className="text-[12px] text-slate-500">
            {items.length} {items.length === 1 ? "título" : "títulos"}
          </p>
        ) : null}
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}

      {!desktop ? (
        <p className="text-sm text-slate-500">El catálogo se carga desde la app de escritorio.</p>
      ) : items === null ? (
        <div className="grid grid-cols-2 gap-x-4 gap-y-7 sm:grid-cols-3 lg:grid-cols-5">
          {Array.from({ length: 5 }, (_, index) => (
            <div key={index} className="skeleton aspect-[2/3] w-full" />
          ))}
        </div>
      ) : items.length === 0 ? (
        <p className="text-sm text-slate-500">No hay títulos en emisión ahora mismo.</p>
      ) : (
        <AnimeGrid
          items={items.map((item) => ({
            id: item.id,
            title: item.title,
            coverUrl: item.coverUrl,
            subtitle:
              item.episodes === null ? "Episodios por anunciar" : `${item.episodes} episodios`,
          }))}
          onSelect={onSelect}
        />
      )}
    </section>
  );
}
