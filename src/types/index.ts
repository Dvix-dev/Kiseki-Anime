// =============================================================================
// Contratos compartidos de Kiseki Anime.
// Ninguno de estos tipos contiene secretos ni datos de proveedores concretos:
// el núcleo es agnóstico respecto al origen del contenido.
// =============================================================================

/** Estado de visionado soportado por AniList y MyAnimeList. */
export type MediaStatus = "watching" | "completed" | "paused" | "dropped" | "planning";

/** Progreso local de un anime, sincronizable con AniList/MAL. */
export interface AnimeProgress {
  /** ID del anime en el proveedor de tracking. */
  animeId: number;
  title: string;
  /** Último episodio visto (0 = sin empezar). */
  episode: number;
  /** Segundo exacto dentro del episodio actual. */
  positionSeconds: number;
  totalEpisodes: number | null;
  status: MediaStatus;
  /** Puntuación del usuario (0-100), `null` si aún no ha puntuado. */
  score: number | null;
  /** Marca temporal ISO-8601 de la última actualización local. */
  updatedAt: string;
}

/** Preferencias de usuario persistidas en SQLite. */
export interface UserSettings {
  theme: "oled" | "dark" | "system";
  preferredLanguage: string;
  playbackProfile: "standard" | "kiseki-4k" | "kiseki-ultra" | "experimental-ai";
  useExternalPlayerOnMobile: boolean;
}

export const DEFAULT_USER_SETTINGS: UserSettings = {
  theme: "oled",
  preferredLanguage: "es",
  playbackProfile: "kiseki-ultra",
  useExternalPlayerOnMobile: true,
};

/** Capacidades que una extensión externa puede declarar. */
export type ExtensionCapability = "search" | "anime-info" | "episodes" | "stream-sources";

/** Manifiesto que debe exponer toda extensión externa. */
export interface ExtensionManifest {
  id: string;
  name: string;
  version: string;
  description?: string;
  /** Origen declarado por la extensión; el núcleo no aloja contenido. */
  baseUrl: string;
  languages: string[];
  capabilities: ExtensionCapability[];
}

/** Extensión instalada en la aplicación. */
export interface InstalledExtension {
  id: string;
  name: string;
  version: string;
  enabled: boolean;
  installedAt: string;
}

/** Resultado de búsqueda devuelto por una extensión. */
export interface ExtensionSearchResult {
  id: string;
  title: string;
  coverUrl?: string;
  year?: number;
}

/** Pista de subtítulos asociada a una fuente de vídeo. */
export interface SubtitleTrack {
  url: string;
  language: string;
  format: "ass" | "srt";
}

/** Fuente de reproducción resuelta por una extensión externa. */
export interface StreamSource {
  url: string;
  quality: string;
  language: string;
  subtitles: SubtitleTrack[];
}

const MEDIA_STATUSES: readonly MediaStatus[] = [
  "watching",
  "completed",
  "paused",
  "dropped",
  "planning",
];

/** Guard de tipo estricto para datos que llegan de SQLite o de la red. */
export function isAnimeProgress(value: unknown): value is AnimeProgress {
  if (typeof value !== "object" || value === null) {
    return false;
  }

  const candidate = value as Record<string, unknown>;

  return (
    typeof candidate.animeId === "number" &&
    Number.isInteger(candidate.animeId) &&
    candidate.animeId > 0 &&
    typeof candidate.title === "string" &&
    candidate.title.length > 0 &&
    typeof candidate.episode === "number" &&
    candidate.episode >= 0 &&
    typeof candidate.positionSeconds === "number" &&
    candidate.positionSeconds >= 0 &&
    (candidate.totalEpisodes === null ||
      (typeof candidate.totalEpisodes === "number" && candidate.totalEpisodes > 0)) &&
    typeof candidate.status === "string" &&
    MEDIA_STATUSES.includes(candidate.status as MediaStatus) &&
    (candidate.score === null ||
      (typeof candidate.score === "number" &&
        Number.isInteger(candidate.score) &&
        candidate.score >= 0 &&
        candidate.score <= 100)) &&
    typeof candidate.updatedAt === "string" &&
    !Number.isNaN(Date.parse(candidate.updatedAt))
  );
}

/** Guard de tipo estricto para manifiestos de extensiones externas. */
export function isExtensionManifest(value: unknown): value is ExtensionManifest {
  if (typeof value !== "object" || value === null) {
    return false;
  }

  const candidate = value as Record<string, unknown>;

  return (
    typeof candidate.id === "string" &&
    /^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(candidate.id) &&
    typeof candidate.name === "string" &&
    candidate.name.length > 0 &&
    typeof candidate.version === "string" &&
    /^\d+\.\d+\.\d+$/.test(candidate.version) &&
    typeof candidate.baseUrl === "string" &&
    /^https?:\/\//.test(candidate.baseUrl) &&
    Array.isArray(candidate.languages) &&
    Array.isArray(candidate.capabilities)
  );
}

/** Crea un progreso válido aplicando valores por defecto seguros. */
export function createAnimeProgress(
  animeId: number,
  title: string,
  overrides: Partial<Omit<AnimeProgress, "animeId" | "title">> = {},
): AnimeProgress {
  return {
    animeId,
    title,
    episode: 0,
    positionSeconds: 0,
    totalEpisodes: null,
    status: "watching",
    score: null,
    updatedAt: new Date().toISOString(),
    ...overrides,
  };
}
