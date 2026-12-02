import { describe, expect, it } from "vitest";

import { ExtensionError, ExtensionManager } from "./extensionManager";

const MANIFEST = {
  id: "mock-provider",
  name: "Mock Provider",
  version: "1.0.0",
  baseUrl: "https://example.com",
  languages: ["es"],
  capabilities: ["search", "episodes"] as const,
};

describe("ExtensionManager", () => {
  it("instala manifiestos válidos y los lista", () => {
    const manager = new ExtensionManager();
    const installed = manager.install({ ...MANIFEST, capabilities: [...MANIFEST.capabilities] });

    expect(installed).toMatchObject({
      id: "mock-provider",
      name: "Mock Provider",
      version: "1.0.0",
      enabled: true,
    });
    expect(manager.list()).toHaveLength(1);
    expect(manager.get("mock-provider")?.name).toBe("Mock Provider");
  });

  it("rechaza manifiestos inválidos y duplicados", () => {
    const manager = new ExtensionManager();
    manager.install({ ...MANIFEST, capabilities: [...MANIFEST.capabilities] });

    expect(() => manager.install({ id: "Invalido" })).toThrow(ExtensionError);
    expect(() =>
      manager.install({ ...MANIFEST, capabilities: [...MANIFEST.capabilities] }),
    ).toThrowError(/ya está instalada/);
  });

  it("filtra por capacidad y desinstala", () => {
    const manager = new ExtensionManager();
    manager.install({ ...MANIFEST, capabilities: [...MANIFEST.capabilities] });

    expect(manager.withCapability("search")).toHaveLength(1);
    expect(manager.withCapability("stream-sources")).toHaveLength(0);
    expect(manager.uninstall("mock-provider")).toBe(true);
    expect(manager.list()).toHaveLength(0);
  });
});
