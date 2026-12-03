import { describe, expect, it } from "vitest";

import { fetchTrackingCredentials, saveTrackingCredentials } from "./trackingCredentials";

describe("credenciales de tracking", () => {
  it("no devuelve credenciales fuera de la app de escritorio", async () => {
    await expect(fetchTrackingCredentials("anilist")).resolves.toBeNull();
  });

  it("rechaza guardar fuera de la app de escritorio", async () => {
    await expect(
      saveTrackingCredentials("mal", {
        clientId: "id",
        clientSecret: "secreto",
        redirectUri: "http://127.0.0.1:1422/auth/mal/callback",
      }),
    ).rejects.toThrow(/app de escritorio/);
  });
});
