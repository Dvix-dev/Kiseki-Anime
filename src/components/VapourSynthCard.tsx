import { useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import { fetchVapourSynthScript, saveVapourSynthScript } from "../services/player";

function describeError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Script de VapourSynth opcional para el perfil Experimental (IA). */
export function VapourSynthCard() {
  const desktop = isDesktopRuntime();
  const [script, setScript] = useState("");
  const [saved, setSaved] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    if (!desktop) {
      return;
    }

    let active = true;

    fetchVapourSynthScript()
      .then((value) => {
        if (active) {
          setSaved(value);
          setScript(value ?? "");
        }
      })
      .catch(() => {
        if (active) {
          setError("No se pudo leer el script guardado");
        }
      });

    return () => {
      active = false;
    };
  }, [desktop]);

  const save = async (path: string) => {
    setSaving(true);
    setError(null);
    setMessage(null);

    try {
      const stored = await saveVapourSynthScript(path);
      setSaved(stored);
      setScript(stored ?? "");
      setMessage(stored === null ? "Script eliminado." : "Script guardado.");
    } catch (cause) {
      setError(describeError(cause));
    } finally {
      setSaving(false);
    }
  };

  return (
    <section aria-labelledby="vapoursynth-title" className="card space-y-3">
      <div>
        <h2 id="vapoursynth-title" className="card-title">
          Filtro VapourSynth
        </h2>
        <p className="mt-1 text-[13px] leading-relaxed text-slate-400">
          Aplica un script <span className="font-mono text-[12px]">.vpy</span> (RIFE u otros) con el
          perfil Experimental. Requiere un mpv compilado con VapourSynth y el script en tu equipo.
        </p>
      </div>

      <label className="flex flex-col gap-1">
        <span className="field-label">Ruta del script</span>
        <input
          type="text"
          className="input"
          value={script}
          disabled={!desktop || saving}
          placeholder="C:/filtros/rife.vpy"
          spellCheck={false}
          onChange={(event) => setScript(event.target.value)}
        />
      </label>

      <div className="button-row">
        <button
          type="button"
          className="btn btn-primary"
          disabled={!desktop || saving || script.trim() === (saved ?? "")}
          onClick={() => void save(script.trim())}
        >
          {saving ? "Guardando…" : "Guardar"}
        </button>

        {saved !== null ? (
          <button
            type="button"
            className="btn btn-secondary"
            disabled={saving}
            onClick={() => void save("")}
          >
            Quitar
          </button>
        ) : null}
      </div>

      {error ? <p className="text-[12px] text-rose-400">{error}</p> : null}
      {message ? <p className="text-[12px] text-slate-500">{message}</p> : null}

      <p className="text-[12px] text-slate-500">
        {desktop
          ? "Solo se aplica al perfil Experimental (IA); sin script válido se usa el escalado nativo."
          : "El script se configura desde la app de escritorio."}
      </p>
    </section>
  );
}
