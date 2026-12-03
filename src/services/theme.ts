import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";

/** Modo de tema disponible. */
export type ThemeMode = "oled" | "dark" | "system";

/** Color de acento disponible. */
export type AccentColor = "violet" | "blue" | "emerald" | "rose" | "amber";

/** Modos de tema con su descripción. */
export const THEME_MODES = [
  { id: "oled", label: "OLED", detail: "Negro puro y máximo contraste." },
  { id: "dark", label: "Grafito", detail: "Grises suaves con menos contraste." },
  { id: "system", label: "Sistema", detail: "Sigue la preferencia del sistema operativo." },
] as const;

/** Colores de acento con sus valores `rgb` para las variables CSS. */
export const ACCENT_COLORS = [
  { id: "blue", label: "Azul", accent: "74 158 255", strong: "10 111 216" },
  { id: "violet", label: "Violeta", accent: "184 166 255", strong: "124 92 255" },
  { id: "emerald", label: "Esmeralda", accent: "110 231 183", strong: "16 185 129" },
  { id: "rose", label: "Rosa", accent: "253 164 175", strong: "244 63 94" },
  { id: "amber", label: "Ámbar", accent: "252 211 77", strong: "245 158 11" },
] as const;

/** Preferencias visuales guardadas en SQLite. */
export interface ThemePreferences {
  theme: ThemeMode;
  accent: AccentColor;
}

/** Valores iniciales: OLED con el azul del sistema. */
export const DEFAULT_THEME_PREFERENCES: ThemePreferences = Object.freeze({
  theme: "oled",
  accent: "blue",
});

function resolveThemeMode(mode: ThemeMode): "oled" | "dark" {
  if (mode !== "system") {
    return mode;
  }

  if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
    return "oled";
  }

  return window.matchMedia("(prefers-color-scheme: light)").matches ? "dark" : "oled";
}

/** Aplica el tema y el acento sobre las variables CSS del documento. */
export function applyThemePreferences(preferences: ThemePreferences): void {
  if (typeof document === "undefined") {
    return;
  }

  const color =
    ACCENT_COLORS.find((option) => option.id === preferences.accent) ?? ACCENT_COLORS[0];
  const root = document.documentElement;

  root.style.setProperty("--accent", color.accent);
  root.style.setProperty("--accent-strong", color.strong);
  root.dataset.theme = resolveThemeMode(preferences.theme);
}

/**
 * Lee las preferencias visuales guardadas.
 * Fuera de Tauri devuelve las predeterminadas.
 */
export async function fetchThemePreferences(): Promise<ThemePreferences> {
  if (!isDesktopRuntime()) {
    return { ...DEFAULT_THEME_PREFERENCES };
  }

  return invoke<ThemePreferences>("theme_preferences");
}

/** Guarda el tema y el acento elegidos. */
export async function saveThemePreferences(
  preferences: ThemePreferences,
): Promise<ThemePreferences> {
  if (!isDesktopRuntime()) {
    throw new Error("El tema requiere la app de escritorio");
  }

  return invoke<ThemePreferences>("set_theme_preferences", { preferences });
}
