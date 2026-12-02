import { describe, expect, it } from "vitest";

import {
  installExtensionFromFile,
  installExtensionFromUrl,
  listInstalledExtensions,
  removeExtension,
  setExtensionEnabled,
} from "./extensions";

describe("servicio de extensiones", () => {
  it("no tiene extensiones fuera de Tauri", async () => {
    await expect(listInstalledExtensions()).resolves.toEqual([]);
  });

  it("rechaza la gestión fuera de la app de escritorio", async () => {
    await expect(installExtensionFromUrl("https://example.com/manifest.json")).rejects.toThrow(
      /app de escritorio/,
    );
    await expect(installExtensionFromFile("/tmp/manifest.json")).rejects.toThrow(
      /app de escritorio/,
    );
    await expect(setExtensionEnabled("mock-provider", false)).rejects.toThrow(/app de escritorio/);
    await expect(removeExtension("mock-provider")).rejects.toThrow(/app de escritorio/);
  });
});
