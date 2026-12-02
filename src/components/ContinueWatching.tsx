import { useCallback, useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  fetchLocalProgress,
  fetchPendingSyncCount,
  pullAniListLibrary,
  retryAniListSync,
} from "../services/library";
import type { AnimeProgress } from "../types";

const STATUS_LABELS: Record<AnimeProgress["status"], string> = {
  watching: "Viendo",
  completed: "Terminado",
  paused: "En pausa",
  dropped: "Abandonado",
  planning: "Pendiente",
};

function progressLabel(item: AnimeProgress): string {
  const progress = `Episodio ${item.episode} / ${item.totalEpisodes ?? "?"}`;

  return item.score === null ? progress : `${progress} · ★ ${item.score}`;
}

/** Lista "Seguir viendo" con el progreso local e importación desde AniList. */
export function ContinueWatching() {
  const desktop = isDesktopRuntime();
  const [items, setItems] = useState<AnimeProgress[] | null>(null);
  const [busy, setBusy] = useState(false);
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
  }, [load]);

  const retryPending = useCallback(async () => {
    if (!desktop) {
      return;
    }

    try {
      const count = await fetchPendingSyncCount();
      setPending(count);

      if (count === 0) {
        return;
      }

      const outcome = await retryAniListSync();
      setPending(outcome.pending);

      if (outcome.synced > 0) {
        setMessage(`Sincronizados ${outcome.synced} cambios pendientes.`);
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

  const importLibrary = useCallback(async () => {
    setBusy(true);
    setError(null);
    setMessage(null);

    try {
      const outcome = await pullAniListLibrary();
      const extra =
        outcome.skipped > 0 ? `; ${outcome.skipped} conservados por cambios locales` : "";
      setMessage(`Importados ${outcome.imported} títulos${extra}.`);
      await load();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setBusy(false);
    }
  }, [load]);

  return (
    <section className="card space-y-4">
      <div className="flex items-center justify-between gap-4">
        <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
          Seguir viendo
        </h2>
        <button
          type="button"
          className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
          disabled={!desktop || busy}
          onClick={() => void importLibrary()}
        >
          {busy ? "Importando…" : "Importar de AniList"}
        </button>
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
          Todavía no hay títulos. Conecta tu cuenta de AniList e importa tu lista.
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
