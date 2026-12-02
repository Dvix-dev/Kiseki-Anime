import { ANILIST_ENDPOINT } from "../config";

/** Error de dominio para fallos de red o de GraphQL. */
export class AniListError extends Error {
  constructor(
    message: string,
    readonly status?: number,
  ) {
    super(message);
    this.name = "AniListError";
  }
}

export interface AniListClientOptions {
  /** Endpoint GraphQL; por defecto el oficial. */
  endpoint?: string;
  /** Token OAuth2 gestionado por el backend (nunca se persiste en el frontend). */
  accessToken?: string;
  /** Implementación de `fetch` inyectable para los tests. */
  fetchImpl?: typeof fetch;
}

export interface AniListViewer {
  id: number;
  name: string;
  avatarUrl?: string;
}

const VIEWER_QUERY = /* GraphQL */ `
  query Viewer {
    Viewer {
      id
      name
      avatar {
        large
      }
    }
  }
`;

interface AniListViewerPayload {
  data?: {
    Viewer?: {
      id: number;
      name: string;
      avatar?: { large?: string };
    };
  };
  errors?: { message: string }[];
}

/**
 * Cliente mínimo de la API GraphQL de AniList.
 * La autenticación OAuth2 completa se implementa en la Fase 1.
 */
export class AniListService {
  private readonly endpoint: string;
  private readonly accessToken?: string;
  private readonly fetchImpl: typeof fetch;

  constructor(options: AniListClientOptions = {}) {
    this.endpoint = options.endpoint ?? ANILIST_ENDPOINT;
    this.accessToken = options.accessToken;
    this.fetchImpl = options.fetchImpl ?? globalThis.fetch;
  }

  async getViewer(): Promise<AniListViewer> {
    const payload = await this.query<AniListViewerPayload>(VIEWER_QUERY);
    const viewer = payload.data?.Viewer;

    if (!viewer) {
      throw new AniListError("AniList no devolvió datos del usuario");
    }

    return {
      id: viewer.id,
      name: viewer.name,
      avatarUrl: viewer.avatar?.large,
    };
  }

  /** Ejecuta una consulta GraphQL y normaliza los errores en `AniListError`. */
  async query<TResult>(query: string, variables: Record<string, unknown> = {}): Promise<TResult> {
    const headers: Record<string, string> = {
      "Content-Type": "application/json",
      Accept: "application/json",
    };

    if (this.accessToken) {
      headers.Authorization = `Bearer ${this.accessToken}`;
    }

    let response: Response;

    try {
      response = await this.fetchImpl(this.endpoint, {
        method: "POST",
        headers,
        body: JSON.stringify({ query, variables }),
      });
    } catch (error) {
      const reason = error instanceof Error ? error.message : "error desconocido";
      throw new AniListError(`No se pudo contactar con AniList: ${reason}`);
    }

    if (!response.ok) {
      throw new AniListError(`AniList respondió con estado ${response.status}`, response.status);
    }

    const payload = (await response.json()) as TResult & { errors?: { message: string }[] };

    if (payload.errors && payload.errors.length > 0) {
      const detail = payload.errors.map((item) => item.message).join("; ");
      throw new AniListError(`AniList devolvió errores: ${detail}`);
    }

    return payload;
  }
}
