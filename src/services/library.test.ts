import { describe, expect, it } from "vitest";

import { fetchLocalProgress, pullAniListLibrary } from "./library";

describe("servicio de biblioteca", () => {
  it("devuelve una lista vacía fuera de Tauri", async () => {
    await expect(fetchLocalProgress()).resolves.toEqual([]);
  });

  it("rechaza la importación fuera de la app de escritorio", async () => {
    await expect(pullAniListLibrary()).rejects.toThrow(/app de escritorio/);
  });
});
