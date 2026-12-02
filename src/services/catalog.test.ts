import { describe, expect, it } from "vitest";

import { fetchAiringAnime } from "./catalog";

describe("servicio de catálogo", () => {
  it("devuelve una lista vacía fuera de Tauri", async () => {
    await expect(fetchAiringAnime()).resolves.toEqual([]);
  });
});
