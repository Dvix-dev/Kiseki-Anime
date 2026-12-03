import { describe, expect, it } from "vitest";

import {
  defaultBackupFileName,
  exportBackup,
  fetchAutomaticBackupEnabled,
  importBackup,
  setAutomaticBackupEnabled,
} from "./backup";

describe("copias de seguridad", () => {
  it("sugiere un nombre fechado en JSON", () => {
    expect(defaultBackupFileName(new Date("2026-12-03T23:30:00Z"))).toBe(
      "kiseki-backup-2026-12-03.json",
    );
  });

  it("rechaza exportar e importar fuera de la app de escritorio", async () => {
    await expect(exportBackup("copia.json")).rejects.toThrow(/app de escritorio/);
    await expect(importBackup("copia.json")).rejects.toThrow(/app de escritorio/);
  });

  it("rechaza gestionar las copias automáticas fuera de la app de escritorio", async () => {
    await expect(fetchAutomaticBackupEnabled()).rejects.toThrow(/app de escritorio/);
    await expect(setAutomaticBackupEnabled(true)).rejects.toThrow(/app de escritorio/);
    await expect(setAutomaticBackupEnabled(false)).rejects.toThrow(/app de escritorio/);
  });
});
