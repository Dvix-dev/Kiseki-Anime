import { useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  DEFAULT_QUALITY_PROFILE,
  fetchPlaybackProfile,
  QUALITY_PROFILES,
  savePlaybackProfile,
  type QualityProfileId,
} from "../services/player";

function describeError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Selector del perfil de calidad visual, guardado en SQLite. */
export function PlaybackProfileCard() {
  const desktop = isDesktopRuntime();
  const [profile, setProfile] = useState<QualityProfileId>(DEFAULT_QUALITY_PROFILE);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    fetchPlaybackProfile()
      .then((value) => {
        if (active) {
          setProfile(value);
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

  const select = async (id: QualityProfileId) => {
    if (id === profile) {
      return;
    }

    setError(null);
    setMessage(null);

    try {
      setProfile(await savePlaybackProfile(id));
      setMessage("Perfil guardado. Se aplicará al reproducir.");
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  return (
    <section className="card space-y-4">
      <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
        Perfil de calidad
      </h2>

      <div className="grid gap-3 sm:grid-cols-2">
        {QUALITY_PROFILES.map((option) => {
          const selected = option.id === profile;

          return (
            <button
              key={option.id}
              type="button"
              aria-pressed={selected}
              className={`flex flex-col gap-1 rounded-lg border p-3 text-left transition-colors ${
                selected
                  ? "border-kiseki-300 bg-kiseki-300/10"
                  : "border-oled-border bg-oled-raised hover:border-slate-500"
              }`}
              onClick={() => void select(option.id)}
            >
              <span className="text-sm font-medium text-white">{option.label}</span>
              <span className="text-xs text-slate-500">{option.detail}</span>
              {selected ? (
                <span className="text-xs font-medium text-kiseki-300">Seleccionado</span>
              ) : null}
            </button>
          );
        })}
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}
      {message ? <p className="text-xs text-slate-500">{message}</p> : null}

      <p className="text-xs text-slate-600">
        {desktop
          ? "El perfil se guarda en SQLite; el motor libmpv lo aplicará al reproducir."
          : "El perfil se guarda desde la app de escritorio."}
      </p>
    </section>
  );
}
