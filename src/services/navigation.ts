/** Secciones principales de la aplicación, en el orden de navegación. */
export const NAV_ITEMS = [
  { label: "Inicio", href: "#inicio" },
  { label: "Biblioteca", href: "#biblioteca" },
  { label: "Extensiones", href: "#extensiones" },
  { label: "Ajustes", href: "#ajustes" },
] as const;

/** Identificadores de las secciones en el mismo orden que [`NAV_ITEMS`]. */
export const NAV_SECTIONS: readonly string[] = NAV_ITEMS.map((item) => item.href);

/** Página visible de la aplicación. */
export type AppRoute = (typeof NAV_ITEMS)[number]["href"];

/** Normaliza el hash de la URL a una página conocida; si no lo es, usa Inicio. */
export function routeFromHash(hash: string): AppRoute {
  const known = NAV_ITEMS.find((item) => item.href === hash);

  return known?.href ?? "#inicio";
}

/** Dirección del gesto horizontal. */
export type SwipeDirection = "next" | "previous";

/** Distancia mínima en píxeles para considerar un gesto como deslizamiento. */
export const SWIPE_MIN_DISTANCE = 80;

/** Punto táctil con coordenadas de pantalla. */
export interface TouchPoint {
  x: number;
  y: number;
}

/**
 * Detecta un deslizamiento horizontal claro.
 * Deslizar hacia la izquierda avanza y hacia la derecha retrocede.
 */
export function detectSwipe(start: TouchPoint, end: TouchPoint): SwipeDirection | null {
  const deltaX = end.x - start.x;
  const deltaY = end.y - start.y;

  if (Math.abs(deltaX) < SWIPE_MIN_DISTANCE || Math.abs(deltaX) <= Math.abs(deltaY) * 1.5) {
    return null;
  }

  return deltaX < 0 ? "next" : "previous";
}

/** Sección anterior o siguiente, o `null` si ya está en un extremo. */
export function neighborSection(
  current: string,
  direction: SwipeDirection,
  sections: readonly string[] = NAV_SECTIONS,
): string | null {
  const index = sections.indexOf(current);

  if (index === -1) {
    return null;
  }

  return sections[index + (direction === "next" ? 1 : -1)] ?? null;
}

/**
 * Sección visible según la posición vertical de cada una.
 * Las secciones ausentes deben llegar como `Infinity`.
 */
export function activeSection(
  sections: readonly string[],
  offsets: readonly number[],
  line = 160,
): string | null {
  if (sections.length === 0) {
    return null;
  }

  let active: string | null = sections[0] ?? null;

  sections.forEach((section, index) => {
    const offset = offsets[index];

    if (offset !== undefined && offset <= line) {
      active = section;
    }
  });

  return active;
}
