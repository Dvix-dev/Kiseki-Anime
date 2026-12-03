import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";
import type { QualityProfileId } from "./player";

/** Evento que avisa a la barra de que acaba de empezar una reproducción. */
export const PLAYER_STARTED_EVENT = "kiseki:player-started";

/** Datos con los que se arranca el motor mpv. */
export interface PlaybackStartRequest {
  url: string;
  subtitleUrl: string | null;
  title: string | null;
  startSeconds: number;
  profile: QualityProfileId;
}

/** Estado en vivo de la reproducción interna. */
export interface PlaybackStatus {
  active: boolean;
  paused: boolean;
  position: number;
  duration: number;
  title: string | null;
  ended: boolean;
}

/** Estado que se usa cuando no hay ninguna sesión de mpv. */
export const INACTIVE_PLAYBACK: PlaybackStatus = {
  active: false,
  paused: false,
  position: 0,
  duration: 0,
  title: null,
  ended: false,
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

/** Porcentaje reproducido entre 0 y 100. */
export function playbackProgress(status: PlaybackStatus): number {
  if (status.duration <= 0) {
    return 0;
  }

  return Math.min(100, Math.max(0, (status.position / status.duration) * 100));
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

/** Cierra la sesión de mpv. */
export async function stopPlayback(): Promise<PlaybackStatus> {
  requireDesktop();

  return invoke<PlaybackStatus>("player_stop");
}
