import { describe, expect, it } from "vitest";

import { createAnimeProgress } from "../types";
import { episodeProgress, libraryStats, resumeTarget } from "./stats";

describe("estadísticas de la biblioteca", () => {
  it("cuenta títulos por estado y episodios vistos", () => {
    const stats = libraryStats([
      createAnimeProgress(1, "Frieren", { episode: 12, status: "watching" }),
      createAnimeProgress(2, "Mushishi", { episode: 26, status: "completed" }),
      createAnimeProgress(3, "Monster", { episode: 74, status: "paused" }),
    ]);

    expect(stats).toEqual({ total: 3, watching: 1, completed: 1, episodes: 112 });
  });

  it("devuelve ceros con la biblioteca vacía", () => {
    expect(libraryStats([])).toEqual({ total: 0, watching: 0, completed: 0, episodes: 0 });
  });

  it("elige el título en curso actualizado más recientemente", () => {
    const older = createAnimeProgress(1, "Antiguo", {
      episode: 3,
      updatedAt: "2026-01-01T10:00:00.000Z",
    });
    const newer = createAnimeProgress(2, "Reciente", {
      episode: 8,
      updatedAt: "2026-02-01T10:00:00.000Z",
    });
    const completed = createAnimeProgress(3, "Terminado", {
      episode: 24,
      status: "completed",
      updatedAt: "2026-03-01T10:00:00.000Z",
    });

    const items = [older, completed, newer];

    expect(resumeTarget(items)).toBe(newer);
    expect(items.map((item) => item.animeId)).toEqual([1, 3, 2]);
  });

  it("no propone títulos sin episodios empezados", () => {
    expect(resumeTarget([createAnimeProgress(1, "Sin empezar")])).toBeNull();
    expect(resumeTarget([])).toBeNull();
  });

  it("calcula el progreso del título entre 0 y 1", () => {
    const item = createAnimeProgress(1, "Frieren", { episode: 12, totalEpisodes: 28 });

    expect(episodeProgress(item)).toBeCloseTo(12 / 28);
    expect(episodeProgress(createAnimeProgress(2, "Sin total", { episode: 4 }))).toBe(0);
    expect(
      episodeProgress(createAnimeProgress(3, "Pasado", { episode: 40, totalEpisodes: 12 })),
    ).toBe(1);
  });
});
