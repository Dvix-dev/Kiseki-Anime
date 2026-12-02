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

/** Pista de subtítulos devuelta por una extensión. */
export interface ExtensionSubtitleTrack {
  url: string;
  language: string;
  format: "ass" | "srt";
}

/** Resultado de búsqueda de una extensión. */
export interface ExtensionSearchItem {
  id: string;
  title: string;
  year?: number;
  coverUrl?: string;
}

/** Episodio listado por una extensión. */
export interface ExtensionEpisode {
  id: string;
  number: number;
  title?: string;
  audioLanguages: string[];
  subtitles: ExtensionSubtitleTrack[];
}

/** Fuente de reproducción resuelta por una extensión. */
export interface ExtensionStreamSource {
  url: string;
  quality: string;
  language: string;
  subtitles: ExtensionSubtitleTrack[];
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

/** Busca títulos dentro de una extensión activa. */
export async function searchExtension(
  extensionId: string,
  query: string,
  language = "es",
): Promise<ExtensionSearchItem[]> {
  if (!isDesktopRuntime()) {
    return [];
  }

  return invoke<ExtensionSearchItem[]>("extension_search", { extensionId, query, language });
}

/** Lista los episodios de un título dentro de una extensión activa. */
export async function fetchExtensionEpisodes(
  extensionId: string,
  animeId: string,
  language = "es",
): Promise<ExtensionEpisode[]> {
  if (!isDesktopRuntime()) {
    return [];
  }

  return invoke<ExtensionEpisode[]>("extension_episodes", { extensionId, animeId, language });
}

/** Resuelve las fuentes de reproducción de un episodio. */
export async function fetchExtensionSources(
  extensionId: string,
  animeId: string,
  episode: number,
  audioLanguage = "es",
  subtitleLanguages: string[] = [],
): Promise<ExtensionStreamSource[]> {
  if (!isDesktopRuntime()) {
    return [];
  }

  return invoke<ExtensionStreamSource[]>("extension_stream_sources", {
    extensionId,
    animeId,
    episode,
    audioLanguage,
    subtitleLanguages,
  });
}
