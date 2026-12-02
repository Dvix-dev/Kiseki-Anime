import { useEffect, useState } from "react";

import { fetchAiringAnime, type AiringAnime } from "../services/catalog";
import { isDesktopRuntime } from "../services/auth";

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
    <section className="card space-y-4">
      <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">En emisión</h2>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}

      {!desktop ? (
        <p className="text-sm text-slate-500">El catálogo se carga desde la app de escritorio.</p>
      ) : items === null ? (
        <p className="text-sm text-slate-500">Cargando catálogo…</p>
      ) : items.length === 0 ? (
        <p className="text-sm text-slate-500">No hay títulos en emisión ahora mismo.</p>
      ) : (
        <ul className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-5">
          {items.map((item) => (
            <li key={item.id}>
              <button
                type="button"
                className="w-full space-y-2 text-left"
                onClick={() => onSelect?.(item.id)}
              >
                {item.coverUrl ? (
                  <img
                    src={item.coverUrl}
                    alt={`Portada de ${item.title}`}
                    loading="lazy"
                    className="aspect-[2/3] w-full rounded-lg border border-oled-border object-cover"
                  />
                ) : (
                  <div className="flex aspect-[2/3] w-full items-center justify-center rounded-lg border border-oled-border text-xs text-slate-600">
                    Sin portada
                  </div>
                )}
                <p className="line-clamp-2 text-sm text-white">{item.title}</p>
                <p className="text-xs text-slate-500">
                  {item.episodes === null ? "Episodios por anunciar" : `${item.episodes} episodios`}
                </p>
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
