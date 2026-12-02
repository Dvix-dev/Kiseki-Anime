import { describe, expect, it } from "vitest";

import { APP_METADATA, STACK_LAYERS } from "../config";
import {
  createAnimeProgress,
  DEFAULT_USER_SETTINGS,
  isAnimeProgress,
  isExtensionManifest,
} from "./index";

describe("configuración base", () => {
  it("expone los metadatos de la aplicación", () => {
    expect(APP_METADATA.name).toBe("Kiseki Anime");
    expect(APP_METADATA.version).toMatch(/^\d+\.\d+\.\d+$/);
    expect(APP_METADATA.phase).toContain("Fase 1");
  });

  it("describe las tres capas de la arquitectura", () => {
    expect(STACK_LAYERS).toHaveLength(3);
    expect(STACK_LAYERS.map((layer) => layer.title)).toEqual([
      "UI / Presentación",
      "Reproductor",
      "Datos y extensiones",
    ]);
  });

  it("parte de unos ajustes por defecto válidos", () => {
    expect(DEFAULT_USER_SETTINGS.theme).toBe("oled");
    expect(DEFAULT_USER_SETTINGS.playbackProfile).toBe("kiseki-ultra");
    expect(DEFAULT_USER_SETTINGS.useExternalPlayerOnMobile).toBe(true);
  });
});

describe("sistema de tipos", () => {
  it("acepta un progreso creado por la fábrica", () => {
    const progress = createAnimeProgress(21, "Frieren");

    expect(progress).toMatchObject({
      animeId: 21,
      title: "Frieren",
      episode: 0,
      positionSeconds: 0,
      totalEpisodes: null,
      status: "watching",
      score: null,
    });
    expect(isAnimeProgress(progress)).toBe(true);
  });

  it("acepta una puntuación de AniList dentro de rango", () => {
    const progress = { ...createAnimeProgress(21, "Frieren"), score: 85 };

    expect(isAnimeProgress(progress)).toBe(true);
    expect(isAnimeProgress({ ...progress, score: 101 })).toBe(false);
    expect(isAnimeProgress({ ...progress, score: 8.5 })).toBe(false);
  });

  it("rechaza progresos con campos inválidos", () => {
    const progress = createAnimeProgress(21, "Frieren");

    expect(isAnimeProgress({ ...progress, animeId: -1 })).toBe(false);
    expect(isAnimeProgress({ ...progress, episode: -3 })).toBe(false);
    expect(isAnimeProgress({ ...progress, status: "viendo" })).toBe(false);
    expect(isAnimeProgress({ ...progress, updatedAt: "ayer" })).toBe(false);
    expect(isAnimeProgress(null)).toBe(false);
    expect(isAnimeProgress("Kiseki")).toBe(false);
  });

  it("valida manifiestos de extensión", () => {
    const manifest = {
      id: "mock-provider",
      name: "Mock Provider",
      version: "1.0.0",
      baseUrl: "https://example.com",
      languages: ["es"],
      capabilities: ["search"],
    };

    expect(isExtensionManifest(manifest)).toBe(true);
    expect(isExtensionManifest({ ...manifest, id: "Mock Provider" })).toBe(false);
    expect(isExtensionManifest({ ...manifest, version: "1.0" })).toBe(false);
    expect(isExtensionManifest({ ...manifest, baseUrl: "ftp://example.com" })).toBe(false);
  });
});
