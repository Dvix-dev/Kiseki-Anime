import { useEffect, useState, type FormEvent } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  fetchExtensionEpisodes,
  fetchExtensionSources,
  listInstalledExtensions,
  searchExtension,
  type ExtensionEpisode,
  type ExtensionSearchItem,
  type ExtensionStreamSource,
  type InstalledExtensionInfo,
} from "../services/extensions";
import { fetchExternalPlayerPath, launchExternalPlayer } from "../services/externalPlayer";
import {
  DEFAULT_LANGUAGE_PREFERENCES,
  fetchLanguagePreferences,
  type LanguagePreferences,
} from "../services/languages";

function describeError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Explorador de una extensión activa: búsqueda, episodios y fuentes. */
export function ExtensionBrowserCard() {
  const desktop = isDesktopRuntime();
  const [extensions, setExtensions] = useState<InstalledExtensionInfo[]>([]);
  const [extensionId, setExtensionId] = useState("");
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<ExtensionSearchItem[] | null>(null);
  const [selected, setSelected] = useState<ExtensionSearchItem | null>(null);
  const [episodes, setEpisodes] = useState<ExtensionEpisode[] | null>(null);
  const [episode, setEpisode] = useState<ExtensionEpisode | null>(null);
  const [sources, setSources] = useState<ExtensionStreamSource[] | null>(null);
  const [playerPath, setPlayerPath] = useState<string | null>(null);
  const [languages, setLanguages] = useState<LanguagePreferences>({
    ...DEFAULT_LANGUAGE_PREFERENCES,
    subtitles: [...DEFAULT_LANGUAGE_PREFERENCES.subtitles],
  });
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    Promise.all([listInstalledExtensions(), fetchExternalPlayerPath(), fetchLanguagePreferences()])
      .then(([installed, path, languagePreferences]) => {
        if (!active) {
          return;
        }

        const enabled = installed.filter((extension) => extension.enabled);
        setExtensions(enabled);
        setExtensionId((current) => current || enabled[0]?.id || "");
        setPlayerPath(path);
        setLanguages(languagePreferences);
      })
      .catch((cause: unknown) => {
        if (active) {
          setError(describeError(cause));
        }
      });

    return () => {
      active = false;
    };
  }, []);

  const resetSelection = () => {
    setSelected(null);
    setEpisodes(null);
    setEpisode(null);
    setSources(null);
    setMessage(null);
  };

  const search = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();

    if (extensionId === "" || query.trim() === "") {
      return;
    }

    setLoading(true);
    setError(null);
    setResults(null);
    resetSelection();

    try {
      setResults(await searchExtension(extensionId, query.trim()));
    } catch (cause) {
      setError(describeError(cause));
    } finally {
      setLoading(false);
    }
  };

  const openEpisodes = async (item: ExtensionSearchItem) => {
    setLoading(true);
    setError(null);
    setSelected(item);
    setEpisodes(null);
    setEpisode(null);
    setSources(null);
    setMessage(null);

    try {
      setEpisodes(await fetchExtensionEpisodes(extensionId, item.id));
    } catch (cause) {
      setError(describeError(cause));
    } finally {
      setLoading(false);
    }
  };

  const resolveSources = async (item: ExtensionEpisode) => {
    if (!selected) {
      return;
    }

    setLoading(true);
    setError(null);
    setEpisode(item);
    setSources(null);
    setMessage(null);

    try {
      setSources(
        await fetchExtensionSources(
          extensionId,
          selected.id,
          item.number,
          languages.audio,
          languages.subtitles,
        ),
      );
    } catch (cause) {
      setError(describeError(cause));
    } finally {
      setLoading(false);
    }
  };

  const openSource = async (source: ExtensionStreamSource) => {
    if (!playerPath) {
      setError("Configura la ruta del reproductor externo para abrir la fuente.");
      return;
    }

    if (!selected || !episode) {
      return;
    }

    setError(null);
    setMessage(null);

    const subtitleUrl =
      source.subtitles.find((track) => languages.subtitles.some((code) => code === track.language))
        ?.url ??
      source.subtitles[0]?.url ??
      null;

    try {
      await launchExternalPlayer(playerPath, {
        url: source.url,
        subtitleUrl,
        title: `${selected.title} · Episodio ${episode.number}`,
        startSeconds: 0,
      });

      setMessage(`Fuente ${source.quality} abierta en el reproductor externo.`);
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  return (
    <section className="card space-y-4">
      <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
        Explorar extensiones
      </h2>

      {!desktop ? (
        <p className="text-sm text-slate-500">
          El explorador de extensiones se ejecuta desde la app de escritorio.
        </p>
      ) : extensions.length === 0 ? (
        <p className="text-sm text-slate-500">
          No hay extensiones activas. Instala una arriba y actívala para buscar contenido.
        </p>
      ) : (
        <>
          <form className="flex flex-wrap items-end gap-3" onSubmit={(event) => void search(event)}>
            <label className="flex flex-col gap-1 text-xs text-slate-500">
              Extensión
              <select
                value={extensionId}
                className="rounded-lg border border-oled-border bg-oled-raised px-3 py-2 text-sm text-slate-300"
                onChange={(event) => {
                  setExtensionId(event.target.value);
                  setResults(null);
                  resetSelection();
                }}
              >
                {extensions.map((extension) => (
                  <option key={extension.id} value={extension.id}>
                    {extension.name}
                  </option>
                ))}
              </select>
            </label>

            <label className="flex min-w-48 flex-1 flex-col gap-1 text-xs text-slate-500">
              Título
              <input
                type="search"
                value={query}
                placeholder="Ej. Big Buck Bunny"
                className="rounded-lg border border-oled-border bg-oled-raised px-3 py-2 text-sm text-white placeholder:text-slate-600"
                onChange={(event) => setQuery(event.target.value)}
              />
            </label>

            <button
              type="submit"
              className="rounded-lg border border-kiseki-500 bg-kiseki-500/20 px-4 py-2 text-sm font-medium text-white disabled:opacity-40"
              disabled={loading || query.trim() === ""}
            >
              {loading ? "Buscando…" : "Buscar"}
            </button>
          </form>

          {error ? <p className="text-xs text-rose-400">{error}</p> : null}
          {message ? <p className="text-xs text-slate-500">{message}</p> : null}

          {results !== null && results.length === 0 ? (
            <p className="text-sm text-slate-500">La extensión no devolvió resultados.</p>
          ) : null}

          {results !== null && results.length > 0 ? (
            <ul className="divide-y divide-oled-border">
              {results.map((item) => (
                <li key={item.id}>
                  <button
                    type="button"
                    className="flex w-full items-center justify-between gap-3 py-3 text-left"
                    onClick={() => void openEpisodes(item)}
                  >
                    <span className="text-sm text-white">{item.title}</span>
                    <span className="text-xs text-slate-500">{item.year ?? "Año desconocido"}</span>
                  </button>
                </li>
              ))}
            </ul>
          ) : null}

          {selected !== null ? (
            <div className="space-y-2">
              <h3 className="text-xs font-semibold uppercase tracking-widest text-slate-500">
                Episodios de {selected.title}
              </h3>
              {episodes === null ? (
                <p className="text-sm text-slate-500">Cargando episodios…</p>
              ) : episodes.length === 0 ? (
                <p className="text-sm text-slate-500">No hay episodios disponibles.</p>
              ) : (
                <div className="flex flex-wrap gap-2">
                  {episodes.map((item) => (
                    <button
                      key={item.id}
                      type="button"
                      aria-pressed={episode?.id === item.id}
                      className={`rounded-lg border px-3 py-1 text-xs ${
                        episode?.id === item.id
                          ? "border-kiseki-500 bg-kiseki-500/20 text-white"
                          : "border-oled-border bg-oled-raised text-slate-300"
                      }`}
                      onClick={() => void resolveSources(item)}
                    >
                      {item.number}
                    </button>
                  ))}
                </div>
              )}
            </div>
          ) : null}

          {sources !== null ? (
            <div className="space-y-2">
              <h3 className="text-xs font-semibold uppercase tracking-widest text-slate-500">
                Fuentes del episodio {episode?.number}
              </h3>
              {sources.length === 0 ? (
                <p className="text-sm text-slate-500">La extensión no devolvió fuentes.</p>
              ) : (
                <ul className="divide-y divide-oled-border">
                  {sources.map((source) => (
                    <li
                      key={source.url}
                      className="flex flex-wrap items-center justify-between gap-3 py-3"
                    >
                      <span className="text-sm text-slate-300">
                        {source.quality} · {source.language}
                        {source.subtitles.length > 0
                          ? ` · ${source.subtitles.length} subtítulo(s)`
                          : ""}
                      </span>
                      <button
                        type="button"
                        className="rounded-lg border border-oled-border px-3 py-1 text-xs text-slate-300 disabled:opacity-40"
                        disabled={playerPath === null}
                        onClick={() => void openSource(source)}
                      >
                        Abrir en reproductor externo
                      </button>
                    </li>
                  ))}
                </ul>
              )}
            </div>
          ) : null}
        </>
      )}
    </section>
  );
}
