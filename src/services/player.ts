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

/** Tamaños de ventana disponibles para los escaladores externos. */
export const WINDOW_SIZES = [
  { id: "native", label: "Nativo" },
  { id: "720p", label: "720p · 1280 × 720" },
  { id: "1080p", label: "1080p · 1920 × 1080" },
  { id: "1440p", label: "1440p · 2560 × 1440" },
  { id: "2160p", label: "4K · 3840 × 2160" },
] as const;

/** Identificador del tamaño de ventana del motor. */
export type WindowSize = (typeof WINDOW_SIZES)[number]["id"];

function isWindowSize(value: string): value is WindowSize {
  return WINDOW_SIZES.some((size) => size.id === value);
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

/** Tamaño de ventana guardado para el motor. */
export async function fetchWindowSize(): Promise<WindowSize> {
  if (!isDesktopRuntime()) {
    return "native";
  }

  const stored = await invoke<string>("playback_window_size");

  return isWindowSize(stored) ? stored : "native";
}

/** Guarda el tamaño de ventana del motor. */
export async function saveWindowSize(size: WindowSize): Promise<WindowSize> {
  if (!isDesktopRuntime()) {
    throw new Error("El tamaño de ventana requiere la app de escritorio");
  }

  const stored = await invoke<string>("set_playback_window_size", { size });

  return isWindowSize(stored) ? stored : "native";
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
