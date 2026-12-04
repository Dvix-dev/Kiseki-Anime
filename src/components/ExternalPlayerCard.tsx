import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  DEMO_VIDEO_URL,
  detectPlayers,
  fetchExternalPlayerPath,
  isAndroidRuntime,
  launchAndroidPlayer,
  launchExternalPlayer,
  saveExternalPlayerPath,
  type InstalledPlayer,
} from "../services/externalPlayer";

function describeError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Configuración y prueba del reproductor externo de escritorio. */
export function ExternalPlayerCard() {
  const desktop = isDesktopRuntime();
  const android = isAndroidRuntime();
  const [path, setPath] = useState("");
  const [players, setPlayers] = useState<InstalledPlayer[]>([]);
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

    detectPlayers()
      .then((value) => {
        if (active) {
          setPlayers(value);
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

  const refreshPlayers = async () => {
    setError(null);
    setMessage(null);

    try {
      setPlayers(await detectPlayers());
    } catch (cause) {
      setError(describeError(cause));
    }
  };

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
      if (android) {
        await launchAndroidPlayer({
          url: DEMO_VIDEO_URL,
          subtitleUrl: null,
          title: "Big Buck Bunny",
          startSeconds: 0,
        });

        setMessage("Selector de reproductores abierto con el vídeo de prueba.");
        return;
      }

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
      <h2 className="card-title">Reproductor externo</h2>

      <div className="space-y-2">
        <p className="field-label">Reproductor detectado</p>
        <div className="flex flex-wrap gap-2">
          {players.map((player) => (
            <button
              key={player.path}
              type="button"
              aria-pressed={path === player.path}
              disabled={!desktop || busy}
              className={`rounded-full border px-3 py-1 text-xs font-medium disabled:opacity-40 ${
                path === player.path
                  ? "border-kiseki-500 bg-kiseki-500/20 text-white"
                  : "border-oled-border text-slate-400"
              }`}
              onClick={() => setPath(player.path)}
            >
              {player.name}
            </button>
          ))}
          <button
            type="button"
            className="rounded-full border border-dashed border-oled-border px-3 py-1 text-xs text-slate-400 disabled:opacity-40"
            disabled={!desktop || busy}
            onClick={() => void chooseExecutable()}
          >
            Personalizado…
          </button>
          <button
            type="button"
            className="rounded-full border border-oled-border px-3 py-1 text-xs text-slate-500 disabled:opacity-40"
            disabled={!desktop || busy}
            onClick={() => void refreshPlayers()}
          >
            Buscar de nuevo
          </button>
        </div>
        <p className="text-xs text-slate-600">
          {players.length > 0
            ? "Selecciona un reproductor detectado o elige otro ejecutable."
            : "No se detectó mpv ni mpv.net. Instala uno, colócalo junto al ejecutable de la app o elige la ruta a mano."}
        </p>
      </div>

      <label className="flex flex-col gap-1 text-xs text-slate-500">
        Ruta del ejecutable
        <input
          type="text"
          value={path}
          placeholder="C:\\Program Files\\mpv\\mpv.exe"
          className="input"
          onChange={(event) => setPath(event.target.value)}
        />
      </label>

      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          className="btn btn-secondary"
          disabled={!desktop || busy}
          onClick={() => void save()}
        >
          Guardar ruta
        </button>
        <button
          type="button"
          className="btn btn-secondary"
          disabled={!desktop || busy || (!android && path.trim() === "")}
          onClick={() => void test()}
        >
          Probar con Big Buck Bunny
        </button>
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}
      {message ? <p className="text-xs text-slate-500">{message}</p> : null}

      <p className="text-xs text-slate-600">
        {android
          ? "En Android no se usa una ruta: al abrir una fuente se muestra el selector del sistema con las apps instaladas que acepten vídeo, y el episodio viaja con su título, sus subtítulos y la posición de reanudación."
          : desktop
            ? "Se detecta mpv y mpv.net en el PATH, en sus carpetas de instalación y junto al ejecutable de la app. También puedes elegir cualquier otro binario o escribir su ruta: se lanzan argumentos de mpv (--start, --sub-file, --force-media-title) y la ruta se guarda en SQLite."
            : "El reproductor externo se configura desde la app de escritorio."}
      </p>
    </section>
  );
}
