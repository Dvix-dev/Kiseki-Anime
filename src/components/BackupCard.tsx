import { open, save } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  defaultBackupFileName,
  exportBackup,
  fetchAutomaticBackupEnabled,
  importBackup,
  setAutomaticBackupEnabled,
  type BackupSummary,
} from "../services/backup";

const BACKUP_FILTER = { name: "Copia de Kiseki Anime", extensions: ["json"] };

function describeError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

function summaryText(summary: BackupSummary): string {
  return `${summary.settings} ajustes, ${summary.progress} progresos y ${summary.extensions} extensiones`;
}

/** Exportación e importación de copias de seguridad en JSON. */
export function BackupCard() {
  const desktop = isDesktopRuntime();
  const [busy, setBusy] = useState(false);
  const [automatic, setAutomatic] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    if (!desktop) {
      return;
    }

    let active = true;

    fetchAutomaticBackupEnabled()
      .then((enabled) => {
        if (active) {
          setAutomatic(enabled);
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

  const toggleAutomatic = async (enabled: boolean) => {
    setAutomatic(enabled);
    setError(null);
    setMessage(null);

    try {
      setAutomatic(await setAutomaticBackupEnabled(enabled));
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  const runExport = async () => {
    setBusy(true);
    setError(null);
    setMessage(null);

    try {
      const path = await save({
        title: "Guardar copia de seguridad",
        defaultPath: defaultBackupFileName(),
        filters: [BACKUP_FILTER],
      });

      if (path === null) {
        return;
      }

      const summary = await exportBackup(path);

      setMessage(`Copia guardada con ${summaryText(summary)}.`);
    } catch (cause) {
      setError(describeError(cause));
    } finally {
      setBusy(false);
    }
  };

  const runImport = async () => {
    setBusy(true);
    setError(null);
    setMessage(null);

    try {
      const selected = await open({
        title: "Abrir copia de seguridad",
        multiple: false,
        directory: false,
        filters: [BACKUP_FILTER],
      });

      if (typeof selected !== "string") {
        return;
      }

      const summary = await importBackup(selected);

      setMessage(`Copia fusionada: ${summaryText(summary)}.`);
    } catch (cause) {
      setError(describeError(cause));
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="card space-y-4">
      <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
        Copia de seguridad
      </h2>

      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
          disabled={!desktop || busy}
          onClick={() => void runExport()}
        >
          Exportar copia
        </button>
        <button
          type="button"
          className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
          disabled={!desktop || busy}
          onClick={() => void runImport()}
        >
          Importar copia
        </button>
      </div>

      <label className="flex items-start gap-2 text-xs text-slate-400">
        <input
          type="checkbox"
          checked={automatic}
          disabled={!desktop || busy}
          className="mt-0.5 accent-kiseki-500"
          onChange={(event) => void toggleAutomatic(event.target.checked)}
        />
        <span>
          Copia automática diaria en la carpeta de datos de la app; se conservan las 7 últimas.
        </span>
      </label>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}
      {message ? <p className="text-xs text-slate-500">{message}</p> : null}

      <p className="text-xs text-slate-600">
        {desktop
          ? "El archivo se elige con el diálogo del sistema. Incluye ajustes, progreso y extensiones con su manifiesto; nunca exporta tokens de AniList ni MyAnimeList e importar fusiona sin borrar."
          : "Las copias se gestionan desde la app de escritorio."}
      </p>
    </section>
  );
}
