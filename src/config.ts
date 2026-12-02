/** Metadatos estáticos de la aplicación (sin secretos, aptos para el cliente). */
export const APP_METADATA = {
  name: "Kiseki Anime",
  version: "0.1.0",
  phase: "Fase 1 — Tracking, Catálogo y Sincronización Total",
  engineStatus: "El motor libmpv y la capa de sincronización se incorporan en fases posteriores.",
} as const;

export interface StackLayer {
  title: string;
  value: string;
  detail: string;
}

/** Capas de la arquitectura, en el orden de separación de responsabilidades. */
export const STACK_LAYERS: readonly StackLayer[] = [
  {
    title: "UI / Presentación",
    value: "React + TypeScript + TailwindCSS",
    detail: "Componentes en src/components y páginas en src/pages.",
  },
  {
    title: "Reproductor",
    value: "libmpv + shaders Anime4K",
    detail: "Módulo nativo en src-tauri/src/player.",
  },
  {
    title: "Datos y extensiones",
    value: "SQLite + plugins externos",
    detail: "Persistencia en src-tauri/src/db y motor en src-tauri/src/extensions.",
  },
] as const;

export const ANILIST_ENDPOINT = "https://graphql.anilist.co";
export const MAL_API_BASE_URL = "https://api.myanimelist.net/v2";
