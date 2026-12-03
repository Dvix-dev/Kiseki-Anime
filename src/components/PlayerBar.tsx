import { useCallback, useEffect, useRef, useState } from "react";

import {
  describeTrack,
  fetchPlaybackStatus,
  formatPlaybackTime,
  INACTIVE_PLAYBACK,
  isPlaybackComplete,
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
  const completionNotified = useRef(false);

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
    if (!status.active) {
      completionNotified.current = false;
      return;
    }

    if (!completionNotified.current && isPlaybackComplete(status)) {
      completionNotified.current = true;
      window.dispatchEvent(new Event("kiseki:progress-updated"));
    }
  }, [status]);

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

  const skip = (delta: number) => {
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

  return (
    <div className="fixed inset-x-0 bottom-16 z-30 px-3 md:bottom-0 md:left-64 md:px-6">
      <div className="mx-auto mb-3 flex max-w-6xl flex-col gap-3 rounded-2xl border border-oled-border/80 bg-oled-surface/95 p-3 shadow-2xl backdrop-blur-xl sm:flex-row sm:items-center">
        <div className="flex min-w-0 flex-1 items-center gap-3">
          <span className="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-kiseki-500/15 text-kiseki-300">
            <Icon name="film" className="h-4 w-4" />
          </span>

          <div className="min-w-0 flex-1">
            <p className="truncate text-xs font-medium text-white">
              {status.title ?? "Reproduciendo en mpv"}
            </p>
            <div className="mt-1.5 flex items-center gap-2">
              <span className="text-[10px] tabular-nums text-slate-500">
                {formatPlaybackTime(status.position)}
              </span>
              <div className="h-1 flex-1 overflow-hidden rounded-full bg-white/10">
                <div
                  className="h-full rounded-full bg-gradient-to-r from-kiseki-600 to-kiseki-300 transition-all"
                  style={{ width: `${percent}%` }}
                />
              </div>
              <span className="text-[10px] tabular-nums text-slate-500">
                {formatPlaybackTime(status.duration)}
              </span>
            </div>

            {audioTracks.length + subtitleTracks.length > 0 ? (
              <div className="mt-2 flex flex-wrap items-center gap-3">
                {audioTracks.length > 1 ? (
                  <label className="flex items-center gap-1.5 text-[10px] uppercase tracking-[0.14em] text-slate-500">
                    Audio
                    <select
                      value={selectedAudio}
                      disabled={busy}
                      className="rounded-md border border-oled-border bg-oled-raised px-1.5 py-0.5 text-[11px] normal-case tracking-normal text-slate-200"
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
                  <label className="flex items-center gap-1.5 text-[10px] uppercase tracking-[0.14em] text-slate-500">
                    Subtítulos
                    <select
                      value={selectedSubtitle}
                      disabled={busy}
                      className="rounded-md border border-oled-border bg-oled-raised px-1.5 py-0.5 text-[11px] normal-case tracking-normal text-slate-200"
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
          <button
            type="button"
            aria-label={`Retroceder ${SKIP_SECONDS} segundos`}
            title={`Retroceder ${SKIP_SECONDS} segundos`}
            disabled={busy}
            className="btn btn-ghost h-9 w-9 rounded-full p-0 disabled:opacity-40"
            onClick={() => skip(-SKIP_SECONDS)}
          >
            <Icon name="rewind" className="h-4 w-4" />
          </button>

          <button
            type="button"
            aria-label={status.paused ? "Reanudar" : "Pausar"}
            title={status.paused ? "Reanudar" : "Pausar"}
            disabled={busy}
            className="btn btn-primary h-10 w-10 rounded-full p-0 disabled:opacity-40"
            onClick={() => void togglePause()}
          >
            <Icon name={status.paused ? "play" : "pause"} className="h-4 w-4" />
          </button>

          <button
            type="button"
            aria-label={`Avanzar ${SKIP_SECONDS} segundos`}
            title={`Avanzar ${SKIP_SECONDS} segundos`}
            disabled={busy}
            className="btn btn-ghost h-9 w-9 rounded-full p-0 disabled:opacity-40"
            onClick={() => skip(SKIP_SECONDS)}
          >
            <Icon name="forward" className="h-4 w-4" />
          </button>

          <button
            type="button"
            aria-label="Detener la reproducción"
            title="Detener la reproducción"
            disabled={busy}
            className="btn btn-ghost ml-1 h-9 w-9 rounded-full p-0 text-rose-300 disabled:opacity-40"
            onClick={() => void close()}
          >
            <Icon name="close" className="h-4 w-4" />
          </button>
        </div>
      </div>
    </div>
  );
}
