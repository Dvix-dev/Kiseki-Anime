import { useEffect, useRef, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  checkForUpdates,
  consumeUpdateHighlight,
  fetchUpdatePreferences,
  saveUpdatePreferences,
  UPDATE_HIGHLIGHT_EVENT,
  type UpdatePreferences,
} from "../services/updates";

/** Duración del resaltado al llegar desde el aviso de novedades. */
const HIGHLIGHT_MS = 1_500;

function describeError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Ajustes de comprobación de actualizaciones y aviso de novedades. */
export function UpdateCard() {
  const desktop = isDesktopRuntime();
  const [preferences, setPreferences] = useState<UpdatePreferences | null>(null);
  const [highlighted, setHighlighted] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const highlightTimer = useRef<number | null>(null);

  useEffect(() => {
    if (!desktop) {
      return;
    }

    let active = true;

    fetchUpdatePreferences()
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
  }, [desktop]);

  useEffect(() => {
    const highlight = () => {
      consumeUpdateHighlight();
      setHighlighted(true);
      document
        .getElementById("actualizaciones")
        ?.scrollIntoView({ behavior: "smooth", block: "center" });

      if (highlightTimer.current !== null) {
        window.clearTimeout(highlightTimer.current);
      }

      highlightTimer.current = window.setTimeout(() => setHighlighted(false), HIGHLIGHT_MS);
    };

    window.addEventListener(UPDATE_HIGHLIGHT_EVENT, highlight);

    if (consumeUpdateHighlight()) {
      highlight();
    }

    return () => {
      window.removeEventListener(UPDATE_HIGHLIGHT_EVENT, highlight);

      if (highlightTimer.current !== null) {
        window.clearTimeout(highlightTimer.current);
      }
    };
  }, []);

  const toggle = async (
    change: Partial<Pick<UpdatePreferences, "checkUpdates" | "showReleaseNotes">>,
  ) => {
    if (preferences === null) {
      return;
    }

    setBusy(true);
    setError(null);
    setMessage(null);

    try {
      setPreferences(await saveUpdatePreferences({ ...preferences, ...change }));
    } catch (cause) {
      setError(describeError(cause));
    } finally {
      setBusy(false);
    }
  };

  const checkNow = async () => {
    setBusy(true);
    setError(null);
    setMessage(null);

    try {
      const info = await checkForUpdates();

      if (info === null) {
        setMessage("Aún no hay releases publicadas en GitHub.");
      } else if (info.updateAvailable) {
        setMessage(`Hay una versión nueva: ${info.latestVersion}.`);
      } else {
        setMessage(`Estás al día (${info.currentVersion}).`);
      }
    } catch (cause) {
      setError(describeError(cause));
    } finally {
      setBusy(false);
    }
  };

  return (
    <section
      id="actualizaciones"
      className={`card space-y-4 transition-all duration-300 ${
        highlighted ? "ring-2 ring-kiseki-500 ring-offset-2 ring-offset-oled-black" : ""
      }`}
    >
      <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
        Actualizaciones
      </h2>

      <label className="flex items-start gap-2 text-xs text-slate-400">
        <input
          type="checkbox"
          checked={preferences?.checkUpdates ?? true}
          disabled={!desktop || busy || preferences === null}
          className="mt-0.5 accent-kiseki-500"
          onChange={(event) => void toggle({ checkUpdates: event.target.checked })}
        />
        <span>Buscar actualizaciones en GitHub al abrir la aplicación.</span>
      </label>

      <label className="flex items-start gap-2 text-xs text-slate-400">
        <input
          type="checkbox"
          checked={preferences?.showReleaseNotes ?? true}
          disabled={!desktop || busy || preferences === null}
          className="mt-0.5 accent-kiseki-500"
          onChange={(event) => void toggle({ showReleaseNotes: event.target.checked })}
        />
        <span>Mostrar las novedades de cada versión nueva, una sola vez por versión.</span>
      </label>

      <div className="flex flex-wrap items-center gap-2">
        <button
          type="button"
          className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
          disabled={!desktop || busy}
          onClick={() => void checkNow()}
        >
          Buscar ahora
        </button>
        {message ? <span className="text-xs text-slate-500">{message}</span> : null}
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}

      <p className="text-xs text-slate-600">
        {desktop
          ? "La comprobación consulta las releases públicas de GitHub. Nunca descarga ni ejecuta nada: el aviso enlaza a la release para que decidas cuándo actualizar."
          : "Las actualizaciones se gestionan desde la app de escritorio."}
      </p>
    </section>
  );
}
