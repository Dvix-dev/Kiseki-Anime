import { useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import { fetchAnimeDetail, type AnimeDetail as AnimeDetailData } from "../services/detail";
import { fetchLocalProgress, recordWatchedEpisode } from "../services/library";
import { STATUS_LABELS } from "../services/libraryFilters";
import { SEARCH_FORMATS, SEARCH_STATUSES } from "../services/search";
import type { AnimeProgress } from "../types";
import { Icon } from "./Icon";

interface AnimeDetailProps {
  animeId: number;
  onClose: () => void;
}

function optionLabel(
  options: ReadonlyArray<{ value: string; label: string }>,
  value: string | null,
): string | null {
  return value === null ? null : (options.find((option) => option.value === value)?.label ?? null);
}

/**
 * Ficha de detalle en panel lateral: sinopsis, metadatos, progreso local y
 * lista de episodios.
 */
export function AnimeDetail({ animeId, onClose }: AnimeDetailProps) {
  const desktop = isDesktopRuntime();
  const [detail, setDetail] = useState<AnimeDetailData | null>(null);
  const [progress, setProgress] = useState<AnimeProgress | null>(null);
  const [loading, setLoading] = useState(true);
  const [savingEpisode, setSavingEpisode] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [actionError, setActionError] = useState<string | null>(null);
  const [actionMessage, setActionMessage] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    setLoading(true);
    setError(null);
    setDetail(null);
    setProgress(null);

    Promise.all([fetchAnimeDetail(animeId), fetchLocalProgress()])
      .then(([value, library]) => {
        if (!active) {
          return;
        }

        setDetail(value);
        setProgress(library.find((item) => item.animeId === animeId) ?? null);
      })
      .catch((cause: unknown) => {
        if (active) {
          setError(cause instanceof Error ? cause.message : String(cause));
        }
      })
      .finally(() => {
        if (active) {
          setLoading(false);
        }
      });

    return () => {
      active = false;
    };
  }, [animeId]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        onClose();
      }
    };

    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    window.addEventListener("keydown", onKeyDown);

    return () => {
      window.removeEventListener("keydown", onKeyDown);
      document.body.style.overflow = previousOverflow;
    };
  }, [onClose]);

  const markEpisode = async (episode: number) => {
    if (detail === null) {
      return;
    }

    setSavingEpisode(episode);
    setActionError(null);
    setActionMessage(null);

    try {
      const updated = await recordWatchedEpisode(animeId, detail.title, episode, detail.episodes);

      setProgress(updated);
      setActionMessage(`Marcado hasta el episodio ${updated.episode}.`);
      window.dispatchEvent(new Event("kiseki:progress-updated"));
    } catch (cause) {
      setActionError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setSavingEpisode(null);
    }
  };

  const meta =
    detail === null
      ? []
      : [
          optionLabel(SEARCH_FORMATS, detail.format),
          detail.seasonYear === null ? null : String(detail.seasonYear),
          detail.episodes === null ? null : `${detail.episodes} episodios`,
          detail.duration === null ? null : `${detail.duration} min`,
          detail.averageScore === null ? null : `★ ${detail.averageScore}`,
          optionLabel(SEARCH_STATUSES, detail.status),
        ].filter((value) => value !== null);

  const watchedPercent =
    progress === null || progress.totalEpisodes === null || progress.totalEpisodes <= 0
      ? 0
      : Math.min(100, Math.round((progress.episode / progress.totalEpisodes) * 100));

  return (
    <div
      role="presentation"
      className="animate-fade fixed inset-0 z-40 flex justify-end bg-black/70 backdrop-blur-sm"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <section
        id="anime-detail"
        role="dialog"
        aria-modal="true"
        aria-labelledby="anime-detail-title"
        className="animate-panel flex h-full w-full max-w-3xl flex-col overflow-y-auto border-l border-oled-border/80 bg-oled-black"
      >
        <header className="sticky top-0 z-10 flex items-center justify-between gap-4 border-b border-oled-border/60 bg-oled-black/85 px-4 py-3 backdrop-blur-xl md:px-6">
          <div className="min-w-0">
            <p className="eyebrow">Ficha del anime</p>
            <h2 id="anime-detail-title" className="truncate text-sm font-semibold text-white">
              {detail?.title ?? "Cargando ficha…"}
            </h2>
          </div>

          <button type="button" className="btn btn-secondary btn-xs" onClick={onClose}>
            <Icon name="close" className="h-3.5 w-3.5" />
            Cerrar
          </button>
        </header>

        <div className="space-y-6 p-4 md:p-6">
          {error ? <p className="text-xs text-rose-400">{error}</p> : null}

          {loading ? (
            <div className="space-y-4">
              <div className="skeleton h-44 w-full md:h-56" />
              <div className="flex gap-4">
                <div className="skeleton h-44 w-28 shrink-0" />
                <div className="flex-1 space-y-3">
                  <div className="skeleton h-7 w-2/3" />
                  <div className="skeleton h-4 w-1/2" />
                  <div className="skeleton h-4 w-1/3" />
                </div>
              </div>
            </div>
          ) : detail === null ? (
            <p className="text-sm text-slate-500">No se ha podido cargar la ficha del anime.</p>
          ) : (
            <>
              <div className="relative h-44 overflow-hidden rounded-2xl border border-oled-border/80 bg-gradient-to-br from-kiseki-600/30 via-oled-raised to-oled-black md:h-56">
                {detail.bannerUrl ? (
                  <img
                    src={detail.bannerUrl}
                    alt={`Cabecera de ${detail.title}`}
                    className="h-full w-full object-cover"
                  />
                ) : null}
                <div className="absolute inset-0 bg-gradient-to-t from-oled-black via-oled-black/20 to-transparent" />
              </div>

              <div className="flex flex-col gap-4 sm:flex-row">
                {detail.coverUrl ? (
                  <img
                    src={detail.coverUrl}
                    alt={`Portada de ${detail.title}`}
                    className="aspect-[2/3] w-28 shrink-0 rounded-xl border border-oled-border object-cover shadow-xl md:w-32"
                  />
                ) : null}

                <div className="min-w-0 space-y-2">
                  <h3 className="text-balance text-xl font-semibold text-white md:text-2xl">
                    {detail.title}
                  </h3>
                  <p className="text-xs text-slate-400">{meta.join(" · ")}</p>
                  {detail.genres.length > 0 ? (
                    <div className="flex flex-wrap gap-2 pt-1">
                      {detail.genres.map((genre) => (
                        <span key={genre} className="badge">
                          {genre}
                        </span>
                      ))}
                    </div>
                  ) : null}
                </div>
              </div>

              <div className="card space-y-3">
                <h4 className="card-title">
                  <Icon name="clock" className="h-3.5 w-3.5 text-kiseki-300" />
                  Tu progreso
                </h4>

                {progress === null ? (
                  <p className="text-sm text-slate-400">
                    Todavía no has guardado progreso de este título.
                  </p>
                ) : (
                  <>
                    <p className="text-sm text-slate-300">
                      {STATUS_LABELS[progress.status]} · Episodio {progress.episode} /{" "}
                      {progress.totalEpisodes ?? detail.episodes ?? "?"}
                      {progress.score === null ? "" : ` · ★ ${progress.score}`}
                    </p>
                    <div className="h-2 w-full overflow-hidden rounded-full bg-white/10">
                      <div
                        className="h-full rounded-full bg-gradient-to-r from-kiseki-600 to-kiseki-300 transition-all"
                        style={{ width: `${Math.max(watchedPercent, 2)}%` }}
                      />
                    </div>
                  </>
                )}
              </div>

              {detail.description ? (
                <div className="space-y-2">
                  <h4 className="card-title">Sinopsis</h4>
                  <p className="whitespace-pre-line text-sm leading-relaxed text-slate-300">
                    {detail.description}
                  </p>
                </div>
              ) : null}

              <div className="card space-y-3">
                <h4 className="card-title">
                  <Icon name="film" className="h-3.5 w-3.5 text-kiseki-300" />
                  Episodios
                </h4>

                {actionError ? <p className="text-xs text-rose-400">{actionError}</p> : null}
                {actionMessage ? <p className="text-xs text-emerald-400">{actionMessage}</p> : null}

                {detail.episodes === null ? (
                  <p className="text-sm text-slate-500">
                    AniList todavía no anuncia cuántos episodios tendrá.
                  </p>
                ) : (
                  <>
                    <div className="grid max-h-64 grid-cols-6 gap-2 overflow-y-auto pr-1 sm:grid-cols-8 md:grid-cols-10">
                      {Array.from({ length: detail.episodes }, (_, index) => index + 1).map(
                        (episode) => {
                          const watched = progress !== null && episode <= progress.episode;

                          return (
                            <button
                              key={episode}
                              type="button"
                              aria-label={`Marcar hasta el episodio ${episode} como visto`}
                              title={`Marcar hasta el episodio ${episode} como visto`}
                              disabled={!desktop || savingEpisode !== null}
                              className={`rounded-lg border px-2 py-1.5 text-center text-xs transition-colors disabled:opacity-40 ${
                                watched
                                  ? "border-kiseki-500/70 bg-kiseki-500/20 text-white"
                                  : "border-oled-border bg-oled-raised text-slate-400 hover:border-slate-500 hover:text-white"
                              }`}
                              onClick={() => void markEpisode(episode)}
                            >
                              {savingEpisode === episode ? "…" : episode}
                            </button>
                          );
                        },
                      )}
                    </div>
                    <p className="text-xs text-slate-600">
                      {desktop
                        ? "Haz clic en un episodio para marcar hasta él como visto."
                        : "El progreso se guarda desde la app de escritorio."}
                    </p>
                  </>
                )}
              </div>
            </>
          )}
        </div>
      </section>
    </div>
  );
}
