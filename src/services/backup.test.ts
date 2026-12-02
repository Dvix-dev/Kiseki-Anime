import { describe, expect, it } from "vitest";

import { exportBackup, importBackup } from "./backup";

describe("copias de seguridad", () => {
  it("rechaza exportar e importar fuera de la app de escritorio", async () => {
    await expect(exportBackup("C:\\copias\\kiseki.json")).rejects.toThrow(/app de escritorio/);
    await expect(importBackup("C:\\copias\\kiseki.json")).rejects.toThrow(/app de escritorio/);
  });
});
