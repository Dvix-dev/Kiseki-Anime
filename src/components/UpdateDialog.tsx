import { useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  checkForUpdates,
  fetchUpdatePreferences,
  markReleaseSeen,
  openReleasePage,
  openUpdateSettings,
  shouldShowReleaseNotes,
  type UpdateInfo,
} from "../services/updates";

function describeError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/**
 * Comprueba si hay una versión nueva al arrancar y, si el usuario lo permite,
 * muestra una sola vez las novedades de cada versión.
 */
export function UpdateDialog() {
  const [info, setInfo] = useState<UpdateInfo | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!isDesktopRuntime()) {
      return;
    }

    let active = true;

    fetchUpdatePreferences()
      .then(async (preferences) => {
        if (!active || !preferences.checkUpdates) {
          return;
        }

        const update = await checkForUpdates();

        if (!active || update === null) {
          return;
        }

        if (shouldShowReleaseNotes(update, preferences)) {
          setInfo(update);
        }
      })
      .catch(() => undefined);

    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    if (info === null) {
      return;
    }

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        void markReleaseSeen(info.latestVersion).catch(() => undefined);
        setInfo(null);
      }
    };

    window.addEventListener("keydown", onKeyDown);

    return () => window.removeEventListener("keydown", onKeyDown);
  }, [info]);

  const remember = () => {
    if (info !== null) {
      void markReleaseSeen(info.latestVersion).catch(() => undefined);
    }
  };

  const close = () => {
    remember();
    setInfo(null);
  };

  const goToSettings = () => {
    remember();
    setInfo(null);
    openUpdateSettings();
  };

  if (info === null) {
    return null;
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4"
      role="presentation"
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby="update-dialog-title"
        className="max-h-[85vh] w-full max-w-lg overflow-y-auto rounded-2xl border border-oled-border bg-oled-surface p-5 shadow-2xl"
      >
        <p className="text-xs font-semibold uppercase tracking-widest text-kiseki-300">
          Nueva versión {info.latestVersion}
        </p>
        <h2 id="update-dialog-title" className="mt-1 text-lg font-semibold text-white">
          Novedades de Kiseki Anime
        </h2>
        <p className="mt-1 text-xs text-slate-500">
          Tienes la {info.currentVersion}. Esto es lo que cambia:
        </p>

        <div className="mt-3 max-h-64 overflow-y-auto whitespace-pre-wrap rounded-lg border border-oled-border bg-oled-black/60 p-3 text-sm text-slate-300">
          {info.releaseNotes}
        </div>

        <div className="mt-4 flex flex-wrap gap-2">
          <button
            type="button"
            className="rounded-lg border border-kiseki-500 bg-kiseki-500/20 px-4 py-2 text-sm font-medium text-white"
            onClick={() => {
              remember();
              void openReleasePage().catch((cause: unknown) => setError(describeError(cause)));
            }}
          >
            Ver en GitHub
          </button>
          <button
            type="button"
            className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300"
            onClick={close}
          >
            Cerrar
          </button>
        </div>

        {error ? <p className="mt-2 text-xs text-rose-400">{error}</p> : null}

        <button
          type="button"
          className="mt-4 block w-full rounded-lg border border-kiseki-500/40 bg-kiseki-500/10 p-3 text-left text-xs text-slate-300 transition-colors hover:bg-kiseki-500/20"
          onClick={goToSettings}
        >
          Puedes desactivar la comprobación de actualizaciones y estos avisos desde{" "}
          <span className="font-semibold text-kiseki-300 underline underline-offset-2">
            Ajustes
          </span>
          .
        </button>
      </div>
    </div>
  );
}
