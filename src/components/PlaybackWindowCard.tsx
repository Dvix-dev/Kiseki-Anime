import { useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import { fetchBorderlessWindow, saveBorderlessWindow } from "../services/player";

/** Ajuste del motor: abrir mpv sin decoración de ventana. */
export function PlaybackWindowCard() {
  const desktop = isDesktopRuntime();
  const [enabled, setEnabled] = useState(false);
  const [loaded, setLoaded] = useState(!desktop);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!desktop) {
      return;
    }

    let active = true;

    fetchBorderlessWindow()
      .then((value) => {
        if (active) {
          setEnabled(value);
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

  return (
    <section aria-labelledby="playback-window-title" className="card">
      <div className="flex items-start justify-between gap-4">
        <div className="min-w-0">
          <h2 id="playback-window-title" className="card-title">
            Ventana sin bordes
          </h2>
          <p className="mt-1 text-[13px] leading-relaxed text-slate-400">
            Abre mpv sin barra ni marco. Útil si escalas la imagen con Lossless Scaling o Magpie.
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

      <p className="mt-3 text-[12px] text-slate-500">
        {error ?? "Se aplica al siguiente episodio que abras."}
      </p>
    </section>
  );
}
