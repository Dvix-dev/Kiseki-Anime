import { describe, expect, it } from "vitest";

import {
  EXTERNAL_RETURN_TTL_MS,
  IDLE_RETURN_STATE,
  markExternalEpisode,
  noteExternalHidden,
  noteExternalVisible,
  type ExternalEpisodeInput,
} from "./playbackReturn";

const EPISODE: ExternalEpisodeInput = {
  animeId: 52991,
  title: "Sousou no Frieren",
  episode: 12,
  totalEpisodes: 28,
};

describe("retorno del reproductor externo", () => {
  it("pregunta por el episodio cuando el reproductor tapó la app", () => {
    const launched = markExternalEpisode(EPISODE, 1_000);
    const hidden = noteExternalHidden(launched, 2_000);
    const outcome = noteExternalVisible(hidden, 90_000);

    expect(outcome.returned?.episode).toBe(12);
    expect(outcome.returned?.animeId).toBe(52991);
    expect(outcome.state).toEqual(IDLE_RETURN_STATE);
  });

  it("no pregunta si la app nunca llegó a ocultarse", () => {
    const launched = markExternalEpisode(EPISODE, 1_000);
    const outcome = noteExternalVisible(launched, 2_000);

    expect(outcome.returned).toBeNull();
    expect(outcome.state).toBe(launched);
  });

  it("no pregunta sin un episodio pendiente", () => {
    const outcome = noteExternalVisible(IDLE_RETURN_STATE, 5_000);

    expect(outcome.returned).toBeNull();
    expect(outcome.state).toEqual(IDLE_RETURN_STATE);
  });

  it("descarta un episodio entregado hace demasiado tiempo", () => {
    const launched = markExternalEpisode(EPISODE, 1_000);
    const hidden = noteExternalHidden(launched, 2_000);
    const outcome = noteExternalVisible(hidden, 1_000 + EXTERNAL_RETURN_TTL_MS + 1);

    expect(outcome.returned).toBeNull();
    expect(outcome.state).toEqual(IDLE_RETURN_STATE);
  });

  it("conserva la primera ocultación del reproductor", () => {
    const launched = markExternalEpisode(EPISODE, 1_000);
    const first = noteExternalHidden(launched, 2_000);
    const second = noteExternalHidden(first, 3_000);

    expect(second.hiddenAt).toBe(2_000);
  });

  it("la ocultación sin entrega no deja estado pendiente", () => {
    const hidden = noteExternalHidden(IDLE_RETURN_STATE, 2_000);

    expect(hidden).toEqual(IDLE_RETURN_STATE);
  });
});
