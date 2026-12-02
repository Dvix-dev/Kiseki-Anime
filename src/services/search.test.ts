import { describe, expect, it } from "vitest";

import {
  EMPTY_SEARCH_FILTERS,
  SEARCH_FORMATS,
  SEARCH_GENRES,
  SEARCH_STATUSES,
  searchAnime,
} from "./search";

describe("servicio de búsqueda", () => {
  it("devuelve una lista vacía fuera de Tauri", async () => {
    await expect(searchAnime(EMPTY_SEARCH_FILTERS)).resolves.toEqual([]);
  });

  it("expone opciones de filtro con valores únicos", () => {
    for (const options of [SEARCH_GENRES, SEARCH_FORMATS, SEARCH_STATUSES]) {
      expect(options.length).toBeGreaterThan(0);
      expect(new Set(options.map((option) => option.value)).size).toBe(options.length);
    }
  });
});
