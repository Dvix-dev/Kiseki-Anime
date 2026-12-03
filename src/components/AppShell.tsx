import { useRef, type ReactNode, type TouchEvent } from "react";

import {
  detectSwipe,
  NAV_ITEMS,
  neighborSection,
  routeFromHash,
  type AppRoute,
  type TouchPoint,
} from "../services/navigation";
import { Icon, type IconName } from "./Icon";

const ROUTE_ICONS: Record<AppRoute, IconName> = {
  "#inicio": "home",
  "#biblioteca": "library",
  "#extensiones": "plugins",
  "#ajustes": "settings",
};

function routeLabel(route: AppRoute): string {
  return NAV_ITEMS.find((item) => item.href === route)?.label ?? "Inicio";
}

interface AppShellProps {
  route: AppRoute;
  onNavigate: (route: AppRoute) => void;
  children: ReactNode;
}

/**
 * Armazón visual de la aplicación: barra lateral en escritorio y barra
 * inferior en pantallas pequeñas, con una página distinta por sección.
 */
export function AppShell({ route, onNavigate, children }: AppShellProps) {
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

    const next = neighborSection(route, direction);

    if (next !== null) {
      onNavigate(routeFromHash(next));
    }
  };

  return (
    <div className="relative min-h-full bg-oled-black">
      <div
        aria-hidden="true"
        className="pointer-events-none fixed inset-x-0 top-0 h-[420px] bg-[radial-gradient(70%_100%_at_30%_0%,rgb(var(--accent-strong)/0.16),transparent_70%)]"
      />

      <div className="relative flex min-h-screen">
        <aside className="sticky top-0 hidden h-screen w-64 shrink-0 flex-col border-r border-oled-border/70 bg-oled-surface/50 px-4 py-6 backdrop-blur-xl md:flex">
          <div className="flex items-center gap-3 px-2">
            <span className="flex h-10 w-10 items-center justify-center rounded-xl bg-gradient-to-br from-kiseki-300 to-kiseki-600 text-lg font-semibold text-oled-black shadow-lg shadow-kiseki-600/30">
              奇
            </span>
            <div>
              <p className="text-sm font-semibold tracking-wide text-white">Kiseki Anime</p>
              <p className="text-[11px] text-slate-500">Anime al siguiente nivel</p>
            </div>
          </div>

          <nav aria-label="Navegación principal" className="mt-8 flex-1">
            <p className="px-3 pb-2 text-[10px] font-semibold uppercase tracking-[0.24em] text-slate-600">
              Secciones
            </p>
            <ul className="space-y-1">
              {NAV_ITEMS.map((item) => {
                const target = routeFromHash(item.href);
                const active = target === route;

                return (
                  <li key={item.href}>
                    <button
                      type="button"
                      aria-current={active ? "page" : undefined}
                      className={`flex w-full items-center gap-3 rounded-xl px-3 py-2.5 text-sm transition-colors ${
                        active
                          ? "bg-kiseki-500/10 font-medium text-white"
                          : "text-slate-400 hover:bg-oled-raised/70 hover:text-white"
                      }`}
                      onClick={() => onNavigate(target)}
                    >
                      <Icon
                        name={ROUTE_ICONS[target]}
                        className={`h-4 w-4 ${active ? "text-kiseki-300" : "text-slate-500"}`}
                      />
                      {item.label}
                      {active ? (
                        <span className="ml-auto h-1.5 w-1.5 rounded-full bg-kiseki-300" />
                      ) : null}
                    </button>
                  </li>
                );
              })}
            </ul>
          </nav>

          <div className="rounded-xl border border-oled-border/70 bg-oled-raised/50 p-3">
            <p className="flex items-center gap-2 text-xs font-medium text-slate-300">
              <Icon name="film" className="h-4 w-4 text-kiseki-300" />
              Motor mpv
            </p>
            <p className="mt-1 text-[11px] leading-relaxed text-slate-600">
              Perfiles 4K y 60 fps con shaders Anime4K.
            </p>
          </div>
        </aside>

        <div className="flex min-w-0 flex-1 flex-col">
          <header className="sticky top-0 z-30 flex items-center justify-between gap-4 border-b border-oled-border/60 bg-oled-black/70 px-4 py-3 backdrop-blur-xl md:px-8">
            <div className="flex min-w-0 items-center gap-3">
              <span className="flex h-9 w-9 items-center justify-center rounded-lg bg-gradient-to-br from-kiseki-300 to-kiseki-600 text-sm font-semibold text-oled-black md:hidden">
                奇
              </span>
              <div className="min-w-0">
                <p className="text-[10px] font-semibold uppercase tracking-[0.24em] text-slate-600">
                  Kiseki Anime
                </p>
                <p className="truncate text-sm font-medium text-white">{routeLabel(route)}</p>
              </div>
            </div>

            <span className="badge hidden sm:inline-flex">
              <Icon name="sparkles" className="h-3.5 w-3.5 text-kiseki-300" />
              Fase 3 · Reproductor
            </span>
          </header>

          <main
            className="mx-auto w-full max-w-6xl flex-1 touch-pan-y px-4 pb-28 pt-6 md:px-8 md:pb-12 md:pt-8"
            onTouchStart={startSwipe}
            onTouchEnd={finishSwipe}
          >
            {children}
          </main>
        </div>
      </div>

      <nav
        aria-label="Navegación móvil"
        className="fixed inset-x-0 bottom-0 z-40 border-t border-oled-border/70 bg-oled-surface/95 px-2 pb-[env(safe-area-inset-bottom)] pt-1.5 backdrop-blur-xl md:hidden"
      >
        <ul className="grid grid-cols-4">
          {NAV_ITEMS.map((item) => {
            const target = routeFromHash(item.href);
            const active = target === route;

            return (
              <li key={item.href}>
                <button
                  type="button"
                  aria-current={active ? "page" : undefined}
                  className={`flex w-full flex-col items-center gap-1 rounded-xl px-1 py-2 text-[10px] font-medium transition-colors ${
                    active ? "bg-kiseki-500/10 text-white" : "text-slate-500 hover:text-white"
                  }`}
                  onClick={() => onNavigate(target)}
                >
                  <Icon
                    name={ROUTE_ICONS[target]}
                    className={`h-5 w-5 ${active ? "text-kiseki-300" : "text-slate-500"}`}
                  />
                  {item.label}
                </button>
              </li>
            );
          })}
        </ul>
      </nav>
    </div>
  );
}
