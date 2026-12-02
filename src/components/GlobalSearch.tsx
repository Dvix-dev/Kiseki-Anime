import { useState, type FormEvent } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  EMPTY_SEARCH_FILTERS,
  SEARCH_FORMATS,
  SEARCH_GENRES,
  SEARCH_STATUSES,
  searchAnime,
  type SearchFilters,
  type SearchResult,
} from "../services/search";

const CURRENT_YEAR = new Date().getFullYear();
const YEARS = Array.from({ length: 60 }, (_, index) => CURRENT_YEAR + 1 - index);

function resultMeta(item: SearchResult): string {
  const format = SEARCH_FORMATS.find((option) => option.value === item.format)?.label;
  const parts = [format, item.seasonYear === null ? null : String(item.seasonYear)];

  if (item.averageScore !== null) {
    parts.push(`★ ${item.averageScore}`);
  }

  return parts.filter((part) => part !== null).join(" · ");
}

interface GlobalSearchProps {
  onSelect?: (animeId: number) => void;
}

/** Buscador global del catálogo público con filtros de género, año, formato y estado. */
export function GlobalSearch({ onSelect }: GlobalSearchProps = {}) {
  const desktop = isDesktopRuntime();
  const [draft, setDraft] = useState<SearchFilters>({ ...EMPTY_SEARCH_FILTERS });
  const [results, setResults] = useState<SearchResult[] | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const update = <Key extends keyof SearchFilters>(key: Key, value: SearchFilters[Key]) => {
    setDraft((current) => ({ ...current, [key]: value }));
  };

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setLoading(true);
    setError(null);

    try {
      setResults(await searchAnime({ ...draft, search: draft.search.trim() }));
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setLoading(false);
    }
  };

  return (
    <section className="card space-y-4">
      <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
        Buscar en el catálogo
      </h2>

      <form
        className="grid gap-3 md:grid-cols-2 lg:grid-cols-5"
        onSubmit={(event) => void submit(event)}
      >
        <label className="flex flex-col gap-1 text-xs text-slate-500 lg:col-span-2">
          Título
          <input
            type="search"
            value={draft.search}
            placeholder="Ej. Frieren"
            className="rounded-lg border border-oled-border bg-oled-raised px-3 py-2 text-sm text-white placeholder:text-slate-600"
            onChange={(event) => update("search", event.target.value)}
          />
        </label>

        <label className="flex flex-col gap-1 text-xs text-slate-500">
          Género
          <select
            value={draft.genre ?? ""}
            className="rounded-lg border border-oled-border bg-oled-raised px-3 py-2 text-sm text-slate-300"
            onChange={(event) => update("genre", event.target.value || null)}
          >
            <option value="">Todos</option>
            {SEARCH_GENRES.map((genre) => (
              <option key={genre.value} value={genre.value}>
                {genre.label}
              </option>
            ))}
          </select>
        </label>

        <label className="flex flex-col gap-1 text-xs text-slate-500">
          Año
          <select
            value={draft.year ?? ""}
            className="rounded-lg border border-oled-border bg-oled-raised px-3 py-2 text-sm text-slate-300"
            onChange={(event) =>
              update("year", event.target.value ? Number(event.target.value) : null)
            }
          >
            <option value="">Cualquiera</option>
            {YEARS.map((year) => (
              <option key={year} value={year}>
                {year}
              </option>
            ))}
          </select>
        </label>

        <label className="flex flex-col gap-1 text-xs text-slate-500">
          Formato
          <select
            value={draft.format ?? ""}
            className="rounded-lg border border-oled-border bg-oled-raised px-3 py-2 text-sm text-slate-300"
            onChange={(event) => update("format", event.target.value || null)}
          >
            <option value="">Todos</option>
            {SEARCH_FORMATS.map((format) => (
              <option key={format.value} value={format.value}>
                {format.label}
              </option>
            ))}
          </select>
        </label>

        <label className="flex flex-col gap-1 text-xs text-slate-500">
          Estado
          <select
            value={draft.status ?? ""}
            className="rounded-lg border border-oled-border bg-oled-raised px-3 py-2 text-sm text-slate-300"
            onChange={(event) => update("status", event.target.value || null)}
          >
            <option value="">Todos</option>
            {SEARCH_STATUSES.map((status) => (
              <option key={status.value} value={status.value}>
                {status.label}
              </option>
            ))}
          </select>
        </label>

        <button
          type="submit"
          className="rounded-lg border border-indigo-400 bg-indigo-500/20 px-4 py-2 text-sm font-medium text-white disabled:opacity-40 lg:col-span-5 lg:justify-self-start"
          disabled={!desktop || loading}
        >
          {loading ? "Buscando…" : "Buscar"}
        </button>
      </form>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}

      {!desktop ? (
        <p className="text-sm text-slate-500">El buscador se ejecuta desde la app de escritorio.</p>
      ) : results === null ? (
        <p className="text-sm text-slate-500">
          Busca por título o combina los filtros para explorar el catálogo.
        </p>
      ) : results.length === 0 ? (
        <p className="text-sm text-slate-500">No hay títulos que coincidan con la búsqueda.</p>
      ) : (
        <>
          <p className="text-xs text-slate-500">
            {results.length} {results.length === 1 ? "resultado" : "resultados"}
          </p>
          <ul className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-5">
            {results.map((item) => (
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
                  <p className="text-xs text-slate-500">{resultMeta(item)}</p>
                </button>
              </li>
            ))}
          </ul>
        </>
      )}
    </section>
  );
}
