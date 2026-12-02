import { describe, expect, it } from "vitest";

import { fetchAnimeDetail } from "./detail";

describe("servicio de ficha", () => {
  it("devuelve null fuera de Tauri", async () => {
    await expect(fetchAnimeDetail(21)).resolves.toBeNull();
  });
});
