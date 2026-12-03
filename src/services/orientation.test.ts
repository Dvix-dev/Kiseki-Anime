import { describe, expect, it } from "vitest";

import {
  applyOrientation,
  fetchOrientationPreference,
  ORIENTATION_OPTIONS,
  saveOrientationPreference,
} from "./orientation";

describe("orientación de pantalla", () => {
  it("parte de automática fuera de Tauri", async () => {
    await expect(fetchOrientationPreference()).resolves.toBe("auto");
  });

  it("rechaza guardar fuera de la app de escritorio", async () => {
    await expect(saveOrientationPreference("landscape")).rejects.toThrow(/app de escritorio/);
  });

  it("no falla cuando el webview no soporta la orientación", async () => {
    await expect(applyOrientation("landscape")).resolves.toBe(false);
  });

  it("expone las tres opciones", () => {
    expect(ORIENTATION_OPTIONS.map((option) => option.id)).toEqual([
      "auto",
      "portrait",
      "landscape",
    ]);
  });
});
