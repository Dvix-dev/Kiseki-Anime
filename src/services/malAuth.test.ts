import { describe, expect, it } from "vitest";

import {
  connectMal,
  disconnectMal,
  fetchMalStatus,
  fetchMalViewer,
  syncMalProgress,
} from "./malAuth";
import { TRACKING_PROVIDERS } from "./tracking";

describe("servicio de MyAnimeList", () => {
  it("devuelve un estado desconectado fuera de Tauri", async () => {
    await expect(fetchMalStatus()).resolves.toEqual({
      configured: false,
      connected: false,
      expiresAt: null,
    });
    await expect(fetchMalViewer()).resolves.toBeNull();
  });

  it("rechaza las acciones fuera de la app de escritorio", async () => {
    await expect(connectMal()).rejects.toThrow(/app de escritorio/);
    await expect(disconnectMal()).rejects.toThrow(/app de escritorio/);
    await expect(syncMalProgress()).rejects.toThrow(/app de escritorio/);
  });

  it("declara los dos proveedores que la interfaz puede conectar", () => {
    expect(TRACKING_PROVIDERS.map((provider) => provider.id)).toEqual(["anilist", "mal"]);
    expect(TRACKING_PROVIDERS.map((provider) => provider.label)).toEqual([
      "AniList",
      "MyAnimeList",
    ]);
  });
});
