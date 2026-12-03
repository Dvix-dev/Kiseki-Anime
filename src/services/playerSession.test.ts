import { describe, expect, it } from "vitest";

import { createAnimeProgress } from "../types";
import {
  describeTrack,
  fetchPlaybackStatus,
  formatPlaybackTime,
  INACTIVE_PLAYBACK,
  playbackContextFor,
  playbackProgress,
  RESUME_REWIND_SECONDS,
  resumeSecondsFor,
  seekPlayback,
  setPlaybackTrack,
  startPlayback,
  stopPlayback,
  type PlaybackTrack,
} from "./playerSession";

describe("sesión de reproducción", () => {
  it("formatea segundos como minutos y horas", () => {
    expect(formatPlaybackTime(0)).toBe("0:00");
    expect(formatPlaybackTime(-4)).toBe("0:00");
    expect(formatPlaybackTime(Number.NaN)).toBe("0:00");
    expect(formatPlaybackTime(65)).toBe("1:05");
    expect(formatPlaybackTime(3725)).toBe("1:02:05");
  });

  it("solo genera contexto de tracking con una entrada explícita", () => {
    expect(playbackContextFor(null, 3)).toBeNull();

    const tracked = createAnimeProgress(21, "Frieren", { totalEpisodes: 28 });

    expect(playbackContextFor(tracked, 3)).toEqual({
      animeId: 21,
      title: "Frieren",
      episode: 3,
      totalEpisodes: 28,
      malId: null,
    });
    expect(playbackContextFor(tracked, 3, 52991)).toMatchObject({ malId: 52991 });
    expect(playbackContextFor({ ...tracked, animeId: 0 }, 3)).toBeNull();
  });

  it("reanuda solo el episodio guardado y retrocede para dar contexto", () => {
    const tracked = {
      ...createAnimeProgress(21, "Frieren"),
      episode: 3,
      positionSeconds: 612,
    };

    expect(resumeSecondsFor(null, 3)).toBe(0);
    expect(resumeSecondsFor(tracked, 3)).toBe(612 - RESUME_REWIND_SECONDS);
    expect(resumeSecondsFor(tracked, 4)).toBe(0);
    expect(resumeSecondsFor({ ...tracked, positionSeconds: 0 }, 3)).toBe(0);
    expect(resumeSecondsFor({ ...tracked, positionSeconds: 2 }, 3)).toBe(0);
  });

  it("calcula el porcentaje reproducido sin salirse del rango", () => {
    const base = { ...INACTIVE_PLAYBACK, active: true, duration: 100 };

    expect(playbackProgress(base)).toBe(0);
    expect(playbackProgress({ ...base, position: 25 })).toBe(25);
    expect(playbackProgress({ ...base, position: 240 })).toBe(100);
    expect(playbackProgress({ ...INACTIVE_PLAYBACK, position: 10 })).toBe(0);
  });

  it("describe una pista por título, idioma o códec", () => {
    const base: PlaybackTrack = {
      id: 2,
      type: "audio",
      language: null,
      title: null,
      codec: null,
      selected: true,
      external: false,
    };

    expect(describeTrack({ ...base, title: "Japonés", codec: "aac" })).toBe("Japonés · aac");
    expect(describeTrack({ ...base, language: "es" })).toBe("ES");
    expect(describeTrack({ ...base, external: true })).toBe("Pista externa");
    expect(describeTrack(base)).toBe("Pista");
  });

  it("devuelve un estado inactivo fuera de Tauri", async () => {
    await expect(fetchPlaybackStatus()).resolves.toEqual(INACTIVE_PLAYBACK);
  });

  it("rechaza controlar mpv fuera de la app de escritorio", async () => {
    await expect(
      startPlayback("/ruta/mpv", {
        url: "https://example.com/bbb.mp4",
        subtitleUrl: null,
        title: "Big Buck Bunny",
        startSeconds: 0,
        profile: "standard",
        borderless: false,
        windowSize: "native",
        context: null,
      }),
    ).rejects.toThrow(/app de escritorio/);
    await expect(seekPlayback(10)).rejects.toThrow(/app de escritorio/);
    await expect(setPlaybackTrack("audio", 1)).rejects.toThrow(/app de escritorio/);
    await expect(stopPlayback()).rejects.toThrow(/app de escritorio/);
  });
});
