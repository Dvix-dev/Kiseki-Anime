import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useRef, useState, type FormEvent } from "react";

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
import { fetchAnimeDetail, malIdForTracked } from "../services/detail";
import {
  fetchExternalPlayerPath,
  isAndroidRuntime,
  launchAndroidPlayer,
  launchExternalPlayer,
} from "../services/externalPlayer";
import {
  DEFAULT_LANGUAGE_PREFERENCES,
  fetchLanguagePreferences,
  type LanguagePreferences,
} from "../services/languages";
import { fetchBorderlessWindow, fetchPlaybackProfile, fetchWindowSize } from "../services/player";
import { fetchLocalProgress, recordWatchedEpisode } from "../services/library";
import {
  formatPlaybackTime,
  PLAYER_STARTED_EVENT,
  playbackContextFor,
  resumeSecondsFor,
  startPlayback,
} from "../services/playerSession";
import {
  IDLE_RETURN_STATE,
  markExternalEpisode,
  noteExternalHidden,
  noteExternalVisible,
  watchExternalReturn,
  type ExternalReturnState,
  type PendingExternalEpisode,
} from "../services/playbackReturn";
import type { AnimeProgress } from "../types";
import { Icon } from "./Icon";

function describeError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Explorador de una extensión activa: búsqueda, episodios y fuentes. */
export function ExtensionBrowserCard() {
  const desktop = isDesktopRuntime();
  const android = isAndroidRuntime();
  const [extensions, setExtensions] = useState<InstalledExtensionInfo[]>([]);
  const [extensionId, setExtensionId] = useState("");
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<ExtensionSearchItem[] | null>(null);
  const [selected, setSelected] = useState<ExtensionSearchItem | null>(null);
  const [episodes, setEpisodes] = useState<ExtensionEpisode[] | null>(null);
  const [episode, setEpisode] = useState<ExtensionEpisode | null>(null);
  const [sources, setSources] = useState<ExtensionStreamSource[] | null>(null);
  const [tracked, setTracked] = useState<AnimeProgress[]>([]);
  const [trackedAnimeId, setTrackedAnimeId] = useState("");
  const [playerPath, setPlayerPath] = useState<string | null>(null);
  const returnState = useRef<ExternalReturnState>(IDLE_RETURN_STATE);
  const [returned, setReturned] = useState<PendingExternalEpisode | null>(null);
  const [languages, setLanguages] = useState<LanguagePreferences>({
    ...DEFAULT_LANGUAGE_PREFERENCES,
    subtitles: [...DEFAULT_LANGUAGE_PREFERENCES.subtitles],
  });
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    Promise.all([
      listInstalledExtensions(),
      fetchExternalPlayerPath(),
      fetchLanguagePreferences(),
      fetchLocalProgress(),
    ])
      .then(([installed, path, languagePreferences, library]) => {
        if (!active) {
          return;
        }

        const enabled = installed.filter((extension) => extension.enabled);
        setExtensions(enabled);
        setExtensionId((current) => current || enabled[0]?.id || "");
        setPlayerPath(path);
        setLanguages(languagePreferences);
        setTracked(library);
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

  useEffect(() => {
    if (!android) {
      return;
    }

    const onVisibilityChange = () => {
      const now = Date.now();

      if (document.visibilityState === "hidden") {
        returnState.current = noteExternalHidden(returnState.current, now);
        return;
      }

      const outcome = noteExternalVisible(returnState.current, now);
      returnState.current = outcome.state;

      if (outcome.returned !== null) {
        setReturned(outcome.returned);
      }
    };

    document.addEventListener("visibilitychange", onVisibilityChange);

    return () => {
      document.removeEventListener("visibilitychange", onVisibilityChange);
    };
  }, [android]);

  useEffect(() => {
    if (!desktop) {
      return;
    }

    let stop: (() => void) | null = null;
    let active = true;

    void watchExternalReturn(
      {
        onFocusChanged: (handler) =>
          getCurrentWindow().onFocusChanged((event) => handler(event.payload)),
      },
      {
        read: () => returnState.current,
        write: (state) => {
          returnState.current = state;
        },
      },
      (episode) => setReturned(episode),
    )
      .then((dispose) => {
        if (active) {
          stop = dispose;
        } else {
          dispose();
        }
      })
      .catch((cause: unknown) => setError(describeError(cause)));

    return () => {
      active = false;
      stop?.();
    };
  }, [desktop]);

  const confirmReturnedEpisode = async () => {
    if (returned === null) {
      return;
    }

    const episode = returned;
    setReturned(null);
    setError(null);

    try {
      const updated = await recordWatchedEpisode(
        episode.animeId,
        episode.title,
        episode.episode,
        episode.totalEpisodes,
      );

      setTracked((items) =>
        items.some((item) => item.animeId === updated.animeId)
          ? items.map((item) => (item.animeId === updated.animeId ? updated : item))
          : [...items, updated],
      );
      setMessage(`Episodio ${episode.episode} marcado como visto.`);
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  const resetSelection = () => {
    setTrackedAnimeId("");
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
    setTrackedAnimeId("");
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
    if (!android && !playerPath) {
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
    const title = `${selected.title} · Episodio ${episode.number}`;

    try {
      if (android) {
        await launchAndroidPlayer({
          url: source.url,
          subtitleUrl,
          title,
          startSeconds: 0,
        });

        setMessage(`Fuente ${source.quality} abierta en el reproductor que elijas.`);
        return;
      }

      if (playerPath === null) {
        return;
      }

      const trackedEntry = tracked.find((item) => String(item.animeId) === trackedAnimeId) ?? null;

      if (trackedEntry !== null) {
        returnState.current = markExternalEpisode(
          {
            animeId: trackedEntry.animeId,
            title: trackedEntry.title,
            episode: episode.number,
            totalEpisodes: trackedEntry.totalEpisodes,
          },
          Date.now(),
        );
      }

      await launchExternalPlayer(playerPath, {
        url: source.url,
        subtitleUrl,
        title,
        startSeconds: 0,
      });

      setMessage(`Fuente ${source.quality} abierta en el reproductor externo.`);
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  const playSource = async (source: ExtensionStreamSource) => {
    if (!android && !playerPath) {
      setError("Configura el reproductor externo en Ajustes para reproducir.");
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
    const trackedEntry = tracked.find((item) => String(item.animeId) === trackedAnimeId) ?? null;
    const startSeconds = resumeSecondsFor(trackedEntry, episode.number);
    const title = `${selected.title} · Episodio ${episode.number}`;

    try {
      if (android) {
        if (trackedEntry !== null) {
          returnState.current = markExternalEpisode(
            {
              animeId: trackedEntry.animeId,
              title: trackedEntry.title,
              episode: episode.number,
              totalEpisodes: trackedEntry.totalEpisodes,
            },
            Date.now(),
          );
        }

        await launchAndroidPlayer({
          url: source.url,
          subtitleUrl,
          title,
          startSeconds,
        });

        setMessage(`Episodio ${episode.number} abierto en el reproductor que elijas.`);
        return;
      }

      if (playerPath === null) {
        return;
      }

      const [profile, borderless, windowSize, detail] = await Promise.all([
        fetchPlaybackProfile(),
        fetchBorderlessWindow(),
        fetchWindowSize(),
        trackedEntry === null
          ? Promise.resolve(null)
          : fetchAnimeDetail(trackedEntry.animeId).catch(() => null),
      ]);
      const context = playbackContextFor(
        trackedEntry,
        episode.number,
        malIdForTracked(detail, trackedEntry),
      );

      await startPlayback(playerPath, {
        url: source.url,
        subtitleUrl,
        title,
        startSeconds,
        profile,
        borderless,
        windowSize,
        context,
      });

      window.dispatchEvent(new Event(PLAYER_STARTED_EVENT));
      const resumeNote = startSeconds > 0 ? ` desde ${formatPlaybackTime(startSeconds)}` : "";

      setMessage(
        context === null
          ? `Reproduciendo ${source.quality} en Kiseki (mpv).`
          : `Reproduciendo ${source.quality}${resumeNote} en Kiseki (mpv); el progreso se guardará en tu biblioteca.`,
      );
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  return (
    <section className="card space-y-4">
      <h2 className="card-title">Explorar fuentes</h2>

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
                className="input"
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
                className="input"
                onChange={(event) => setQuery(event.target.value)}
              />
            </label>

            <button
              type="submit"
              className="btn btn-primary"
              disabled={loading || query.trim() === ""}
            >
              {loading ? "Buscando…" : "Buscar"}
            </button>
          </form>

          {error ? <p className="text-xs text-rose-400">{error}</p> : null}
          {message ? <p className="text-xs text-slate-500">{message}</p> : null}

          {returned !== null ? (
            <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-kiseki-500/40 bg-kiseki-500/10 p-3">
              <p className="text-sm text-slate-200">
                ¿Has terminado el episodio {returned.episode} de {returned.title}?
              </p>
              <div className="flex gap-2">
                <button
                  type="button"
                  className="btn btn-primary btn-xs"
                  onClick={() => void confirmReturnedEpisode()}
                >
                  Marcar como visto
                </button>
                <button
                  type="button"
                  className="btn btn-secondary btn-xs"
                  onClick={() => setReturned(null)}
                >
                  Ahora no
                </button>
              </div>
            </div>
          ) : null}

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
              <h3 className="text-[12px] font-medium text-slate-500">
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
                      className={`rounded-sm border px-2.5 py-1 text-xs transition-colors ${
                        episode?.id === item.id
                          ? "border-accent bg-accent/10 text-paper"
                          : "border-line text-slate-400 hover:text-paper"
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

          {selected !== null ? (
            <div className="space-y-1.5">
              <h3 className="text-[12px] font-medium text-slate-500">Guardar progreso</h3>
              <select
                value={trackedAnimeId}
                className="input max-w-sm"
                onChange={(event) => setTrackedAnimeId(event.target.value)}
              >
                <option value="">Sin vincular (no se guarda)</option>
                {tracked.map((item) => (
                  <option key={item.animeId} value={item.animeId}>
                    {item.title}
                  </option>
                ))}
              </select>
              <p className="text-[11px] text-slate-600">
                El progreso solo se guarda si vinculas la reproducción con una entrada de tu
                biblioteca.
              </p>
              {tracked.length === 0 ? (
                <p className="text-[11px] text-slate-600">
                  Tu biblioteca está vacía: añade el anime desde el catálogo para poder vincularlo.
                </p>
              ) : null}
            </div>
          ) : null}

          {sources !== null ? (
            <div className="space-y-2">
              <h3 className="text-[12px] font-medium text-slate-500">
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
                      <div className="flex flex-wrap gap-2">
                        <button
                          type="button"
                          className="btn btn-primary btn-xs"
                          disabled={!android && playerPath === null}
                          onClick={() => void playSource(source)}
                        >
                          <Icon name="play" className="h-3 w-3" />
                          Reproducir
                        </button>
                        {android ? null : (
                          <button
                            type="button"
                            className="btn btn-secondary btn-xs"
                            disabled={playerPath === null}
                            onClick={() => void openSource(source)}
                          >
                            Reproductor externo
                          </button>
                        )}
                      </div>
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
