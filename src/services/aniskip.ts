import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";

/** Tipo de tramo que se puede saltar. */
export type SkipKind = "opening" | "ending" | "mixed-opening" | "mixed-ending";

/** Tramo de tiempo de intro u outro. */
export interface SkipTime {
  kind: SkipKind;
  startSeconds: number;
  endSeconds: number;
}

/**
 * Tramos de intro y outro de un episodio según AniSkip.
 * Fuera de Tauri devuelve una lista vacía: la consulta la hace el backend.
 */
export async function fetchSkipTimes(
  malId: number,
  episode: number,
  episodeLength?: number,
): Promise<SkipTime[]> {
  if (!isDesktopRuntime()) {
    return [];
  }

  return invoke<SkipTime[]>("aniskip_skip_times", {
    malId,
    episode,
    episodeLength: episodeLength ?? null,
  });
}
