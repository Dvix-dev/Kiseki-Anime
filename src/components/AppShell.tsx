import { useRef, type ReactNode, type TouchEvent } from "react";

import {
  activeSection,
  detectSwipe,
  NAV_ITEMS,
  NAV_SECTIONS,
  neighborSection,
  type TouchPoint,
} from "../services/navigation";

interface AppShellProps {
  children: ReactNode;
}

/**
 * Armazón visual de la aplicación: barra lateral en escritorio y barra
 * inferior en pantallas pequeñas, con el contenido en el centro.
 */
export function AppShell({ children }: AppShellProps) {
  const touchStart = useRef<TouchPoint | null>(null);

  const startSwipe = (event: TouchEvent<HTMLElement>) => {
    const target = event.target;

    if (
      target instanceof HTMLElement &&
      target.closest("input, textarea, select, [contenteditable='true']") !== null
    ) {
      touchStart.current = null;
      return;
    }

    const touch = event.touches[0];

    if (touch !== undefined) {
      touchStart.current = { x: touch.clientX, y: touch.clientY };
    }
  };

  const finishSwipe = (event: TouchEvent<HTMLElement>) => {
    const start = touchStart.current;
    touchStart.current = null;
    const touch = event.changedTouches[0];

    if (start === null || touch === undefined) {
      return;
    }

    const direction = detectSwipe(start, { x: touch.clientX, y: touch.clientY });

    if (direction === null) {
      return;
    }

    const offsets = NAV_SECTIONS.map((section) => {
      const element = document.querySelector(section);

      return element === null ? Number.POSITIVE_INFINITY : element.getBoundingClientRect().top;
    });
    const current = activeSection(NAV_SECTIONS, offsets);
    const next = current === null ? null : neighborSection(current, direction);

    if (next !== null) {
      window.location.hash = next;
      document
        .querySelector<HTMLElement>(next)
        ?.scrollIntoView({ behavior: "smooth", block: "start" });
    }
  };

  return (
    <div className="flex min-h-full flex-col bg-oled-black">
      <header className="flex items-center justify-between border-b border-oled-border px-4 py-3 md:px-6 md:py-4">
        <div className="flex items-center gap-3">
          <span className="text-2xl" aria-hidden="true">
            ✨
          </span>
          <div>
            <p className="text-sm font-semibold tracking-wide text-white">Kiseki Anime</p>
            <p className="text-xs text-slate-500">Anime al siguiente nivel</p>
          </div>
        </div>
        <span className="badge">Fase 3 · Reproductor</span>
      </header>

      <div className="flex flex-1">
        <nav
          aria-label="Navegación principal"
          className="hidden w-48 shrink-0 border-r border-oled-border p-4 md:block"
        >
          <ul className="space-y-1">
            {NAV_ITEMS.map((item) => (
              <li key={item.label}>
                <a
                  href={item.href}
                  className="block rounded-lg px-3 py-2 text-sm text-slate-400 hover:bg-oled-raised hover:text-white"
                >
                  {item.label}
                </a>
              </li>
            ))}
          </ul>
        </nav>

        <main
          className="min-w-0 flex-1 touch-pan-y p-4 pb-24 md:p-6"
          onTouchStart={startSwipe}
          onTouchEnd={finishSwipe}
        >
          {children}
        </main>
      </div>

      <nav
        aria-label="Navegación móvil"
        className="fixed inset-x-0 bottom-0 z-10 border-t border-oled-border bg-oled-surface px-2 py-1.5 md:hidden"
      >
        <ul className="grid grid-cols-4">
          {NAV_ITEMS.map((item) => (
            <li key={item.label}>
              <a
                href={item.href}
                className="block rounded-lg px-2 py-2 text-center text-xs text-slate-400 hover:bg-oled-raised hover:text-white"
              >
                {item.label}
              </a>
            </li>
          ))}
        </ul>
      </nav>
    </div>
  );
}
