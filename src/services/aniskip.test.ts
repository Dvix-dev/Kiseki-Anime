import { describe, expect, it } from "vitest";

import { fetchSkipTimes } from "./aniskip";

describe("servicio de AniSkip", () => {
  it("devuelve una lista vacía fuera de Tauri", async () => {
    await expect(fetchSkipTimes(21, 3, 1440)).resolves.toEqual([]);
  });
});
