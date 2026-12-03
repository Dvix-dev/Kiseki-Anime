import { describe, expect, it } from "vitest";

import { fetchSkipTimes, skipLabel, skipTimeAt, type SkipTime } from "./aniskip";

const OPENING: SkipTime = { kind: "opening", startSeconds: 10, endSeconds: 100 };
const ENDING: SkipTime = { kind: "ending", startSeconds: 1_300, endSeconds: 1_390 };

describe("servicio de AniSkip", () => {
  it("devuelve una lista vacía fuera de Tauri", async () => {
    await expect(fetchSkipTimes(21, 3, 1440)).resolves.toEqual([]);
  });

  it("encuentra el tramo que contiene la posición actual", () => {
    const times = [OPENING, ENDING];

    expect(skipTimeAt(times, 10)).toEqual(OPENING);
    expect(skipTimeAt(times, 40)).toEqual(OPENING);
    expect(skipTimeAt(times, 1_320)).toEqual(ENDING);
    expect(skipTimeAt(times, 9.9)).toBeNull();
    expect(skipTimeAt(times, 100)).toBeNull();
    expect(skipTimeAt(times, 1_390)).toBeNull();
  });

  it("ignora tramos vacíos o invertidos", () => {
    const empty: SkipTime = { kind: "opening", startSeconds: 50, endSeconds: 50 };
    const inverted: SkipTime = { kind: "ending", startSeconds: 90, endSeconds: 60 };

    expect(skipTimeAt([empty, inverted], 60)).toBeNull();
  });

  it("distingue el texto de intro y outro", () => {
    expect(skipLabel("opening")).toBe("Saltar intro");
    expect(skipLabel("mixed-opening")).toBe("Saltar intro");
    expect(skipLabel("ending")).toBe("Saltar outro");
    expect(skipLabel("mixed-ending")).toBe("Saltar outro");
  });
});
