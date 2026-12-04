import { describe, expect, it } from "vitest";

import {
  DEMO_VIDEO_URL,
  detectPlayers,
  fetchExternalPlayerPath,
  isAndroidRuntime,
  launchAndroidPlayer,
  launchExternalPlayer,
  saveExternalPlayerPath,
} from "./externalPlayer";

describe("reproductor externo", () => {
  it("no tiene ruta configurada fuera de Tauri", async () => {
    await expect(fetchExternalPlayerPath()).resolves.toBeNull();
  });

  it("no detecta reproductores fuera de la app de escritorio", async () => {
    await expect(detectPlayers()).resolves.toEqual([]);
  });

  it("rechaza guardar y lanzar fuera de la app de escritorio", async () => {
    await expect(saveExternalPlayerPath("/ruta/mpv")).rejects.toThrow(/app de escritorio/);
    await expect(
      launchExternalPlayer("/ruta/mpv", {
        url: DEMO_VIDEO_URL,
        subtitleUrl: null,
        title: "Big Buck Bunny",
        startSeconds: 0,
      }),
    ).rejects.toThrow(/app de escritorio/);
  });

  it("no se considera Android fuera de Tauri", () => {
    expect(isAndroidRuntime()).toBe(false);
  });

  it("rechaza el selector de Android fuera de la app móvil", async () => {
    await expect(
      launchAndroidPlayer({
        url: DEMO_VIDEO_URL,
        subtitleUrl: null,
        title: "Big Buck Bunny",
        startSeconds: 0,
      }),
    ).rejects.toThrow(/Android/);
  });

  it("usa un vídeo libre de derechos como demo", () => {
    expect(DEMO_VIDEO_URL.startsWith("https://")).toBe(true);
    expect(DEMO_VIDEO_URL.endsWith(".mp4")).toBe(true);
  });
});
