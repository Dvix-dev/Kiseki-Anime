import { MAL_API_BASE_URL } from "../config";

export class MalError extends Error {
  constructor(
    message: string,
    readonly status?: number,
  ) {
    super(message);
    this.name = "MalError";
  }
}

export interface MalClientOptions {
  baseUrl?: string;
  /** Token OAuth2 obtenido por el backend. */
  accessToken?: string;
  fetchImpl?: typeof fetch;
}

export interface MalUser {
  id: number;
  name: string;
  picture?: string;
}

interface MalUserPayload {
  id: number;
  name: string;
  picture?: string;
}

/**
 * Cliente mínimo de la API v2 de MyAnimeList.
 * El flujo OAuth2 y la cola offline viven en el backend de Rust.
 */
export class MalService {
  private readonly baseUrl: string;
  private readonly accessToken?: string;
  private readonly fetchImpl: typeof fetch;

  constructor(options: MalClientOptions = {}) {
    this.baseUrl = (options.baseUrl ?? MAL_API_BASE_URL).replace(/\/$/, "");
    this.accessToken = options.accessToken;
    this.fetchImpl = options.fetchImpl ?? globalThis.fetch;
  }

  async getCurrentUser(): Promise<MalUser> {
    const payload = await this.request<MalUserPayload>("/users/@me");
    return { id: payload.id, name: payload.name, picture: payload.picture };
  }

  /** Petición autenticada con manejo uniforme de errores. */
  async request<TResult>(path: string, init: RequestInit = {}): Promise<TResult> {
    if (!this.accessToken) {
      throw new MalError("MyAnimeList requiere un token OAuth2 válido");
    }

    let response: Response;

    try {
      response = await this.fetchImpl(`${this.baseUrl}${path}`, {
        ...init,
        headers: {
          Accept: "application/json",
          Authorization: `Bearer ${this.accessToken}`,
          ...init.headers,
        },
      });
    } catch (error) {
      const reason = error instanceof Error ? error.message : "error desconocido";
      throw new MalError(`No se pudo contactar con MyAnimeList: ${reason}`);
    }

    if (!response.ok) {
      throw new MalError(`MyAnimeList respondió con estado ${response.status}`, response.status);
    }

    return (await response.json()) as TResult;
  }
}
