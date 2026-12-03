import { useCallback, useEffect, useState } from "react";

import { isDesktopRuntime, type TrackingStatus, type TrackingViewer } from "../services/auth";
import type { TrackingProvider } from "../services/tracking";
import {
  fetchTrackingCredentials,
  saveTrackingCredentials,
  type TrackingCredentials,
} from "../services/trackingCredentials";

const DEVELOPER_URLS: Record<TrackingProvider["id"], string> = {
  anilist: "https://anilist.co/settings/developer",
  mal: "https://myanimelist.net/apiconfig",
};

function describeStatus(status: TrackingStatus | null, desktop: boolean): string {
  if (!desktop) {
    return "La conexión se gestiona desde la app de escritorio.";
  }

  if (!status) {
    return "Comprobando conexión…";
  }

  if (!status.configured) {
    return "Falta configurar el Client ID y el Client Secret en Ajustes.";
  }

  return status.connected ? "Sesión iniciada." : "Todavía no has conectado tu cuenta.";
}

/** Tarjeta de conexión, credenciales OAuth y sincronización con un proveedor. */
export function TrackingCard({ provider }: { provider: TrackingProvider }) {
  const desktop = isDesktopRuntime();
  const [status, setStatus] = useState<TrackingStatus | null>(null);
  const [viewer, setViewer] = useState<TrackingViewer | null>(null);
  const [credentials, setCredentials] = useState<TrackingCredentials | null>(null);
  const [clientId, setClientId] = useState("");
  const [clientSecret, setClientSecret] = useState("");
  const [redirectUri, setRedirectUri] = useState("");
  const [editing, setEditing] = useState(false);
  const [busy, setBusy] = useState(false);
  const [savingCredentials, setSavingCredentials] = useState(false);
  const [syncing, setSyncing] = useState(false);
  const [syncMessage, setSyncMessage] = useState<string | null>(null);
  const [credentialsMessage, setCredentialsMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    provider
      .fetchStatus()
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

    fetchTrackingCredentials(provider.id)
      .then((value) => {
        if (active && value) {
          setCredentials(value);
          setClientId(value.clientId);
          setRedirectUri(value.redirectUri);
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
  }, [provider]);

  useEffect(() => {
    let active = true;

    if (!status?.connected) {
      setViewer(null);
      return () => {
        active = false;
      };
    }

    provider
      .fetchViewer()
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
  }, [provider, status?.connected]);

  const run = useCallback(async (action: () => Promise<TrackingStatus>) => {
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
      const outcome = await provider.sync();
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
  }, [provider]);

  const handleSaveCredentials = async () => {
    setSavingCredentials(true);
    setError(null);
    setCredentialsMessage(null);

    try {
      const saved = await saveTrackingCredentials(provider.id, {
        clientId,
        clientSecret,
        redirectUri,
      });

      setCredentials(saved);
      setClientId(saved.clientId);
      setRedirectUri(saved.redirectUri);
      setClientSecret("");
      setCredentialsMessage("Credenciales guardadas.");
      setEditing(false);
      setStatus(await provider.fetchStatus());
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setSavingCredentials(false);
    }
  };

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
              {provider.label}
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

      <div className="flex flex-wrap gap-3">
        <button
          type="button"
          className="rounded-lg bg-kiseki-600 px-4 py-2 text-sm font-medium text-white disabled:cursor-not-allowed disabled:opacity-40"
          disabled={!canAct}
          onClick={() => void run(() => provider.connect())}
        >
          {busy ? "Esperando autorización…" : `Conectar ${provider.label}`}
        </button>

        {status?.connected ? (
          <button
            type="button"
            className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
            disabled={!desktop || busy}
            onClick={() => void run(() => provider.disconnect())}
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

        <button
          type="button"
          className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
          disabled={!desktop || savingCredentials}
          onClick={() => setEditing((current) => !current)}
        >
          {editing ? "Ocultar credenciales" : "Configurar credenciales"}
        </button>
      </div>

      {editing ? (
        <div className="space-y-3 rounded-lg border border-oled-border bg-oled-black/40 p-3">
          <p className="text-xs text-slate-500">
            Crea la aplicación en{" "}
            <span className="text-slate-300">{DEVELOPER_URLS[provider.id]}</span> y registra
            exactamente la redirect URI de abajo. El secreto se guarda solo en la base local y no se
            incluye en las copias de seguridad.
          </p>

          <label className="flex flex-col gap-1 text-xs text-slate-500">
            Client ID
            <input
              type="text"
              value={clientId}
              placeholder="Client ID de la aplicación"
              className="rounded-lg border border-oled-border bg-oled-raised px-3 py-2 text-sm text-white placeholder:text-slate-600"
              onChange={(event) => setClientId(event.target.value)}
            />
          </label>

          <label className="flex flex-col gap-1 text-xs text-slate-500">
            Client Secret
            <input
              type="password"
              value={clientSecret}
              placeholder={credentials?.hasSecret ? "Guardado · déjalo vacío para conservarlo" : ""}
              className="rounded-lg border border-oled-border bg-oled-raised px-3 py-2 text-sm text-white placeholder:text-slate-600"
              onChange={(event) => setClientSecret(event.target.value)}
            />
          </label>

          <label className="flex flex-col gap-1 text-xs text-slate-500">
            Redirect URI
            <input
              type="text"
              value={redirectUri}
              className="rounded-lg border border-oled-border bg-oled-raised px-3 py-2 text-sm text-white placeholder:text-slate-600"
              onChange={(event) => setRedirectUri(event.target.value)}
            />
          </label>

          <button
            type="button"
            className="rounded-lg bg-kiseki-600 px-4 py-2 text-sm font-medium text-white disabled:cursor-not-allowed disabled:opacity-40"
            disabled={!desktop || savingCredentials}
            onClick={() => void handleSaveCredentials()}
          >
            {savingCredentials ? "Guardando…" : "Guardar credenciales"}
          </button>

          {credentialsMessage ? (
            <p className="text-xs text-emerald-400">{credentialsMessage}</p>
          ) : null}
        </div>
      ) : null}
    </section>
  );
}
