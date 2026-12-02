import {
  isExtensionManifest,
  type ExtensionManifest,
  type InstalledExtension,
} from "../types";

export class ExtensionError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "ExtensionError";
  }
}

/**
 * Registro de extensiones externas del lado del frontend.
 * El núcleo nunca aloja contenido: solo conoce manifiestos y delega en ellos.
 * La carga dinámica real vive en `src-tauri/src/extensions` (Fase 2).
 */
export class ExtensionManager {
  private readonly extensions = new Map<string, ExtensionManifest>();

  /** Valida e instala un manifiesto; lanza `ExtensionError` si no es válido. */
  install(manifest: unknown): InstalledExtension {
    if (!isExtensionManifest(manifest)) {
      throw new ExtensionError("El manifiesto de la extensión no es válido");
    }

    if (this.extensions.has(manifest.id)) {
      throw new ExtensionError(`La extensión "${manifest.id}" ya está instalada`);
    }

    this.extensions.set(manifest.id, manifest);

    return {
      id: manifest.id,
      name: manifest.name,
      version: manifest.version,
      enabled: true,
      installedAt: new Date().toISOString(),
    };
  }

  uninstall(id: string): boolean {
    return this.extensions.delete(id);
  }

  get(id: string): ExtensionManifest | undefined {
    return this.extensions.get(id);
  }

  list(): ExtensionManifest[] {
    return [...this.extensions.values()];
  }

  /** Extensiones que declaran una capacidad concreta. */
  withCapability(capability: ExtensionManifest["capabilities"][number]): ExtensionManifest[] {
    return this.list().filter((manifest) => manifest.capabilities.includes(capability));
  }
}
