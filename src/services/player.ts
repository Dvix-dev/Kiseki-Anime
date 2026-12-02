import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";

/** Perfiles de calidad visual disponibles, en el orden de la interfaz. */
export const QUALITY_PROFILES = [
  {
    id: "standard",
    label: "Estándar",
    detail: "Reproducción nativa sin filtros.",
  },
  {
    id: "kiseki-4k",
    label: "Kiseki 4K (Anime4K)",
    detail: "Reescalado 4K con shaders Anime4K.",
  },
  {
    id: "kiseki-ultra",
    label: "Kiseki Ultra (4K + 60fps)",
    detail: "Anime4K HQ e interpolación nativa de MPV.",
  },
  {
    id: "experimental-ai",
    label: "Experimental (IA)",
    detail: "VapourSynth y RIFE en GPUs compatibles.",
  },
] as const;

/** Identificador de un perfil de calidad. */
export type QualityProfileId = (typeof QUALITY_PROFILES)[number]["id"];

/** Perfil recomendado cuando el usuario aún no ha elegido otro. */
export const DEFAULT_QUALITY_PROFILE: QualityProfileId = "kiseki-ultra";

/**
 * Lee el perfil guardado en SQLite.
 * Fuera de Tauri devuelve el perfil recomendado.
 */
export async function fetchPlaybackProfile(): Promise<QualityProfileId> {
  if (!isDesktopRuntime()) {
    return DEFAULT_QUALITY_PROFILE;
  }

  return invoke<QualityProfileId>("playback_profile");
}

/** Guarda el perfil elegido para aplicarlo al reproducir. */
export async function savePlaybackProfile(profile: QualityProfileId): Promise<QualityProfileId> {
  if (!isDesktopRuntime()) {
    throw new Error("El perfil de calidad requiere la app de escritorio");
  }

  return invoke<QualityProfileId>("set_playback_profile", { profile });
}
