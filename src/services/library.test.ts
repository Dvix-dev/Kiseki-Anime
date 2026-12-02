import { describe, expect, it } from "vitest";

import {
  fetchLocalProgress,
  fetchPendingSyncCount,
  pullAniListLibrary,
  retryAniListSync,
} from "./library";

describe("servicio de biblioteca", () => {
  it("devuelve una lista vacía fuera de Tauri", async () => {
    await expect(fetchLocalProgress()).resolves.toEqual([]);
  });

  it("rechaza la importación fuera de la app de escritorio", async () => {
    await expect(pullAniListLibrary()).rejects.toThrow(/app de escritorio/);
  });

  it("no tiene cambios pendientes fuera de Tauri", async () => {
    await expect(fetchPendingSyncCount()).resolves.toBe(0);
  });

  it("rechaza el reintento de la cola fuera de la app de escritorio", async () => {
    await expect(retryAniListSync()).rejects.toThrow(/app de escritorio/);
  });
});
