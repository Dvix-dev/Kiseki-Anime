import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";
import type { AnimeProgress } from "../types";
import type { QualityProfileId, WindowSize } from "./player";

/** Evento que avisa a la barra de que acaba de empezar una reproducción. */
export const PLAYER_STARTED_EVENT = "kiseki:player-started";

/** Evento del backend cuando el auto-tracking guarda un episodio. */
export const PROGRESS_SAVED_EVENT = "kiseki:progress-saved";

/** Contexto del título para guardar el progreso automáticamente. */
export interface PlaybackContext {
  animeId: number;
  title: string;
  episode: number;
  totalEpisodes: number | null;
  malId: number | null;
}

/** Datos con los que se arranca el motor mpv. */
export interface PlaybackStartRequest {
  url: string;
  subtitleUrl: string | null;
  title: string | null;
  startSeconds: number;
  profile: QualityProfileId;
  borderless: boolean;
  windowSize: WindowSize;
  context: PlaybackContext | null;
}

/** Pista de audio, vídeo o subtítulos del medio. */
export interface PlaybackTrack {
  id: number;
  type: string;
  language: string | null;
  title: string | null;
  codec: string | null;
  selected: boolean;
  external: boolean;
}

/** Tipos de pista que se pueden seleccionar. */
export type TrackKind = "audio" | "subtitle" | "video";

/** Estado en vivo de la reproducción interna. */
export interface PlaybackStatus {
  active: boolean;
  paused: boolean;
  position: number;
  duration: number;
  title: string | null;
  tracks: PlaybackTrack[];
  context: PlaybackContext | null;
}

/** Estado que se usa cuando no hay ninguna sesión de mpv. */
export const INACTIVE_PLAYBACK: PlaybackStatus = {
  active: false,
  paused: false,
  position: 0,
  duration: 0,
  title: null,
  tracks: [],
  context: null,
};

function requireDesktop(): void {
  if (!isDesktopRuntime()) {
    throw new Error("La reproducción interna requiere la app de escritorio");
  }
}

/** Formatea segundos como `m:ss` o `h:mm:ss`. */
export function formatPlaybackTime(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds <= 0) {
    return "0:00";
  }

  const total = Math.floor(seconds);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const remaining = (total % 60).toString().padStart(2, "0");

  if (hours > 0) {
    return `${hours}:${minutes.toString().padStart(2, "0")}:${remaining}`;
  }

  return `${minutes}:${remaining}`;
}

/** Etiqueta legible de una pista: título, idioma o código, con su códec. */
export function describeTrack(track: PlaybackTrack): string {
  const language = track.language === null ? null : track.language.toUpperCase();
  const label = track.title ?? language ?? (track.external ? "Pista externa" : "Pista");

  return track.codec === null ? label : `${label} · ${track.codec}`;
}

/** Porcentaje reproducido entre 0 y 100. */
export function playbackProgress(status: PlaybackStatus): number {
  if (status.duration <= 0) {
    return 0;
  }

  return Math.min(100, Math.max(0, (status.position / status.duration) * 100));
}

/**
 * Contexto de auto-tracking a partir de una entrada elegida por el usuario.
 *
 * No se deduce nunca del id de la extensión: sin una entrada vinculada
 * explícitamente devuelve `null` y la reproducción no guarda progreso.
 */
export function playbackContextFor(
  tracked: AnimeProgress | null,
  episode: number,
  malId: number | null = null,
): PlaybackContext | null {
  if (tracked === null || !Number.isInteger(tracked.animeId) || tracked.animeId <= 0) {
    return null;
  }

  return {
    animeId: tracked.animeId,
    title: tracked.title,
    episode,
    totalEpisodes: tracked.totalEpisodes,
    malId,
  };
}

/** Segundos que se retrocede al reanudar para recuperar el contexto. */
export const RESUME_REWIND_SECONDS = 3;

/**
 * Segundo desde el que reanudar un episodio.
 *
 * Solo aplica si la entrada guardada está en ese mismo episodio; la posición
 * se persiste mientras se reproduce y se redondea hacia atrás.
 */
export function resumeSecondsFor(tracked: AnimeProgress | null, episode: number): number {
  if (tracked === null || tracked.episode !== episode || tracked.positionSeconds <= 0) {
    return 0;
  }

  return Math.max(0, Math.floor(tracked.positionSeconds) - RESUME_REWIND_SECONDS);
}

/** Arranca mpv con el perfil indicado y devuelve su estado inicial. */
export async function startPlayback(
  player: string,
  request: PlaybackStartRequest,
): Promise<PlaybackStatus> {
  requireDesktop();

  return invoke<PlaybackStatus>("player_start", { player, request });
}

/** Estado actual; fuera de escritorio siempre está inactivo. */
export async function fetchPlaybackStatus(): Promise<PlaybackStatus> {
  if (!isDesktopRuntime()) {
    return { ...INACTIVE_PLAYBACK };
  }

  return invoke<PlaybackStatus>("player_status");
}

/** Pausa o reanuda la sesión en curso. */
export async function setPlaybackPaused(paused: boolean): Promise<PlaybackStatus> {
  requireDesktop();

  return invoke<PlaybackStatus>("player_set_paused", { paused });
}

/** Salta a un segundo concreto. */
export async function seekPlayback(seconds: number): Promise<PlaybackStatus> {
  requireDesktop();

  return invoke<PlaybackStatus>("player_seek", { seconds });
}

/** Cambia la pista activa; `null` desactiva esa pista. */
export async function setPlaybackTrack(
  kind: TrackKind,
  id: number | null,
): Promise<PlaybackStatus> {
  requireDesktop();

  return invoke<PlaybackStatus>("player_set_track", { kind, id });
}

/** Cierra la sesión de mpv. */
export async function stopPlayback(): Promise<PlaybackStatus> {
  requireDesktop();

  return invoke<PlaybackStatus>("player_stop");
}
