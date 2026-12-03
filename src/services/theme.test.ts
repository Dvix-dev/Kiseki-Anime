import { describe, expect, it } from "vitest";

import {
  ACCENT_COLORS,
  applyThemePreferences,
  DEFAULT_THEME_PREFERENCES,
  fetchThemePreferences,
  saveThemePreferences,
  THEME_MODES,
} from "./theme";

describe("preferencias visuales", () => {
  it("parte de OLED con el azul del sistema fuera de Tauri", async () => {
    await expect(fetchThemePreferences()).resolves.toEqual(DEFAULT_THEME_PREFERENCES);
    expect(DEFAULT_THEME_PREFERENCES.accent).toBe("blue");
  });

  it("rechaza guardar fuera de la app de escritorio", async () => {
    await expect(saveThemePreferences({ theme: "dark", accent: "blue" })).rejects.toThrow(
      /app de escritorio/,
    );
  });

  it("expone modos y acentos con identificadores únicos", () => {
    expect(THEME_MODES.map((mode) => mode.id)).toEqual(["oled", "dark", "system"]);
    expect(ACCENT_COLORS).toHaveLength(5);
    expect(new Set(ACCENT_COLORS.map((color) => color.id)).size).toBe(5);
  });

  it("aplicar el tema sin documento no falla", () => {
    expect(() => applyThemePreferences(DEFAULT_THEME_PREFERENCES)).not.toThrow();
  });
});
