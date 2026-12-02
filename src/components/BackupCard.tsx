import { useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import { exportBackup, importBackup, type BackupSummary } from "../services/backup";

function describeError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

function summaryText(summary: BackupSummary): string {
  return `${summary.settings} ajustes, ${summary.progress} progresos y ${summary.extensions} extensiones`;
}

/** Exportación e importación de copias de seguridad en JSON. */
export function BackupCard() {
  const desktop = isDesktopRuntime();
  const [path, setPath] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  const run = async (kind: "export" | "import") => {
    setBusy(true);
    setError(null);
    setMessage(null);

    try {
      const summary =
        kind === "export" ? await exportBackup(path.trim()) : await importBackup(path.trim());

      setMessage(
        kind === "export"
          ? `Copia guardada con ${summaryText(summary)}.`
          : `Copia fusionada: ${summaryText(summary)}.`,
      );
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

      <label className="flex flex-col gap-1 text-xs text-slate-500">
        Ruta del archivo JSON
        <input
          type="text"
          value={path}
          placeholder="C:\\copias\\kiseki.json"
          className="rounded-lg border border-oled-border bg-oled-raised px-3 py-2 text-sm text-white placeholder:text-slate-600"
          onChange={(event) => setPath(event.target.value)}
        />
      </label>

      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
          disabled={!desktop || busy || path.trim() === ""}
          onClick={() => void run("export")}
        >
          Exportar
        </button>
        <button
          type="button"
          className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
          disabled={!desktop || busy || path.trim() === ""}
          onClick={() => void run("import")}
        >
          Importar
        </button>
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}
      {message ? <p className="text-xs text-slate-500">{message}</p> : null}

      <p className="text-xs text-slate-600">
        {desktop
          ? "Incluye ajustes, progreso y extensiones con su manifiesto. Nunca exporta tokens de AniList ni MyAnimeList; importar fusiona, no borra."
          : "Las copias se gestionan desde la app de escritorio."}
      </p>
    </section>
  );
}
