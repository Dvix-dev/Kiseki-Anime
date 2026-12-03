import { useCallback, useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  fetchLocalProgress,
  fetchMalPendingSyncCount,
  fetchPendingSyncCount,
  pullAniListLibrary,
  pullMalLibrary,
  retryAniListSync,
  retryMalSync,
} from "../services/library";
import type { AnimeProgress } from "../types";

type ImportSource = "anilist" | "mal";

const SOURCE_LABELS: Record<ImportSource, string> = {
  anilist: "AniList",
  mal: "MyAnimeList",
};

/** Sincronización: importar la lista del proveedor y vaciar los cambios pendientes. */
export function ContinueWatching() {
  const desktop = isDesktopRuntime();
  const [items, setItems] = useState<AnimeProgress[] | null>(null);
  const [importing, setImporting] = useState<ImportSource | null>(null);
  const [pending, setPending] = useState(0);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      setItems(await fetchLocalProgress());
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    }
  }, []);

  useEffect(() => {
    void load();

    const handleProgressUpdated = () => void load();

    window.addEventListener("kiseki:progress-updated", handleProgressUpdated);

    return () => {
      window.removeEventListener("kiseki:progress-updated", handleProgressUpdated);
    };
  }, [load]);

  const retryPending = useCallback(async () => {
    if (!desktop) {
      return;
    }

    try {
      const [aniList, mal] = await Promise.all([
        fetchPendingSyncCount(),
        fetchMalPendingSyncCount(),
      ]);
      setPending(aniList + mal);

      if (aniList + mal === 0) {
        return;
      }

      let synced = 0;
      let remaining = 0;

      if (aniList > 0) {
        const outcome = await retryAniListSync();
        synced += outcome.synced;
        remaining += outcome.pending;
      }

      if (mal > 0) {
        const outcome = await retryMalSync();
        synced += outcome.synced;
        remaining += outcome.pending;
      }

      setPending(remaining);

      if (synced > 0) {
        setMessage(`Sincronizados ${synced} cambios pendientes.`);
        await load();
      }
    } catch {
      // Un reintento automático fallido no debe tapar el contenido: la cola sigue intacta.
    }
  }, [desktop, load]);

  useEffect(() => {
    if (!desktop) {
      return;
    }

    void retryPending();

    const interval = window.setInterval(() => void retryPending(), 60_000);
    const handleOnline = () => void retryPending();
    window.addEventListener("online", handleOnline);

    return () => {
      window.clearInterval(interval);
      window.removeEventListener("online", handleOnline);
    };
  }, [desktop, retryPending]);

  const importLibrary = useCallback(
    async (source: ImportSource) => {
      setImporting(source);
      setError(null);
      setMessage(null);

      try {
        const outcome = source === "anilist" ? await pullAniListLibrary() : await pullMalLibrary();
        const extra =
          outcome.skipped > 0 ? `; ${outcome.skipped} conservados por cambios locales` : "";
        setMessage(
          `Importados ${outcome.imported} títulos desde ${SOURCE_LABELS[source]}${extra}.`,
        );
        await load();
      } catch (cause) {
        setError(cause instanceof Error ? cause.message : String(cause));
      } finally {
        setImporting(null);
      }
    },
    [load],
  );

  return (
    <section aria-labelledby="sync-title" className="space-y-4">
      <div className="flex flex-wrap items-end justify-between gap-x-8 gap-y-3">
        <div>
          <h2 id="sync-title" className="subhead">
            Sincronización
          </h2>
          <p className="mt-1 text-[12px] text-slate-500">
            Importa tu lista o reintenta los cambios que sigan en cola.
          </p>
        </div>

        <div className="button-row">
          {(["anilist", "mal"] as const).map((source) => (
            <button
              key={source}
              type="button"
              className="btn btn-secondary btn-xs"
              disabled={!desktop || importing !== null}
              onClick={() => void importLibrary(source)}
            >
              {importing === source ? "Importando…" : `Importar de ${SOURCE_LABELS[source]}`}
            </button>
          ))}
        </div>
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}
      {message ? <p className="text-[12px] text-slate-500">{message}</p> : null}

      <div className="flex flex-wrap items-baseline gap-x-6 gap-y-1 text-[12px] text-slate-500">
        <span>
          {items === null
            ? "Cargando progreso…"
            : `${items.length} ${items.length === 1 ? "título" : "títulos"} en local`}
        </span>
        {pending > 0 ? (
          <span className="text-amber-400">
            {pending} {pending === 1 ? "cambio pendiente" : "cambios pendientes"} de enviar
          </span>
        ) : (
          <span>Sin cambios pendientes</span>
        )}
      </div>
    </section>
  );
}
