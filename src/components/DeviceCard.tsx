import { useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  applyOrientation,
  fetchOrientationPreference,
  ORIENTATION_OPTIONS,
  saveOrientationPreference,
  type OrientationPreference,
} from "../services/orientation";

function describeError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Preferencia de orientación para la pantalla móvil. */
export function DeviceCard() {
  const desktop = isDesktopRuntime();
  const [orientation, setOrientation] = useState<OrientationPreference>("auto");
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    fetchOrientationPreference()
      .then((value) => {
        if (active) {
          setOrientation(value);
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

  const choose = async (preference: OrientationPreference) => {
    setError(null);
    setMessage(null);

    try {
      const saved = await saveOrientationPreference(preference);
      setOrientation(saved);

      const applied = await applyOrientation(saved);

      setMessage(
        applied
          ? "Orientación aplicada."
          : "Guardada; se aplicará en móvil si el sistema lo permite.",
      );
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  return (
    <section className="card space-y-4">
      <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
        Pantalla móvil
      </h2>

      <div className="space-y-2">
        <p className="text-xs uppercase tracking-widest text-slate-600">Orientación</p>
        <div className="flex flex-wrap gap-2">
          {ORIENTATION_OPTIONS.map((option) => (
            <button
              key={option.id}
              type="button"
              aria-pressed={orientation === option.id}
              disabled={!desktop}
              className={`rounded-full border px-3 py-1 text-xs font-medium disabled:opacity-40 ${
                orientation === option.id
                  ? "border-kiseki-500 bg-kiseki-500/20 text-white"
                  : "border-oled-border bg-oled-raised text-slate-300"
              }`}
              onClick={() => void choose(option.id)}
            >
              {option.label}
            </button>
          ))}
        </div>
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}
      {message ? <p className="text-xs text-slate-500">{message}</p> : null}

      <p className="text-xs text-slate-600">
        {desktop
          ? "Se guarda en SQLite y se aplica al arrancar en Android/iOS; en escritorio no cambia la ventana."
          : "La orientación se configura desde la app de escritorio."}
      </p>
    </section>
  );
}
