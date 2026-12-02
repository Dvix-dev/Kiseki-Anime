import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";

/** Extensión registrada en la base de datos local. */
export interface InstalledExtensionInfo {
  id: string;
  name: string;
  version: string;
  /** URL del manifiesto; `null` si se instaló desde un archivo local. */
  manifestUrl: string | null;
  enabled: boolean;
  installedAt: string;
}

/** Lista las extensiones instaladas; fuera de Tauri no hay registro local. */
export async function listInstalledExtensions(): Promise<InstalledExtensionInfo[]> {
  if (!isDesktopRuntime()) {
    return [];
  }

  return invoke<InstalledExtensionInfo[]>("extensions_list");
}

function requireDesktop(): void {
  if (!isDesktopRuntime()) {
    throw new Error("La gestión de extensiones requiere la app de escritorio");
  }
}

/** Instala o actualiza una extensión desde su manifiesto remoto. */
export async function installExtensionFromUrl(url: string): Promise<InstalledExtensionInfo> {
  requireDesktop();

  return invoke<InstalledExtensionInfo>("extension_install_url", { url });
}

/** Instala o actualiza una extensión desde un manifiesto local. */
export async function installExtensionFromFile(path: string): Promise<InstalledExtensionInfo> {
  requireDesktop();

  return invoke<InstalledExtensionInfo>("extension_install_file", { path });
}

/** Activa o desactiva una extensión instalada. */
export async function setExtensionEnabled(id: string, enabled: boolean): Promise<boolean> {
  requireDesktop();

  return invoke<boolean>("extension_set_enabled", { id, enabled });
}

/** Elimina una extensión instalada. */
export async function removeExtension(id: string): Promise<boolean> {
  requireDesktop();

  return invoke<boolean>("extension_remove", { id });
}
