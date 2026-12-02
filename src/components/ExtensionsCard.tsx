import { useCallback, useEffect, useState } from "react";

import { isDesktopRuntime } from "../services/auth";
import {
  installExtensionFromFile,
  installExtensionFromUrl,
  listInstalledExtensions,
  removeExtension,
  setExtensionEnabled,
  type InstalledExtensionInfo,
} from "../services/extensions";

function describeError(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/** Gestor de extensiones: instalar desde URL o archivo, activar y eliminar. */
export function ExtensionsCard() {
  const desktop = isDesktopRuntime();
  const [items, setItems] = useState<InstalledExtensionInfo[] | null>(null);
  const [url, setUrl] = useState("");
  const [path, setPath] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      setItems(await listInstalledExtensions());
    } catch (cause) {
      setError(describeError(cause));
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const install = async (kind: "url" | "file") => {
    const value = kind === "url" ? url.trim() : path.trim();

    if (value === "") {
      return;
    }

    setBusy(true);
    setError(null);
    setMessage(null);

    try {
      const installed =
        kind === "url"
          ? await installExtensionFromUrl(value)
          : await installExtensionFromFile(value);

      setMessage(`Extensión «${installed.name}» instalada.`);

      if (kind === "url") {
        setUrl("");
      } else {
        setPath("");
      }

      await load();
    } catch (cause) {
      setError(describeError(cause));
    } finally {
      setBusy(false);
    }
  };

  const toggle = async (item: InstalledExtensionInfo) => {
    setError(null);

    try {
      await setExtensionEnabled(item.id, !item.enabled);
      await load();
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  const remove = async (item: InstalledExtensionInfo) => {
    setError(null);

    try {
      await removeExtension(item.id);
      setMessage(`Extensión «${item.name}» eliminada.`);
      await load();
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  return (
    <section className="card space-y-4">
      <div className="flex items-center justify-between gap-4">
        <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
          Extensiones
        </h2>
        {items !== null && items.length > 0 ? (
          <p className="text-xs text-slate-500">
            {items.length} {items.length === 1 ? "instalada" : "instaladas"}
          </p>
        ) : null}
      </div>

      {!desktop ? (
        <p className="text-sm text-slate-500">
          El gestor de extensiones se ejecuta desde la app de escritorio.
        </p>
      ) : (
        <>
          <div className="grid gap-4 md:grid-cols-2">
            <form
              className="space-y-2"
              onSubmit={(event) => {
                event.preventDefault();
                void install("url");
              }}
            >
              <label className="flex flex-col gap-1 text-xs text-slate-500">
                Manifiesto remoto (URL)
                <input
                  type="url"
                  value={url}
                  placeholder="https://example.com/manifest.json"
                  className="rounded-lg border border-oled-border bg-oled-raised px-3 py-2 text-sm text-white placeholder:text-slate-600"
                  onChange={(event) => setUrl(event.target.value)}
                />
              </label>
              <button
                type="submit"
                className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
                disabled={busy || url.trim() === ""}
              >
                Instalar desde URL
              </button>
            </form>

            <form
              className="space-y-2"
              onSubmit={(event) => {
                event.preventDefault();
                void install("file");
              }}
            >
              <label className="flex flex-col gap-1 text-xs text-slate-500">
                Manifiesto local (ruta)
                <input
                  type="text"
                  value={path}
                  placeholder="C:\\extensiones\\mi-extension\\manifest.json"
                  className="rounded-lg border border-oled-border bg-oled-raised px-3 py-2 text-sm text-white placeholder:text-slate-600"
                  onChange={(event) => setPath(event.target.value)}
                />
              </label>
              <button
                type="submit"
                className="rounded-lg border border-oled-border px-4 py-2 text-sm text-slate-300 disabled:opacity-40"
                disabled={busy || path.trim() === ""}
              >
                Instalar desde archivo
              </button>
            </form>
          </div>

          {error ? <p className="text-xs text-rose-400">{error}</p> : null}
          {message ? <p className="text-xs text-slate-500">{message}</p> : null}

          {items === null ? (
            <p className="text-sm text-slate-500">Cargando extensiones…</p>
          ) : items.length === 0 ? (
            <p className="text-sm text-slate-500">
              No hay extensiones instaladas. El núcleo no incluye ninguna fuente de contenido.
            </p>
          ) : (
            <ul className="divide-y divide-oled-border">
              {items.map((item) => (
                <li
                  key={item.id}
                  className="flex flex-wrap items-center justify-between gap-3 py-3"
                >
                  <div>
                    <p className="text-sm text-white">
                      {item.name} <span className="text-xs text-slate-500">v{item.version}</span>
                    </p>
                    <p className="text-xs text-slate-500">
                      {item.manifestUrl ?? "Manifiesto local"} ·{" "}
                      {item.enabled ? "Activa" : "Desactivada"}
                    </p>
                  </div>
                  <div className="flex gap-2">
                    <button
                      type="button"
                      className="rounded-lg border border-oled-border px-3 py-1 text-xs text-slate-300"
                      onClick={() => void toggle(item)}
                    >
                      {item.enabled ? "Desactivar" : "Activar"}
                    </button>
                    <button
                      type="button"
                      className="rounded-lg border border-rose-500/40 px-3 py-1 text-xs text-rose-300"
                      onClick={() => void remove(item)}
                    >
                      Eliminar
                    </button>
                  </div>
                </li>
              ))}
            </ul>
          )}
        </>
      )}
    </section>
  );
}
