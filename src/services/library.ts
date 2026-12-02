import { invoke } from "@tauri-apps/api/core";

import type { AnimeProgress } from "../types";
import { isDesktopRuntime } from "./auth";

/** Resultado de importar la biblioteca del proveedor. */
export interface PullOutcome {
  imported: number;
  skipped: number;
}

/** Lee el progreso guardado en local; fuera de Tauri devuelve una lista vacía. */
export async function fetchLocalProgress(): Promise<AnimeProgress[]> {
  if (!isDesktopRuntime()) {
    return [];
  }

  return invoke<AnimeProgress[]>("list_progress");
}

/** Importa la biblioteca de AniList al progreso local. */
export async function pullAniListLibrary(): Promise<PullOutcome> {
  if (!isDesktopRuntime()) {
    throw new Error("La importación de la biblioteca requiere la app de escritorio");
  }

  return invoke<PullOutcome>("anilist_pull_list");
}
