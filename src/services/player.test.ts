import { describe, expect, it } from "vitest";

import {
  DEFAULT_QUALITY_PROFILE,
  fetchPlaybackProfile,
  QUALITY_PROFILES,
  savePlaybackProfile,
} from "./player";

describe("perfil de calidad", () => {
  it("devuelve el perfil recomendado fuera de Tauri", async () => {
    await expect(fetchPlaybackProfile()).resolves.toBe(DEFAULT_QUALITY_PROFILE);
  });

  it("rechaza guardar fuera de la app de escritorio", async () => {
    await expect(savePlaybackProfile("standard")).rejects.toThrow(/app de escritorio/);
  });

  it("expone los cuatro perfiles con identificadores únicos", () => {
    expect(QUALITY_PROFILES).toHaveLength(4);
    expect(new Set(QUALITY_PROFILES.map((profile) => profile.id)).size).toBe(4);
    expect(QUALITY_PROFILES.map((profile) => profile.id)).toContain(DEFAULT_QUALITY_PROFILE);
  });
});
