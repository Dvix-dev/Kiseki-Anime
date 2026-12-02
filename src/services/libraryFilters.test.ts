import { describe, expect, it } from "vitest";

import { createAnimeProgress, type MediaStatus } from "../types";
import { countByStatus, filterByStatus, statusFilters } from "./libraryFilters";

function library() {
  const entries: Array<[number, MediaStatus]> = [
    [1, "watching"],
    [2, "watching"],
    [3, "completed"],
    [4, "planning"],
  ];

  return entries.map(([animeId, status]) =>
    createAnimeProgress(animeId, `Anime ${animeId}`, { status }),
  );
}

describe("filtros de la biblioteca", () => {
  it("cuenta los títulos de cada estado", () => {
    expect(countByStatus(library())).toEqual({
      all: 4,
      watching: 2,
      completed: 1,
      paused: 0,
      dropped: 0,
      planning: 1,
    });
  });

  it("filtra por un estado concreto sin cambiar el orden", () => {
    expect(filterByStatus(library(), "watching").map((item) => item.animeId)).toEqual([1, 2]);
  });

  it("devuelve la biblioteca completa con el filtro «todos»", () => {
    expect(filterByStatus(library(), "all")).toHaveLength(4);
  });

  it("solo ofrece estados con títulos, tras «Todos»", () => {
    expect(statusFilters(library()).map(({ status, count }) => [status, count])).toEqual([
      ["all", 4],
      ["watching", 2],
      ["completed", 1],
      ["planning", 1],
    ]);
  });

  it("mantiene «Todos» con una biblioteca vacía", () => {
    expect(statusFilters([])).toEqual([{ status: "all", label: "Todos", count: 0 }]);
  });
});
