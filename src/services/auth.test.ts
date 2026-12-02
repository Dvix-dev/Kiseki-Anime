import { describe, expect, it } from "vitest";

import {
  connectAniList,
  disconnectAniList,
  fetchAniListStatus,
  isDesktopRuntime,
  syncAniListProgress,
} from "./auth";

describe("servicio de autenticación", () => {
  it("no se considera runtime de escritorio en el navegador", () => {
    expect(isDesktopRuntime()).toBe(false);
  });

  it("devuelve un estado desconectado fuera de Tauri", async () => {
    await expect(fetchAniListStatus()).resolves.toEqual({
      configured: false,
      connected: false,
      expiresAt: null,
    });
  });

  it("rechaza conectar fuera de la app de escritorio", async () => {
    await expect(connectAniList()).rejects.toThrow(/app de escritorio/);
    await expect(disconnectAniList()).rejects.toThrow(/app de escritorio/);
    await expect(syncAniListProgress()).rejects.toThrow(/app de escritorio/);
  });
});
