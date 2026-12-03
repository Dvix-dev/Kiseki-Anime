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
          detail.averageScore === null ? null : `${detail.averageScore} puntos`,
          optionLabel(SEARCH_STATUSES, detail.status),
        ].filter((value) => value !== null);

  const watchedPercent =
    progress === null || progress.totalEpisodes === null || progress.totalEpisodes <= 0
      ? 0
      : Math.min(100, Math.round((progress.episode / progress.totalEpisodes) * 100));

  return (
    <div
      role="presentation"
      className="animate-fade fixed inset-0 z-40 flex justify-end bg-black/60"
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
        className="animate-panel flex h-full w-full max-w-3xl flex-col overflow-y-auto border-l border-white/10 bg-ink-900 shadow-2xl"
      >
        <header className="material sticky top-0 z-10 flex items-center justify-between gap-4 border-b border-white/10 px-5 py-2.5 md:px-7">
          <p className="min-w-0 truncate text-[13px] text-slate-500">
            {detail?.title ?? "Cargando ficha"}
          </p>

          <button
            type="button"
            aria-label="Cerrar la ficha"
            title="Cerrar"
            className="flex h-7 w-7 items-center justify-center rounded-full bg-white/10 text-slate-300 transition-colors hover:bg-white/15"
            onClick={onClose}
          >
            <Icon name="close" className="h-4 w-4" />
          </button>
        </header>

        <div className="space-y-5 px-5 py-6 md:px-7 md:py-7">
          {error ? <p className="text-xs text-rose-400">{error}</p> : null}

          {loading ? (
            <div className="space-y-5">
              <div className="skeleton h-40 w-full md:h-52" />
              <div className="flex gap-5">
                <div className="skeleton h-44 w-28 shrink-0" />
                <div className="flex-1 space-y-3">
                  <div className="skeleton h-8 w-2/3" />
                  <div className="skeleton h-4 w-1/2" />
                  <div className="skeleton h-4 w-1/3" />
                </div>
              </div>
            </div>
          ) : detail === null ? (
            <p className="text-sm text-slate-500">No se ha podido cargar la ficha del anime.</p>
          ) : (
            <>
              {detail.bannerUrl ? (
                <div className="h-40 overflow-hidden rounded-lg md:h-52">
                  <img
                    src={detail.bannerUrl}
                    alt={`Cabecera de ${detail.title}`}
                    className="h-full w-full object-cover"
                  />
                </div>
              ) : null}

              <div className="flex flex-col gap-5 sm:flex-row">
                {detail.coverUrl ? (
                  <img
                    src={detail.coverUrl}
                    alt={`Portada de ${detail.title}`}
                    className="aspect-[2/3] w-28 shrink-0 rounded-lg object-cover md:w-32"
                  />
                ) : null}

                <div className="min-w-0">
                  <h2 id="anime-detail-title" className="headline text-balance">
                    {detail.title}
                  </h2>
                  <p className="mt-3 text-[12px] text-slate-500">{meta.join(" · ")}</p>
                  {detail.genres.length > 0 ? (
                    <p className="mt-2 text-[12px] text-slate-400">{detail.genres.join(", ")}</p>
                  ) : null}
                </div>
              </div>

              <section aria-labelledby="detail-progress" className="card">
                <h3 id="detail-progress" className="card-title">
                  Tu progreso
                </h3>

                {progress === null ? (
                  <p className="mt-2 text-[14px] text-slate-400">
                    Todavía no has guardado progreso de este título.
                  </p>
                ) : (
                  <div className="mt-3">
                    <div className="flex flex-wrap items-baseline justify-between gap-3">
                      <p className="text-sm text-slate-300">
                        {STATUS_LABELS[progress.status]} · Episodio {progress.episode} de{" "}
                        {progress.totalEpisodes ?? detail.episodes ?? "?"}
                      </p>
                      {progress.score === null ? null : (
                        <p className="numeric text-[15px] text-paper">{progress.score} puntos</p>
                      )}
                    </div>
                    <div className="mt-3 h-1 w-full overflow-hidden rounded-full bg-white/15">
                      <div
                        className="h-full rounded-full bg-accent-strong transition-[width] duration-500 ease-smooth"
                        style={{ width: `${Math.max(watchedPercent, 1.5)}%` }}
                      />
                    </div>
                  </div>
                )}
              </section>

              {detail.description ? (
                <section aria-labelledby="detail-synopsis" className="card">
                  <h3 id="detail-synopsis" className="card-title">
                    Sinopsis
                  </h3>
                  <p className="mt-2 whitespace-pre-line text-[14px] leading-relaxed text-slate-300">
                    {detail.description}
                  </p>
                </section>
              ) : null}

              <section aria-labelledby="detail-episodes" className="card">
                <h3 id="detail-episodes" className="card-title">
                  Episodios
                </h3>

                {actionError ? <p className="mt-2 text-xs text-rose-400">{actionError}</p> : null}
                {actionMessage ? (
                  <p className="mt-2 text-xs text-emerald-400">{actionMessage}</p>
                ) : null}

                {detail.episodes === null ? (
                  <p className="mt-3 text-sm text-slate-500">
                    AniList todavía no anuncia cuántos episodios tendrá.
                  </p>
                ) : (
                  <>
                    <div className="mt-3 grid max-h-64 grid-cols-6 gap-1.5 overflow-y-auto pr-1 sm:grid-cols-8 md:grid-cols-10">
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
                              className={`numeric rounded-md py-1.5 text-center text-[13px] transition-colors disabled:opacity-40 ${
                                watched
                                  ? "bg-accent-strong text-white"
                                  : "bg-ink-850 text-slate-300 hover:bg-ink-800"
                              }`}
                              onClick={() => void markEpisode(episode)}
                            >
                              {savingEpisode === episode ? "…" : episode}
                            </button>
                          );
                        },
                      )}
                    </div>
                    <p className="mt-3 text-[11px] text-slate-600">
                      {desktop
                        ? "Haz clic en un episodio para marcar hasta él como visto."
                        : "El progreso se guarda desde la app de escritorio."}
                    </p>
                  </>
                )}
              </section>
            </>
          )}
        </div>
      </section>
    </div>
  );
}
