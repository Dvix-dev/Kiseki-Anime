import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";

/** Idioma de audio preferido. */
export type AudioLanguage = "es" | "ja" | "en";

/** Idioma de subtítulos preferido. */
export type SubtitleLanguage = "es" | "en" | "ja";

/** Opciones de audio con su etiqueta. */
export const AUDIO_OPTIONS = [
  { id: "es", label: "Español (doblaje)" },
  { id: "ja", label: "Japonés (original)" },
  { id: "en", label: "Inglés" },
] as const;

/** Opciones de subtítulos con su etiqueta. */
export const SUBTITLE_OPTIONS = [
  { id: "es", label: "Español" },
  { id: "en", label: "Inglés" },
  { id: "ja", label: "Japonés" },
] as const;

/** Preferencias de audio y subtítulos guardadas en SQLite. */
export interface LanguagePreferences {
  audio: AudioLanguage;
  subtitles: SubtitleLanguage[];
}

/** Valores iniciales: doblaje y subtítulos en español. */
export const DEFAULT_LANGUAGE_PREFERENCES: LanguagePreferences = {
  audio: "es",
  subtitles: ["es"],
};

/**
 * Lee las preferencias de idioma guardadas.
 * Fuera de Tauri devuelve las predeterminadas.
 */
export async function fetchLanguagePreferences(): Promise<LanguagePreferences> {
  if (!isDesktopRuntime()) {
    return {
      ...DEFAULT_LANGUAGE_PREFERENCES,
      subtitles: [...DEFAULT_LANGUAGE_PREFERENCES.subtitles],
    };
  }

  return invoke<LanguagePreferences>("language_preferences");
}

/** Guarda los idiomas de audio y subtítulos elegidos. */
export async function saveLanguagePreferences(
  preferences: LanguagePreferences,
): Promise<LanguagePreferences> {
  if (!isDesktopRuntime()) {
    throw new Error("Las preferencias de idioma requieren la app de escritorio");
  }

  return invoke<LanguagePreferences>("set_language_preferences", { preferences });
}
