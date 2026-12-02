import {
  connectAniList,
  disconnectAniList,
  fetchAniListViewer,
  fetchAniListStatus,
  syncAniListProgress,
  type SyncOutcome,
  type TrackingStatus,
  type TrackingViewer,
} from "./auth";
import {
  connectMal,
  disconnectMal,
  fetchMalStatus,
  fetchMalViewer,
  syncMalProgress,
} from "./malAuth";

/** Proveedor de tracking que la interfaz puede conectar y sincronizar. */
export interface TrackingProvider {
  id: "anilist" | "mal";
  label: string;
  /** Variables de entorno que el usuario debe rellenar en `.env`. */
  configHint: string;
  fetchStatus(): Promise<TrackingStatus>;
  fetchViewer(): Promise<TrackingViewer | null>;
  connect(): Promise<TrackingStatus>;
  disconnect(): Promise<TrackingStatus>;
  sync(): Promise<SyncOutcome>;
}

export const ANILIST_PROVIDER: TrackingProvider = {
  id: "anilist",
  label: "AniList",
  configHint: "ANILIST_CLIENT_ID, ANILIST_CLIENT_SECRET y ANILIST_REDIRECT_URI",
  fetchStatus: fetchAniListStatus,
  fetchViewer: fetchAniListViewer,
  connect: connectAniList,
  disconnect: disconnectAniList,
  sync: syncAniListProgress,
};

export const MAL_PROVIDER: TrackingProvider = {
  id: "mal",
  label: "MyAnimeList",
  configHint: "MAL_CLIENT_ID, MAL_CLIENT_SECRET y MAL_REDIRECT_URI",
  fetchStatus: fetchMalStatus,
  fetchViewer: fetchMalViewer,
  connect: connectMal,
  disconnect: disconnectMal,
  sync: syncMalProgress,
};

/** Proveedores mostrados en la pantalla de inicio, en orden. */
export const TRACKING_PROVIDERS: readonly TrackingProvider[] = [ANILIST_PROVIDER, MAL_PROVIDER];
