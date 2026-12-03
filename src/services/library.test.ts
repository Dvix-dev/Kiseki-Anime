import { describe, expect, it } from "vitest";

import {
  fetchLocalProgress,
  fetchMalPendingSyncCount,
  fetchPendingSyncCount,
  pullAniListLibrary,
  pullMalLibrary,
  recordWatchedEpisode,
  retryAniListSync,
  retryMalSync,
} from "./library";

describe("servicio de biblioteca", () => {
  it("devuelve una lista vacía fuera de Tauri", async () => {
    await expect(fetchLocalProgress()).resolves.toEqual([]);
  });

  it("rechaza la importación fuera de la app de escritorio", async () => {
    await expect(pullAniListLibrary()).rejects.toThrow(/app de escritorio/);
  });

  it("rechaza marcar episodios fuera de la app de escritorio", async () => {
    await expect(recordWatchedEpisode(21, "Frieren", 3, 28)).rejects.toThrow(/app de escritorio/);
  });

  it("no tiene cambios pendientes fuera de Tauri", async () => {
    await expect(fetchPendingSyncCount()).resolves.toBe(0);
  });

  it("rechaza el reintento de la cola fuera de la app de escritorio", async () => {
    await expect(retryAniListSync()).rejects.toThrow(/app de escritorio/);
  });

  it("no tiene cambios pendientes de MAL fuera de Tauri", async () => {
    await expect(fetchMalPendingSyncCount()).resolves.toBe(0);
  });

  it("rechaza el reintento y la importación de MAL fuera de la app de escritorio", async () => {
    await expect(retryMalSync()).rejects.toThrow(/app de escritorio/);
    await expect(pullMalLibrary()).rejects.toThrow(/app de escritorio/);
  });
});
