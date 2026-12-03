import { describe, expect, it } from "vitest";

import {
  DEMO_VIDEO_URL,
  detectPlayers,
  fetchExternalPlayerPath,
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

  it("usa un vídeo libre de derechos como demo", () => {
    expect(DEMO_VIDEO_URL.startsWith("https://")).toBe(true);
    expect(DEMO_VIDEO_URL.endsWith(".mp4")).toBe(true);
  });
});
