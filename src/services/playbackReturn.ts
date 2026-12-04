/**
 * Seguimiento del episodio entregado a un reproductor externo.
 *
 * En Android la reproducción ocurre en otra app, así que el episodio se apunta
 * antes de lanzarla y, cuando el webview vuelve a estar visible, se ofrece
 * marcarlo como visto con un solo toque. Las funciones son puras para poder
 * probar el ciclo sin depender del DOM.
 */

/** Episodio entregado a un reproductor externo y pendiente de confirmar. */
export interface PendingExternalEpisode {
  animeId: number;
  title: string;
  episode: number;
  totalEpisodes: number | null;
  /** Instante en el que se entregó el episodio (ms UNIX). */
  startedAt: number;
}

/** Estado del ciclo entre la entrega y el regreso del reproductor. */
export interface ExternalReturnState {
  /** Episodio pendiente de confirmar, si lo hay. */
  pending: PendingExternalEpisode | null;
  /** Instante en el que el webview quedó oculto por el reproductor. */
  hiddenAt: number | null;
}

/** Estado inicial: sin nada entregado. */
export const IDLE_RETURN_STATE: ExternalReturnState = { pending: null, hiddenAt: null };

/** Tiempo máximo que se recuerda un episodio entregado (seis horas). */
export const EXTERNAL_RETURN_TTL_MS = 6 * 60 * 60 * 1000;

/** Datos del episodio que se entrega al reproductor externo. */
export type ExternalEpisodeInput = Omit<PendingExternalEpisode, "startedAt">;

/** Apunta el episodio entregado y reinicia la marca de ocultación. */
export function markExternalEpisode(
  episode: ExternalEpisodeInput,
  now: number,
): ExternalReturnState {
  return { pending: { ...episode, startedAt: now }, hiddenAt: null };
}

/**
 * Registra que el reproductor tapó la app.
 *
 * Solo cuenta si hay un episodio pendiente, y conserva la primera ocultación
 * para no alargar la ventana si el sistema lanza varios eventos.
 */
export function noteExternalHidden(state: ExternalReturnState, now: number): ExternalReturnState {
  if (state.pending === null || state.hiddenAt !== null) {
    return state;
  }

  return { ...state, hiddenAt: now };
}

/** Resultado de volver a la app. */
export interface ExternalReturnOutcome {
  /** Estado que queda tras procesar el regreso. */
  state: ExternalReturnState;
  /** Episodio que hay que ofrecer marcar como visto, si procede. */
  returned: PendingExternalEpisode | null;
}

/**
 * Procesa el regreso a la app.
 *
 * Solo devuelve el episodio si el webview llegó a estar oculto por el
 * reproductor; un cambio de visibilidad sin entrega previa no pregunta nada.
 * Pasado [`EXTERNAL_RETURN_TTL_MS`] se descarta sin preguntar.
 */
export function noteExternalVisible(
  state: ExternalReturnState,
  now: number,
): ExternalReturnOutcome {
  if (state.pending === null || state.hiddenAt === null) {
    return { state, returned: null };
  }

  const expired = now - state.pending.startedAt > EXTERNAL_RETURN_TTL_MS;

  return { state: IDLE_RETURN_STATE, returned: expired ? null : state.pending };
}

/** Suscripción al foco de la ventana; se inyecta para poder probar el ciclo. */
export interface FocusSubscription {
  onFocusChanged(handler: (focused: boolean) => void): Promise<() => void>;
}

/** Lector y escritor del estado, para no acoplar el observador al componente. */
export interface ExternalReturnStore {
  read(): ExternalReturnState;
  write(state: ExternalReturnState): void;
}

/**
 * Sigue el foco de la ventana para detectar la vuelta del reproductor externo.
 *
 * Perder el foco equivale a que el reproductor tape la app y recuperarlo
 * equivale a volver, así que reutiliza las mismas reglas que el seguimiento
 * de visibilidad del móvil. Devuelve la función para dejar de escuchar.
 */
export async function watchExternalReturn(
  subscription: FocusSubscription,
  store: ExternalReturnStore,
  onReturned: (episode: PendingExternalEpisode) => void,
  now: () => number = Date.now,
): Promise<() => void> {
  return subscription.onFocusChanged((focused) => {
    const timestamp = now();

    if (!focused) {
      store.write(noteExternalHidden(store.read(), timestamp));
      return;
    }

    const outcome = noteExternalVisible(store.read(), timestamp);
    store.write(outcome.state);

    if (outcome.returned !== null) {
      onReturned(outcome.returned);
    }
  });
}
