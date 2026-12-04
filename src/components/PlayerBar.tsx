import { useCallback, useEffect, useState } from "react";

import { fetchSkipTimes, skipLabel, skipTimeAt, type SkipTime } from "../services/aniskip";
import {
  describeTrack,
  fetchPlaybackStatus,
  formatPlaybackTime,
  INACTIVE_PLAYBACK,
  PLAYER_STARTED_EVENT,
  playbackProgress,
  seekPlayback,
  setPlaybackPaused,
  setPlaybackTrack,
  stopPlayback,
  type PlaybackStatus,
} from "../services/playerSession";
import { Icon } from "./Icon";

/** Intervalo de sondeo del estado de mpv. */
const POLL_MS = 1_000;

/** Segundos que salta cada botón de retroceso o avance. */
const SKIP_SECONDS = 10;

/** Barra inferior con el estado en vivo de la sesión de mpv. */
export function PlayerBar() {
  const [status, setStatus] = useState<PlaybackStatus>(INACTIVE_PLAYBACK);
  const [busy, setBusy] = useState(false);
  const [skipTimes, setSkipTimes] = useState<SkipTime[]>([]);
  const malId = status.context?.malId ?? null;
  const episode = status.context?.episode ?? null;
  const episodeLength = status.duration > 0 ? Math.round(status.duration) : null;

  const refresh = useCallback(async () => {
    try {
      setStatus(await fetchPlaybackStatus());
    } catch {
      // Una sesión cerrada no debe romper la interfaz.
    }
  }, []);

  useEffect(() => {
    void refresh();

    const timer = window.setInterval(() => void refresh(), POLL_MS);
    const handleStarted = () => void refresh();

    window.addEventListener(PLAYER_STARTED_EVENT, handleStarted);

    return () => {
      window.clearInterval(timer);
      window.removeEventListener(PLAYER_STARTED_EVENT, handleStarted);
    };
  }, [refresh]);

  useEffect(() => {
    if (!status.active || malId === null || episode === null) {
      setSkipTimes([]);
      return;
    }

    let active = true;

    setSkipTimes([]);

    // AniSkip filtra por la duración real del archivo; si esa release no tiene
    // tiempos, se consultan todas las conocidas para no perder el botón.
    const load = async () => {
      const times = await fetchSkipTimes(malId, episode, episodeLength ?? undefined);

      return times.length > 0 || episodeLength === null ? times : fetchSkipTimes(malId, episode);
    };

    load()
      .then((times) => {
        if (active) {
          setSkipTimes(times);
        }
      })
      .catch(() => {
        // AniSkip es opcional: sin tiempos la barra funciona igual.
      });

    return () => {
      active = false;
    };
  }, [status.active, malId, episode, episodeLength]);

  const run = async (action: () => Promise<PlaybackStatus>) => {
    setBusy(true);

    try {
      setStatus(await action());
    } catch {
      // Si mpv ya se cerró, la siguiente consulta ocultará la barra.
    } finally {
      setBusy(false);
    }
  };

  const togglePause = () => run(() => setPlaybackPaused(!status.paused));

  const seekBy = (delta: number) => {
    const upper = status.duration > 0 ? status.duration : status.position + SKIP_SECONDS;
    const target = Math.max(0, Math.min(upper, status.position + delta));

    void run(() => seekPlayback(target));
  };

  const close = () =>
    run(async () => {
      await stopPlayback();

      return { ...INACTIVE_PLAYBACK };
    });

  const selectTrack = (kind: "audio" | "subtitle", value: string) => {
    const id = value === "" ? null : Number(value);

    void run(() => setPlaybackTrack(kind, id));
  };

  if (!status.active) {
    return null;
  }

  const percent = playbackProgress(status);
  const audioTracks = status.tracks.filter((track) => track.type === "audio");
  const subtitleTracks = status.tracks.filter((track) => track.type === "sub");
  const selectedAudio = String(audioTracks.find((track) => track.selected)?.id ?? "");
  const selectedSubtitle = String(subtitleTracks.find((track) => track.selected)?.id ?? "");
  const activeSkip = skipTimeAt(skipTimes, status.position);
  const skipTarget = activeSkip?.endSeconds ?? null;

  return (
    <div className="fixed inset-x-0 bottom-16 z-30 px-3 md:bottom-0 md:left-[248px] md:px-6">
      <div className="material mx-auto mb-3 flex max-w-[1040px] flex-col gap-3 rounded-2xl border border-white/10 px-4 py-3 shadow-xl sm:flex-row sm:items-center">
        <div className="flex min-w-0 flex-1 items-center gap-3">
          <span className="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-white/10 text-accent">
            <Icon name="film" className="h-4 w-4" />
          </span>

          <div className="min-w-0 flex-1">
            <p className="truncate text-[13px] font-medium text-paper">
              {status.title ?? "Reproduciendo en mpv"}
            </p>
            <div className="mt-2 flex items-center gap-3">
              <span className="numeric text-[11px] text-slate-500">
                {formatPlaybackTime(status.position)}
              </span>
              <div className="h-1 flex-1 overflow-hidden rounded-full bg-white/15">
                <div
                  className="h-full rounded-full bg-accent-strong transition-[width] duration-500 ease-smooth"
                  style={{ width: `${percent}%` }}
                />
              </div>
              <span className="numeric text-[11px] text-slate-500">
                {formatPlaybackTime(status.duration)}
              </span>
            </div>

            {audioTracks.length + subtitleTracks.length > 0 ? (
              <div className="mt-2 flex flex-wrap items-center gap-3">
                {audioTracks.length > 1 ? (
                  <label className="flex items-center gap-1.5 text-[10px] text-slate-500">
                    Audio
                    <select
                      value={selectedAudio}
                      disabled={busy}
                      className="rounded-md bg-white/10 px-1.5 py-0.5 text-[11px] text-slate-200"
                      onChange={(event) => selectTrack("audio", event.target.value)}
                    >
                      {audioTracks.map((track) => (
                        <option key={track.id} value={track.id}>
                          {describeTrack(track)}
                        </option>
                      ))}
                    </select>
                  </label>
                ) : null}

                {subtitleTracks.length > 0 ? (
                  <label className="flex items-center gap-1.5 text-[10px] text-slate-500">
                    Subtítulos
                    <select
                      value={selectedSubtitle}
                      disabled={busy}
                      className="rounded-md bg-white/10 px-1.5 py-0.5 text-[11px] text-slate-200"
                      onChange={(event) => selectTrack("subtitle", event.target.value)}
                    >
                      <option value="">Desactivados</option>
                      {subtitleTracks.map((track) => (
                        <option key={track.id} value={track.id}>
                          {describeTrack(track)}
                        </option>
                      ))}
                    </select>
                  </label>
                ) : null}
              </div>
            ) : null}
          </div>
        </div>

        <div className="flex items-center justify-end gap-1">
          {skipTarget !== null && activeSkip !== null ? (
            <button
              type="button"
              className="btn btn-primary btn-xs mr-1"
              disabled={busy}
              onClick={() => void run(() => seekPlayback(skipTarget))}
            >
              {skipLabel(activeSkip.kind)}
            </button>
          ) : null}

          <button
            type="button"
            aria-label={`Retroceder ${SKIP_SECONDS} segundos`}
            title={`Retroceder ${SKIP_SECONDS} segundos`}
            disabled={busy}
            className="flex h-9 w-9 items-center justify-center rounded-full text-slate-300 transition-colors hover:bg-white/10 disabled:opacity-40"
            onClick={() => seekBy(-SKIP_SECONDS)}
          >
            <Icon name="rewind" className="h-4 w-4" />
          </button>

          <button
            type="button"
            aria-label={status.paused ? "Reanudar" : "Pausar"}
            title={status.paused ? "Reanudar" : "Pausar"}
            disabled={busy}
            className="flex h-10 w-10 items-center justify-center rounded-full bg-accent-strong text-white transition-colors hover:bg-accent hover:text-black disabled:opacity-40"
            onClick={() => void togglePause()}
          >
            <Icon name={status.paused ? "play" : "pause"} className="h-4 w-4" />
          </button>

          <button
            type="button"
            aria-label={`Avanzar ${SKIP_SECONDS} segundos`}
            title={`Avanzar ${SKIP_SECONDS} segundos`}
            disabled={busy}
            className="flex h-9 w-9 items-center justify-center rounded-full text-slate-300 transition-colors hover:bg-white/10 disabled:opacity-40"
            onClick={() => seekBy(SKIP_SECONDS)}
          >
            <Icon name="forward" className="h-4 w-4" />
          </button>

          <button
            type="button"
            aria-label="Detener la reproducción"
            title="Detener la reproducción"
            disabled={busy}
            className="ml-1 flex h-9 w-9 items-center justify-center rounded-full text-rose-400 transition-colors hover:bg-white/10 disabled:opacity-40"
            onClick={() => void close()}
          >
            <Icon name="close" className="h-4 w-4" />
          </button>
        </div>
      </div>
    </div>
  );
}
