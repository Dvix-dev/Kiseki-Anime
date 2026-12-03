import { describe, expect, it } from "vitest";

import {
  checkForUpdates,
  DEFAULT_UPDATE_PREFERENCES,
  fetchUpdatePreferences,
  markReleaseSeen,
  shouldShowReleaseNotes,
  type UpdateInfo,
} from "./updates";

const UPDATE_INFO: UpdateInfo = {
  currentVersion: "0.1.0",
  latestVersion: "0.2.0",
  updateAvailable: true,
  releaseNotes: "Novedades",
  releaseUrl: "https://github.com/Dvix-dev/Kiseki-Anime/releases/latest",
  publishedAt: null,
};

describe("actualizaciones", () => {
  it("usa las preferencias predeterminadas y no consulta fuera de Tauri", async () => {
    await expect(fetchUpdatePreferences()).resolves.toEqual(DEFAULT_UPDATE_PREFERENCES);
    await expect(checkForUpdates()).resolves.toBeNull();
    await expect(markReleaseSeen("0.2.0")).resolves.toBeUndefined();
  });

  it("muestra las novedades solo para una versión nueva sin ver", () => {
    expect(
      shouldShowReleaseNotes(UPDATE_INFO, {
        ...DEFAULT_UPDATE_PREFERENCES,
        seenVersion: null,
      }),
    ).toBe(true);
    expect(
      shouldShowReleaseNotes(UPDATE_INFO, {
        ...DEFAULT_UPDATE_PREFERENCES,
        seenVersion: "0.1.0",
      }),
    ).toBe(true);
  });

  it("no repite el aviso de una versión ya vista", () => {
    expect(
      shouldShowReleaseNotes(UPDATE_INFO, {
        ...DEFAULT_UPDATE_PREFERENCES,
        seenVersion: "0.2.0",
      }),
    ).toBe(false);
  });

  it("respeta el aviso desactivado y la ausencia de actualización", () => {
    expect(
      shouldShowReleaseNotes(UPDATE_INFO, {
        ...DEFAULT_UPDATE_PREFERENCES,
        showReleaseNotes: false,
      }),
    ).toBe(false);
    expect(
      shouldShowReleaseNotes(
        { ...UPDATE_INFO, updateAvailable: false },
        DEFAULT_UPDATE_PREFERENCES,
      ),
    ).toBe(false);
  });
});
