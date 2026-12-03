import { useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  fetchBorderlessWindow,
  fetchWindowSize,
  saveBorderlessWindow,
  saveWindowSize,
  WINDOW_SIZES,
  type WindowSize,
} from "../services/player";

/** Ajustes del motor: ventana sin decoración y tamaño para escaladores externos. */
export function PlaybackWindowCard() {
  const desktop = isDesktopRuntime();
  const [enabled, setEnabled] = useState(false);
  const [windowSize, setWindowSize] = useState<WindowSize>("native");
  const [loaded, setLoaded] = useState(!desktop);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [savingSize, setSavingSize] = useState(false);

  useEffect(() => {
    if (!desktop) {
      return;
    }

    let active = true;

    Promise.all([fetchBorderlessWindow(), fetchWindowSize()])
      .then(([borderless, size]) => {
        if (active) {
          setEnabled(borderless);
          setWindowSize(size);
        }
      })
      .catch(() => {
        if (active) {
          setError("No se pudo leer el ajuste");
        }
      })
      .finally(() => {
        if (active) {
          setLoaded(true);
        }
      });

    return () => {
      active = false;
    };
  }, [desktop]);

  const toggle = async () => {
    if (!desktop || saving) {
      return;
    }

    const next = !enabled;
    setEnabled(next);
    setSaving(true);
    setError(null);

    try {
      await saveBorderlessWindow(next);
    } catch {
      setEnabled(!next);
      setError("No se pudo guardar el ajuste");
    } finally {
      setSaving(false);
    }
  };

  const changeSize = async (size: WindowSize) => {
    if (!desktop || savingSize) {
      return;
    }

    const previous = windowSize;
    setWindowSize(size);
    setSavingSize(true);
    setError(null);

    try {
      setWindowSize(await saveWindowSize(size));
    } catch {
      setWindowSize(previous);
      setError("No se pudo guardar el tamaño de ventana");
    } finally {
      setSavingSize(false);
    }
  };

  return (
    <section aria-labelledby="playback-window-title" className="card">
      <div className="flex items-start justify-between gap-4">
        <div className="min-w-0">
          <h2 id="playback-window-title" className="card-title">
            Ventana y escalado
          </h2>
          <p className="mt-1 text-[13px] leading-relaxed text-slate-400">
            Abre mpv sin barra ni marco y con un tamaño fijo. Útil si escalas la imagen con Lossless
            Scaling o Magpie.
          </p>
        </div>

        <button
          type="button"
          role="switch"
          aria-checked={enabled}
          aria-label="Ventana sin bordes"
          disabled={!desktop || !loaded || saving}
          onClick={() => void toggle()}
          className={`relative mt-0.5 h-[31px] w-[51px] shrink-0 rounded-full transition-colors duration-200 disabled:opacity-40 ${
            enabled ? "bg-emerald-400" : "bg-ink-800"
          }`}
        >
          <span
            aria-hidden="true"
            className={`absolute top-[2px] h-[27px] w-[27px] rounded-full bg-white shadow transition-transform duration-200 ease-smooth ${
              enabled ? "translate-x-[22px]" : "translate-x-[2px]"
            }`}
          />
        </button>
      </div>

      <label className="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-white/5 pt-3">
        <span className="min-w-0">
          <span className="block text-[13px] text-slate-300">Tamaño de ventana</span>
          <span className="block text-[11px] text-slate-500">
            Resolución de entrada antes de escalar.
          </span>
        </span>

        <select
          className="input w-auto"
          value={windowSize}
          disabled={!desktop || !loaded || savingSize}
          onChange={(event) => void changeSize(event.target.value as WindowSize)}
        >
          {WINDOW_SIZES.map((size) => (
            <option key={size.id} value={size.id}>
              {size.label}
            </option>
          ))}
        </select>
      </label>

      <p className="mt-3 text-[12px] text-slate-500">
        {error ?? "Se aplica al siguiente episodio que abras."}
      </p>
    </section>
  );
}
