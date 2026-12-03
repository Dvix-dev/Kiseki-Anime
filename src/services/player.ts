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
    detail: "Reescalado 4K con los shaders Anime4K incluidos.",
  },
  {
    id: "kiseki-ultra",
    label: "Kiseki Ultra (4K + 60fps)",
    detail: "Shaders Anime4K HQ e interpolación nativa a 60 fps.",
  },
  {
    id: "experimental-ai",
    label: "Experimental (IA)",
    detail: "Aplica tu script .vpy de VapourSynth (RIFE u otros).",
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

/** Indica si el motor abre la ventana sin bordes. */
export async function fetchBorderlessWindow(): Promise<boolean> {
  if (!isDesktopRuntime()) {
    return false;
  }

  return invoke<boolean>("playback_borderless");
}

/** Guarda el modo ventana sin bordes para las próximas reproducciones. */
export async function saveBorderlessWindow(enabled: boolean): Promise<boolean> {
  if (!isDesktopRuntime()) {
    throw new Error("La ventana sin bordes requiere la app de escritorio");
  }

  return invoke<boolean>("set_playback_borderless", { enabled });
}

/** Script de VapourSynth guardado para el perfil Experimental (IA). */
export async function fetchVapourSynthScript(): Promise<string | null> {
  if (!isDesktopRuntime()) {
    return null;
  }

  return invoke<string | null>("vapoursynth_script");
}

/** Guarda o elimina el script `.vpy` del perfil experimental. */
export async function saveVapourSynthScript(path: string): Promise<string | null> {
  if (!isDesktopRuntime()) {
    throw new Error("El filtro VapourSynth requiere la app de escritorio");
  }

  return invoke<string | null>("set_vapoursynth_script", { path });
}
