import { describe, expect, it } from "vitest";

import {
  DEFAULT_QUALITY_PROFILE,
  fetchBorderlessWindow,
  fetchPlaybackProfile,
  fetchVapourSynthScript,
  QUALITY_PROFILES,
  saveBorderlessWindow,
  savePlaybackProfile,
  saveVapourSynthScript,
} from "./player";

describe("perfil de calidad", () => {
  it("devuelve el perfil recomendado fuera de Tauri", async () => {
    await expect(fetchPlaybackProfile()).resolves.toBe(DEFAULT_QUALITY_PROFILE);
  });

  it("rechaza guardar fuera de la app de escritorio", async () => {
    await expect(savePlaybackProfile("standard")).rejects.toThrow(/app de escritorio/);
    await expect(saveBorderlessWindow(true)).rejects.toThrow(/app de escritorio/);
    await expect(saveVapourSynthScript("C:/rife.vpy")).rejects.toThrow(/app de escritorio/);
  });

  it("parte con la ventana con bordes fuera de Tauri", async () => {
    await expect(fetchBorderlessWindow()).resolves.toBe(false);
  });

  it("no anuncia un script de VapourSynth fuera de Tauri", async () => {
    await expect(fetchVapourSynthScript()).resolves.toBeNull();
  });

  it("expone los cuatro perfiles con identificadores únicos", () => {
    expect(QUALITY_PROFILES).toHaveLength(4);
    expect(new Set(QUALITY_PROFILES.map((profile) => profile.id)).size).toBe(4);
    expect(QUALITY_PROFILES.map((profile) => profile.id)).toContain(DEFAULT_QUALITY_PROFILE);
  });
});
