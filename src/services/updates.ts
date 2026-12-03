import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";

/** Preferencias de comprobación de actualizaciones. */
export interface UpdatePreferences {
  checkUpdates: boolean;
  showReleaseNotes: boolean;
  seenVersion: string | null;
}

/** Resultado de comprobar la última release de GitHub. */
export interface UpdateInfo {
  currentVersion: string;
  latestVersion: string;
  updateAvailable: boolean;
  releaseNotes: string;
  releaseUrl: string;
  publishedAt: string | null;
}

/** Evento que pide a Ajustes resaltar la tarjeta de actualizaciones. */
export const UPDATE_HIGHLIGHT_EVENT = "kiseki:highlight-updates";

/** Valores por defecto cuando aún no hay nada guardado. */
export const DEFAULT_UPDATE_PREFERENCES: UpdatePreferences = {
  checkUpdates: true,
  showReleaseNotes: true,
  seenVersion: null,
};

/** Preferencias guardadas; fuera de Tauri devuelve las predeterminadas. */
export async function fetchUpdatePreferences(): Promise<UpdatePreferences> {
  if (!isDesktopRuntime()) {
    return DEFAULT_UPDATE_PREFERENCES;
  }

  return invoke<UpdatePreferences>("update_preferences");
}

/** Guarda las dos opciones y devuelve las preferencias normalizadas. */
export async function saveUpdatePreferences(
  preferences: UpdatePreferences,
): Promise<UpdatePreferences> {
  if (!isDesktopRuntime()) {
    throw new Error("Las actualizaciones requieren la app de escritorio");
  }

  return invoke<UpdatePreferences>("set_update_preferences", { preferences });
}

/** Consulta la última release; `null` si no hay conexión o releases. */
export async function checkForUpdates(): Promise<UpdateInfo | null> {
  if (!isDesktopRuntime()) {
    return null;
  }

  return invoke<UpdateInfo | null>("check_for_updates");
}

/** Marca una versión como vista para no repetir el aviso. */
export async function markReleaseSeen(version: string): Promise<void> {
  if (!isDesktopRuntime()) {
    return;
  }

  await invoke("mark_release_seen", { version });
}

/** Abre la última release en el navegador del sistema. */
export async function openReleasePage(): Promise<void> {
  if (!isDesktopRuntime()) {
    return;
  }

  await invoke("open_release_page");
}

/**
 * Indica si hay que enseñar las novedades: solo cuando hay una versión nueva,
 * el aviso está activo y esa versión aún no se ha visto.
 */
export function shouldShowReleaseNotes(info: UpdateInfo, preferences: UpdatePreferences): boolean {
  return (
    info.updateAvailable &&
    preferences.showReleaseNotes &&
    preferences.seenVersion !== info.latestVersion
  );
}

let pendingHighlight = false;

/** Lleva a Ajustes y pide resaltar brevemente la tarjeta de actualizaciones. */
export function openUpdateSettings(): void {
  pendingHighlight = true;
  window.location.hash = "#ajustes";
  window.dispatchEvent(new Event(UPDATE_HIGHLIGHT_EVENT));
}

/**
 * Consume la petición de resaltado pendiente. La tarjeta se monta después de
 * cambiar de página, así que el evento por sí solo llegaría antes de existir.
 */
export function consumeUpdateHighlight(): boolean {
  const pending = pendingHighlight;
  pendingHighlight = false;
  return pending;
}
