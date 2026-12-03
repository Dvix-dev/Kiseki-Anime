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
import { AnimeGrid } from "./AnimeGrid";
import { Icon } from "./Icon";

const CURRENT_YEAR = new Date().getFullYear();
const YEARS = Array.from({ length: 60 }, (_, index) => CURRENT_YEAR + 1 - index);

function resultMeta(item: SearchResult): string {
  const format = SEARCH_FORMATS.find((option) => option.value === item.format)?.label;
  const parts = [format, item.seasonYear === null ? null : String(item.seasonYear)];

  if (item.averageScore !== null) {
    parts.push(`${item.averageScore} puntos`);
  }

  return parts.filter((part) => part !== null).join(" · ");
}

interface GlobalSearchProps {
  onSelect?: (animeId: number) => void;
}

/** Buscador del catálogo público con filtros de género, año, formato y estado. */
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
    <section aria-labelledby="search-title" className="space-y-5">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h2 id="search-title" className="subhead">
            Catálogo
          </h2>
          <p className="mt-1 text-[12px] text-slate-500">
            AniList, sin cuenta. Combina los filtros o busca por título.
          </p>
        </div>
        {results !== null ? (
          <p className="text-[12px] text-slate-500">
            {results.length} {results.length === 1 ? "resultado" : "resultados"}
          </p>
        ) : null}
      </div>

      <form
        className="grid gap-x-4 gap-y-4 md:grid-cols-2 lg:grid-cols-6"
        onSubmit={(event) => void submit(event)}
      >
        <label className="flex flex-col gap-1.5 lg:col-span-2">
          <span className="field-label">Título</span>
          <input
            type="search"
            value={draft.search}
            placeholder="Ej. Frieren"
            className="input"
            onChange={(event) => update("search", event.target.value)}
          />
        </label>

        <label className="flex flex-col gap-1.5">
          <span className="field-label">Género</span>
          <select
            value={draft.genre ?? ""}
            className="input"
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

        <label className="flex flex-col gap-1.5">
          <span className="field-label">Año</span>
          <select
            value={draft.year ?? ""}
            className="input"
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

        <label className="flex flex-col gap-1.5">
          <span className="field-label">Formato</span>
          <select
            value={draft.format ?? ""}
            className="input"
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

        <label className="flex flex-col gap-1.5">
          <span className="field-label">Estado</span>
          <select
            value={draft.status ?? ""}
            className="input"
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

        <div className="md:col-span-2 lg:col-span-6">
          <button type="submit" className="btn btn-primary" disabled={!desktop || loading}>
            <Icon name="search" className="h-4 w-4" />
            {loading ? "Buscando…" : "Buscar"}
          </button>
        </div>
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
        <AnimeGrid
          items={results.map((item) => ({
            id: item.id,
            title: item.title,
            coverUrl: item.coverUrl,
            subtitle: resultMeta(item),
          }))}
          onSelect={onSelect}
        />
      )}
    </section>
  );
}
