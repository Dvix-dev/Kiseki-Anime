import { describe, expect, it } from "vitest";

import {
  AUDIO_OPTIONS,
  DEFAULT_LANGUAGE_PREFERENCES,
  fetchLanguagePreferences,
  saveLanguagePreferences,
  type LanguagePreferences,
  SUBTITLE_OPTIONS,
} from "./languages";

describe("preferencias de idioma", () => {
  it("parte de doblaje y subtítulos en español fuera de Tauri", async () => {
    await expect(fetchLanguagePreferences()).resolves.toEqual(DEFAULT_LANGUAGE_PREFERENCES);
  });

  it("rechaza guardar fuera de la app de escritorio", async () => {
    const preferences: LanguagePreferences = { audio: "ja", subtitles: ["es", "en"] };

    await expect(saveLanguagePreferences(preferences)).rejects.toThrow(/app de escritorio/);
  });

  it("expone opciones con identificadores únicos", () => {
    expect(AUDIO_OPTIONS).toHaveLength(3);
    expect(SUBTITLE_OPTIONS).toHaveLength(3);
    expect(new Set(SUBTITLE_OPTIONS.map((option) => option.id)).size).toBe(3);
  });
});
