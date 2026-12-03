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
import { STATUS_LABELS } from "../services/libraryFilters";

type ImportSource = "anilist" | "mal";

const SOURCE_LABELS: Record<ImportSource, string> = {
  anilist: "AniList",
  mal: "MyAnimeList",
};

function progressLabel(item: AnimeProgress): string {
  const progress = `Episodio ${item.episode} / ${item.totalEpisodes ?? "?"}`;

  return item.score === null ? progress : `${progress} · ★ ${item.score}`;
}

/** Lista "Seguir viendo" con el progreso local e importación desde los proveedores. */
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
    <section className="card space-y-4">
      <div className="flex items-center justify-between gap-4">
        <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
          Seguir viendo
        </h2>
        <div className="flex flex-wrap gap-2">
          {(["anilist", "mal"] as const).map((source) => (
            <button
              key={source}
              type="button"
              className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
              disabled={!desktop || importing !== null}
              onClick={() => void importLibrary(source)}
            >
              {importing === source
                ? "Importando…"
                : `Importar de ${source === "anilist" ? "AniList" : "MAL"}`}
            </button>
          ))}
        </div>
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}
      {message ? <p className="text-xs text-slate-500">{message}</p> : null}
      {pending > 0 ? (
        <p className="text-xs text-amber-400">
          {pending} {pending === 1 ? "cambio pendiente" : "cambios pendientes"} de sincronizar.
        </p>
      ) : null}

      {items === null ? (
        <p className="text-sm text-slate-500">Cargando biblioteca…</p>
      ) : items.length === 0 ? (
        <p className="text-sm text-slate-500">
          Todavía no hay títulos. Conecta tu cuenta de AniList o MyAnimeList e importa tu lista.
        </p>
      ) : (
        <ul className="divide-y divide-oled-border">
          {items.map((item) => (
            <li key={item.animeId} className="flex items-center justify-between gap-4 py-3">
              <div>
                <p className="text-sm text-white">{item.title}</p>
                <p className="text-xs text-slate-500">{progressLabel(item)}</p>
              </div>
              <span className="badge">{STATUS_LABELS[item.status]}</span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
