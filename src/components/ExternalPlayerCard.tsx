import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  DEMO_VIDEO_URL,
  fetchExternalPlayerPath,
  launchExternalPlayer,
  saveExternalPlayerPath,
} from "../services/externalPlayer";

function describeError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Configuración y prueba del reproductor externo de escritorio. */
export function ExternalPlayerCard() {
  const desktop = isDesktopRuntime();
  const [path, setPath] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    fetchExternalPlayerPath()
      .then((value) => {
        if (active && value) {
          setPath(value);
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

  const save = async () => {
    setBusy(true);
    setError(null);
    setMessage(null);

    try {
      const stored = await saveExternalPlayerPath(path);
      setPath(stored ?? "");
      setMessage(stored ? "Ruta guardada." : "Ruta eliminada.");
    } catch (cause) {
      setError(describeError(cause));
    } finally {
      setBusy(false);
    }
  };

  const chooseExecutable = async () => {
    setError(null);
    setMessage(null);

    try {
      const selected = await open({
        title: "Elegir reproductor externo",
        multiple: false,
        directory: false,
      });

      if (typeof selected === "string") {
        setPath(selected);
      }
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  const test = async () => {
    setBusy(true);
    setError(null);
    setMessage(null);

    try {
      const pid = await launchExternalPlayer(path.trim(), {
        url: DEMO_VIDEO_URL,
        subtitleUrl: null,
        title: "Big Buck Bunny",
        startSeconds: 0,
      });

      setMessage(`Reproductor lanzado con el vídeo de prueba (PID ${pid}).`);
    } catch (cause) {
      setError(describeError(cause));
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="card space-y-4">
      <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
        Reproductor externo
      </h2>

      <label className="flex flex-col gap-1 text-xs text-slate-500">
        Ruta del ejecutable
        <input
          type="text"
          value={path}
          placeholder="C:\\Program Files\\mpv\\mpv.exe"
          className="rounded-lg border border-oled-border bg-oled-raised px-3 py-2 text-sm text-white placeholder:text-slate-600"
          onChange={(event) => setPath(event.target.value)}
        />
      </label>

      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
          disabled={!desktop || busy}
          onClick={() => void chooseExecutable()}
        >
          Elegir ejecutable…
        </button>
        <button
          type="button"
          className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
          disabled={!desktop || busy}
          onClick={() => void save()}
        >
          Guardar ruta
        </button>
        <button
          type="button"
          className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
          disabled={!desktop || busy || path.trim() === ""}
          onClick={() => void test()}
        >
          Probar con Big Buck Bunny
        </button>
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}
      {message ? <p className="text-xs text-slate-500">{message}</p> : null}

      <p className="text-xs text-slate-600">
        {desktop
          ? "Elige el ejecutable con el diálogo del sistema o escribe su ruta. Se lanzan argumentos de mpv (--start, --sub-file, --force-media-title) y la ruta se guarda en SQLite."
          : "El reproductor externo se configura desde la app de escritorio."}
      </p>
    </section>
  );
}
