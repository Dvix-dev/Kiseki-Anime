import { useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  AUDIO_OPTIONS,
  DEFAULT_LANGUAGE_PREFERENCES,
  fetchLanguagePreferences,
  saveLanguagePreferences,
  SUBTITLE_OPTIONS,
  type LanguagePreferences,
  type SubtitleLanguage,
} from "../services/languages";

function describeError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Preferencias de audio y subtítulos aplicadas al resolver fuentes. */
export function LanguageCard() {
  const desktop = isDesktopRuntime();
  const [preferences, setPreferences] = useState<LanguagePreferences>({
    ...DEFAULT_LANGUAGE_PREFERENCES,
    subtitles: [...DEFAULT_LANGUAGE_PREFERENCES.subtitles],
  });
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    fetchLanguagePreferences()
      .then((value) => {
        if (active) {
          setPreferences(value);
        }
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

  const update = async (next: LanguagePreferences) => {
    setPreferences(next);
    setError(null);
    setMessage(null);

    try {
      setPreferences(await saveLanguagePreferences(next));
      setMessage("Preferencias guardadas.");
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  const toggleSubtitle = (language: SubtitleLanguage) => {
    const subtitles = preferences.subtitles.includes(language)
      ? preferences.subtitles.filter((item) => item !== language)
      : [...preferences.subtitles, language];

    void update({ ...preferences, subtitles });
  };

  return (
    <section className="card space-y-4">
      <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
        Audio y subtítulos
      </h2>

      <div className="space-y-2">
        <p className="text-xs uppercase tracking-widest text-slate-600">Audio preferido</p>
        <div className="flex flex-wrap gap-2">
          {AUDIO_OPTIONS.map((option) => (
            <button
              key={option.id}
              type="button"
              aria-pressed={preferences.audio === option.id}
              disabled={!desktop}
              className={`rounded-full border px-3 py-1 text-xs font-medium disabled:opacity-40 ${
                preferences.audio === option.id
                  ? "border-kiseki-500 bg-kiseki-500/20 text-white"
                  : "border-oled-border bg-oled-raised text-slate-300"
              }`}
              onClick={() => void update({ ...preferences, audio: option.id })}
            >
              {option.label}
            </button>
          ))}
        </div>
      </div>

      <div className="space-y-2">
        <p className="text-xs uppercase tracking-widest text-slate-600">Subtítulos</p>
        <div className="flex flex-wrap gap-2">
          {SUBTITLE_OPTIONS.map((option) => {
            const selected = preferences.subtitles.includes(option.id);

            return (
              <button
                key={option.id}
                type="button"
                aria-pressed={selected}
                disabled={!desktop}
                className={`rounded-full border px-3 py-1 text-xs font-medium disabled:opacity-40 ${
                  selected
                    ? "border-kiseki-500 bg-kiseki-500/20 text-white"
                    : "border-oled-border bg-oled-raised text-slate-300"
                }`}
                onClick={() => toggleSubtitle(option.id)}
              >
                {option.label}
              </button>
            );
          })}
        </div>
        <p className="text-xs text-slate-600">
          Sin ninguno seleccionado se acepta cualquier subtítulo que ofrezca la extensión.
        </p>
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}
      {message ? <p className="text-xs text-slate-500">{message}</p> : null}

      <p className="text-xs text-slate-600">
        {desktop
          ? "Se guardan en SQLite y se envían a la extensión al pedir fuentes; la pista concreta se elegirá al reproducir."
          : "Los idiomas se configuran desde la app de escritorio."}
      </p>
    </section>
  );
}
