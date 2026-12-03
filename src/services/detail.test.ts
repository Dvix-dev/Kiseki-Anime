import { describe, expect, it } from "vitest";

import { createAnimeProgress } from "../types";
import { fetchAnimeDetail, malIdForTracked, type AnimeDetail } from "./detail";

const DETAIL: AnimeDetail = {
  id: 21,
  malId: 52_991,
  title: "Sousou no Frieren",
  description: null,
  coverUrl: null,
  bannerUrl: null,
  episodes: 28,
  duration: 24,
  format: "TV",
  status: "FINISHED",
  seasonYear: 2023,
  averageScore: 87,
  genres: [],
};

describe("servicio de ficha", () => {
  it("devuelve null fuera de Tauri", async () => {
    await expect(fetchAnimeDetail(21)).resolves.toBeNull();
  });

  it("acepta el idMal cuando la ficha corresponde al título vinculado", () => {
    const tracked = createAnimeProgress(21, "sousou no frieren");

    expect(malIdForTracked(DETAIL, tracked)).toBe(52_991);
  });

  it("descarta el idMal de otro anime o de otro título", () => {
    expect(malIdForTracked(DETAIL, createAnimeProgress(22, DETAIL.title))).toBeNull();
    expect(malIdForTracked(DETAIL, createAnimeProgress(21, "Bocchi the Rock!"))).toBeNull();
    expect(malIdForTracked(null, createAnimeProgress(21, DETAIL.title))).toBeNull();
    expect(
      malIdForTracked({ ...DETAIL, malId: null }, createAnimeProgress(21, DETAIL.title)),
    ).toBeNull();
  });
});
