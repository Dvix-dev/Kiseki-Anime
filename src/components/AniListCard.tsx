import { useCallback, useEffect, useState } from "react";

import {
  connectAniList,
  disconnectAniList,
  fetchAniListViewer,
  fetchAniListStatus,
  isDesktopRuntime,
  syncAniListProgress,
  type AniListStatus,
  type AniListViewer,
} from "../services/auth";

function describeStatus(status: AniListStatus | null, desktop: boolean): string {
  if (!desktop) {
    return "La conexión se gestiona desde la app de escritorio.";
  }

  if (!status) {
    return "Comprobando conexión…";
  }

  if (!status.configured) {
    return "Falta configurar ANILIST_CLIENT_ID y ANILIST_CLIENT_SECRET en el archivo .env.";
  }

  return status.connected ? "Sesión iniciada." : "Todavía no has conectado tu cuenta.";
}

/** Tarjeta de conexión con AniList (OAuth2). */
export function AniListCard() {
  const desktop = isDesktopRuntime();
  const [status, setStatus] = useState<AniListStatus | null>(null);
  const [viewer, setViewer] = useState<AniListViewer | null>(null);
  const [busy, setBusy] = useState(false);
  const [syncing, setSyncing] = useState(false);
  const [syncMessage, setSyncMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    fetchAniListStatus()
      .then((value) => {
        if (active) {
          setStatus(value);
        }
      })
      .catch((cause: unknown) => {
        if (active) {
          setError(cause instanceof Error ? cause.message : String(cause));
        }
      });

    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    let active = true;

    if (!status?.connected) {
      setViewer(null);
      return () => {
        active = false;
      };
    }

    fetchAniListViewer()
      .then((account) => {
        if (active) {
          setViewer(account);
        }
      })
      .catch((cause: unknown) => {
        if (active) {
          setError(cause instanceof Error ? cause.message : String(cause));
        }
      });

    return () => {
      active = false;
    };
  }, [status?.connected]);

  const run = useCallback(async (action: () => Promise<AniListStatus>) => {
    setBusy(true);
    setError(null);

    try {
      setStatus(await action());
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setBusy(false);
    }
  }, []);

  const handleSync = useCallback(async () => {
    setSyncing(true);
    setError(null);
    setSyncMessage(null);

    try {
      const outcome = await syncAniListProgress();
      setSyncMessage(
        outcome.lastError
          ? `Sincronizados ${outcome.synced}. Quedan ${outcome.pending}: ${outcome.lastError}`
          : `Sincronizados ${outcome.synced}. Quedan ${outcome.pending} pendientes.`,
      );
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setSyncing(false);
    }
  }, []);

  const canAct = desktop && status?.configured === true && !busy;

  return (
    <section className="card space-y-3">
      <div className="flex items-center justify-between gap-4">
        <div className="flex items-center gap-3">
          {viewer?.avatarUrl ? (
            <img
              src={viewer.avatarUrl}
              alt={`Avatar de ${viewer.name}`}
              className="h-9 w-9 rounded-full border border-oled-border"
            />
          ) : null}
          <div>
            <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
              AniList
            </h2>
            <p className="mt-1 text-sm text-slate-300">
              {viewer ? `Conectado como ${viewer.name}` : describeStatus(status, desktop)}
            </p>
          </div>
        </div>
        <span className={status?.connected ? "badge text-emerald-300" : "badge"}>
          {status?.connected ? "Conectado" : "Sin conectar"}
        </span>
      </div>

      {error ? <p className="text-xs text-rose-400">{error}</p> : null}
      {syncMessage ? <p className="text-xs text-slate-500">{syncMessage}</p> : null}

      <div className="flex gap-3">
        <button
          type="button"
          className="rounded-lg bg-kiseki-600 px-4 py-2 text-sm font-medium text-white disabled:cursor-not-allowed disabled:opacity-40"
          disabled={!canAct}
          onClick={() => void run(connectAniList)}
        >
          {busy ? "Esperando autorización…" : "Conectar AniList"}
        </button>

        {status?.connected ? (
          <button
            type="button"
            className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
            disabled={!desktop || busy}
            onClick={() => void run(disconnectAniList)}
          >
            Desconectar
          </button>
        ) : null}

        {status?.connected ? (
          <button
            type="button"
            className="rounded-lg border border-kiseki-600 px-4 py-2 text-sm text-kiseki-300 disabled:opacity-40"
            disabled={!desktop || syncing}
            onClick={() => void handleSync()}
          >
            {syncing ? "Sincronizando…" : "Sincronizar progreso"}
          </button>
        ) : null}
      </div>
    </section>
  );
}
