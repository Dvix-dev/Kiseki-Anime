import { describe, expect, it } from "vitest";

import {
  activeSection,
  detectSwipe,
  NAV_SECTIONS,
  neighborSection,
  routeFromHash,
  SWIPE_MIN_DISTANCE,
} from "./navigation";

describe("gestos de navegación", () => {
  it("avanza al deslizar a la izquierda y retrocede a la derecha", () => {
    expect(detectSwipe({ x: 240, y: 300 }, { x: 240 - SWIPE_MIN_DISTANCE - 20, y: 305 })).toBe(
      "next",
    );
    expect(detectSwipe({ x: 80, y: 300 }, { x: 80 + SWIPE_MIN_DISTANCE + 20, y: 295 })).toBe(
      "previous",
    );
  });

  it("ignora gestos cortos o dominados por el desplazamiento vertical", () => {
    expect(detectSwipe({ x: 200, y: 200 }, { x: 190, y: 200 })).toBeNull();
    expect(detectSwipe({ x: 200, y: 200 }, { x: 80, y: 340 })).toBeNull();
  });

  it("normaliza el hash a una página conocida", () => {
    expect(routeFromHash("#biblioteca")).toBe("#biblioteca");
    expect(routeFromHash("#ajustes")).toBe("#ajustes");
    expect(routeFromHash("#desconocida")).toBe("#inicio");
    expect(routeFromHash("")).toBe("#inicio");
  });

  it("no sale de los extremos de la navegación", () => {
    expect(neighborSection("#inicio", "previous")).toBeNull();
    expect(neighborSection("#ajustes", "next")).toBeNull();
    expect(neighborSection("#inicio", "next")).toBe("#biblioteca");
  });

  it("elige la última sección que ya pasó la línea de referencia", () => {
    expect(activeSection(NAV_SECTIONS, [0, 400, 900, 1400])).toBe("#inicio");
    expect(activeSection(NAV_SECTIONS, [-600, 80, 700, 1200])).toBe("#biblioteca");
    expect(activeSection(NAV_SECTIONS, [-600, -200, 40, 900])).toBe("#extensiones");
    expect(activeSection([], [])).toBeNull();
  });
});
