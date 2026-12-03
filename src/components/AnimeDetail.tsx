import { useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import { fetchAnimeDetail, type AnimeDetail as AnimeDetailData } from "../services/detail";
import { fetchLocalProgress, recordWatchedEpisode } from "../services/library";
import { STATUS_LABELS } from "../services/libraryFilters";
import { SEARCH_FORMATS, SEARCH_STATUSES } from "../services/search";
import type { AnimeProgress } from "../types";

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

/** Ficha de detalle: sinopsis, metadatos, progreso local y lista de episodios. */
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

  return (
    <section id="anime-detail" className="card space-y-4">
      <div className="flex items-center justify-between gap-4">
        <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
          Ficha del anime
        </h2>
        <button
          type="button"
          className="rounded-lg border border-oled-border px-3 py-1 text-xs text-slate-300"
          onClick={onClose}
        >
          Cerrar
        </button>
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}

      {loading ? (
        <p className="text-sm text-slate-500">Cargando ficha…</p>
      ) : detail === null ? (
        <p className="text-sm text-slate-500">No se ha podido cargar la ficha del anime.</p>
      ) : (
        <div className="space-y-4">
          {detail.bannerUrl ? (
            <img
              src={detail.bannerUrl}
              alt={`Cabecera de ${detail.title}`}
              className="h-40 w-full rounded-lg border border-oled-border object-cover"
            />
          ) : null}

          <div className="flex flex-col gap-4 sm:flex-row">
            {detail.coverUrl ? (
              <img
                src={detail.coverUrl}
                alt={`Portada de ${detail.title}`}
                className="aspect-[2/3] w-32 shrink-0 rounded-lg border border-oled-border object-cover"
              />
            ) : null}

            <div className="space-y-2">
              <h3 className="text-xl font-semibold text-white">{detail.title}</h3>
              <p className="text-xs text-slate-500">{meta.join(" · ")}</p>
              {detail.genres.length > 0 ? (
                <div className="flex flex-wrap gap-2">
                  {detail.genres.map((genre) => (
                    <span key={genre} className="badge">
                      {genre}
                    </span>
                  ))}
                </div>
              ) : null}
            </div>
          </div>

          <div className="rounded-lg border border-oled-border bg-oled-raised p-4">
            <h4 className="text-xs font-semibold uppercase tracking-widest text-slate-500">
              Tu progreso
            </h4>
            {progress === null ? (
              <p className="mt-2 text-sm text-slate-400">
                Todavía no has guardado progreso de este título.
              </p>
            ) : (
              <p className="mt-2 text-sm text-slate-300">
                {STATUS_LABELS[progress.status]} · Episodio {progress.episode} /{" "}
                {progress.totalEpisodes ?? detail.episodes ?? "?"}
                {progress.score === null ? "" : ` · ★ ${progress.score}`}
              </p>
            )}
          </div>

          {detail.description ? (
            <p className="whitespace-pre-line text-sm leading-relaxed text-slate-300">
              {detail.description}
            </p>
          ) : null}

          <div className="space-y-2">
            <h4 className="text-xs font-semibold uppercase tracking-widest text-slate-500">
              Episodios
            </h4>
            {actionError ? <p className="text-xs text-rose-400">{actionError}</p> : null}
            {actionMessage ? <p className="text-xs text-slate-500">{actionMessage}</p> : null}
            {detail.episodes === null ? (
              <p className="text-sm text-slate-500">
                AniList todavía no anuncia cuántos episodios tendrá.
              </p>
            ) : (
              <>
                <div className="grid max-h-56 grid-cols-5 gap-2 overflow-y-auto sm:grid-cols-10">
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
                          className={`rounded-lg border px-2 py-1 text-center text-xs disabled:opacity-40 ${
                            watched
                              ? "border-kiseki-500 bg-kiseki-500/20 text-white"
                              : "border-oled-border bg-oled-raised text-slate-400"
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
        </div>
      )}
    </section>
  );
}
