import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";

/** Orientación preferida de la pantalla. */
export type OrientationPreference = "auto" | "portrait" | "landscape";

type LockableOrientation = "portrait" | "landscape";

interface OrientationApi {
  lock?: (orientation: LockableOrientation) => Promise<void>;
  unlock?: () => void;
}

/** Opciones de orientación con su etiqueta. */
export const ORIENTATION_OPTIONS = [
  { id: "auto", label: "Automática" },
  { id: "portrait", label: "Vertical" },
  { id: "landscape", label: "Horizontal" },
] as const;

/** Lee la orientación guardada; fuera de Tauri devuelve automática. */
export async function fetchOrientationPreference(): Promise<OrientationPreference> {
  if (!isDesktopRuntime()) {
    return "auto";
  }

  return invoke<OrientationPreference>("orientation_preference");
}

/** Guarda la orientación elegida. */
export async function saveOrientationPreference(
  preference: OrientationPreference,
): Promise<OrientationPreference> {
  if (!isDesktopRuntime()) {
    throw new Error("La orientación requiere la app de escritorio");
  }

  return invoke<OrientationPreference>("set_orientation_preference", { preference });
}

/**
 * Aplica la orientación con la Screen Orientation API.
 * Devuelve `false` cuando el webview no la soporta o la rechaza.
 */
export async function applyOrientation(preference: OrientationPreference): Promise<boolean> {
  if (typeof screen === "undefined" || typeof screen.orientation === "undefined") {
    return false;
  }

  const orientation = screen.orientation as ScreenOrientation & OrientationApi;

  try {
    if (preference === "auto") {
      if (typeof orientation.unlock !== "function") {
        return false;
      }

      orientation.unlock();

      return true;
    }

    if (typeof orientation.lock !== "function") {
      return false;
    }

    await orientation.lock(preference);

    return true;
  } catch {
    return false;
  }
}
