import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";

/**
 * Vídeo libre de derechos para probar el reproductor externo.
 * Servido por test-videos.co.uk (Big Buck Bunny, Blender Foundation).
 */
export const DEMO_VIDEO_URL =
  "https://test-videos.co.uk/vids/bigbuckbunny/mp4/h264/360/Big_Buck_Bunny_360_10s_1MB.mp4";

/** Reproductor compatible con mpv detectado en el sistema. */
export interface InstalledPlayer {
  name: string;
  path: string;
}

/** Petición de reproducción para un reproductor externo. */
export interface ExternalPlaybackRequest {
  url: string;
  subtitleUrl: string | null;
  title: string | null;
  startSeconds: number;
}

function requireDesktop(): void {
  if (!isDesktopRuntime()) {
    throw new Error("El reproductor externo requiere la app de escritorio");
  }
}

/** Ruta guardada del reproductor externo, si existe. */
export async function fetchExternalPlayerPath(): Promise<string | null> {
  if (!isDesktopRuntime()) {
    return null;
  }

  return invoke<string | null>("external_player_path");
}

/** Detecta mpv y mpv.net instalados; fuera de escritorio devuelve una lista vacía. */
export async function detectPlayers(): Promise<InstalledPlayer[]> {
  if (!isDesktopRuntime()) {
    return [];
  }

  return invoke<InstalledPlayer[]>("detect_external_players");
}

/** Guarda o borra (con cadena vacía) la ruta del reproductor externo. */
export async function saveExternalPlayerPath(path: string): Promise<string | null> {
  requireDesktop();

  return invoke<string | null>("set_external_player_path", { path });
}

/** Lanza el reproductor externo y devuelve el PID del proceso. */
export async function launchExternalPlayer(
  path: string,
  request: ExternalPlaybackRequest,
): Promise<number> {
  requireDesktop();

  return invoke<number>("external_player_launch", { path, request });
}

/** Indica si la app corre en Android, donde no hay motor de reproducción propio. */
export function isAndroidRuntime(): boolean {
  return (
    isDesktopRuntime() && typeof navigator !== "undefined" && /Android/i.test(navigator.userAgent)
  );
}

/**
 * Abre el medio en el selector de reproductores de Android.
 *
 * El sistema lista las apps instaladas que acepten `video/*`; la URL, el
 * título, los subtítulos y la posición de reanudación viajan como extras.
 */
export async function launchAndroidPlayer(request: ExternalPlaybackRequest): Promise<void> {
  if (!isAndroidRuntime()) {
    throw new Error("El selector de reproductores requiere la app de Android");
  }

  await invoke("external_player_play_android", { request });
}
