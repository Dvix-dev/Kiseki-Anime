import { useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  ACCENT_COLORS,
  applyThemePreferences,
  DEFAULT_THEME_PREFERENCES,
  fetchThemePreferences,
  saveThemePreferences,
  THEME_MODES,
  type ThemePreferences,
} from "../services/theme";

function describeError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Selector de tema (OLED, Grafito o sistema) y color de acento. */
export function ThemeCard() {
  const desktop = isDesktopRuntime();
  const [preferences, setPreferences] = useState<ThemePreferences>({
    ...DEFAULT_THEME_PREFERENCES,
  });
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    fetchThemePreferences()
      .then((value) => {
        if (!active) {
          return;
        }

        setPreferences(value);
        applyThemePreferences(value);
      })
      .catch((cause: unknown) => {
        if (active) {
          setError(describeError(cause));
        }
      });

    return () => {
      active = false;
    };
  }, []);

  const update = async (next: ThemePreferences) => {
    setPreferences(next);
    applyThemePreferences(next);
    setError(null);
    setMessage(null);

    try {
      const saved = await saveThemePreferences(next);
      setPreferences(saved);
      applyThemePreferences(saved);
      setMessage("Preferencias guardadas.");
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  return (
    <section className="card space-y-4">
      <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">Apariencia</h2>

      <div className="space-y-2">
        <p className="text-xs uppercase tracking-widest text-slate-600">Tema</p>
        <div className="grid gap-2 sm:grid-cols-3">
          {THEME_MODES.map((mode) => {
            const selected = preferences.theme === mode.id;

            return (
              <button
                key={mode.id}
                type="button"
                aria-pressed={selected}
                disabled={!desktop}
                className={`flex flex-col gap-1 rounded-lg border p-3 text-left disabled:opacity-40 ${
                  selected
                    ? "border-kiseki-300 bg-kiseki-300/10"
                    : "border-oled-border bg-oled-raised hover:border-slate-500"
                }`}
                onClick={() => void update({ ...preferences, theme: mode.id })}
              >
                <span className="text-sm font-medium text-white">{mode.label}</span>
                <span className="text-xs text-slate-500">{mode.detail}</span>
              </button>
            );
          })}
        </div>
      </div>

      <div className="space-y-2">
        <p className="text-xs uppercase tracking-widest text-slate-600">Color de acento</p>
        <div className="flex flex-wrap gap-2">
          {ACCENT_COLORS.map((color) => {
            const selected = preferences.accent === color.id;

            return (
              <button
                key={color.id}
                type="button"
                aria-label={`Acento ${color.label}`}
                aria-pressed={selected}
                disabled={!desktop}
                className={`h-9 w-9 rounded-full border-2 transition-transform hover:scale-110 disabled:opacity-40 ${
                  selected ? "border-white" : "border-transparent"
                }`}
                style={{ backgroundColor: `rgb(${color.accent})` }}
                onClick={() => void update({ ...preferences, accent: color.id })}
              />
            );
          })}
        </div>
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}
      {message ? <p className="text-xs text-slate-500">{message}</p> : null}

      <p className="text-xs text-slate-600">
        {desktop
          ? "El tema y el acento se guardan en SQLite; «Sistema» usa OLED en modo oscuro y Grafito en modo claro."
          : "La apariencia se guarda desde la app de escritorio."}
      </p>
    </section>
  );
}
