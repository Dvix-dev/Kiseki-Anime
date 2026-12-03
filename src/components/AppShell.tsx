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

interface AppShellProps {
  route: AppRoute;
  onNavigate: (route: AppRoute) => void;
  children: ReactNode;
}

/** Ventana de la app: sidebar translúcida en escritorio y tab bar en móvil. */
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
    <div className="min-h-full bg-ink-950">
      <div className="flex min-h-screen">
        <aside className="material sticky top-0 hidden h-screen w-[248px] shrink-0 flex-col border-r border-white/10 md:flex">
          <div className="flex items-center gap-2.5 px-4 pb-4 pt-5">
            <span aria-hidden="true" className="seal h-8 w-8 text-[14px]">
              奇
            </span>
            <div>
              <p className="text-[15px] font-semibold leading-tight text-paper">Kiseki</p>
              <p className="text-[11px] leading-tight text-slate-500">Anime</p>
            </div>
          </div>

          <nav aria-label="Navegación principal" className="flex-1 px-2.5">
            <ul className="space-y-0.5">
              {NAV_ITEMS.map((item) => {
                const target = routeFromHash(item.href);
                const active = target === route;

                return (
                  <li key={item.href}>
                    <button
                      type="button"
                      aria-current={active ? "page" : undefined}
                      className={`flex w-full items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-[13px] transition-colors duration-100 ${
                        active
                          ? "bg-white/10 font-medium text-paper"
                          : "text-slate-300 hover:bg-white/5"
                      }`}
                      onClick={() => onNavigate(target)}
                    >
                      <Icon
                        name={ROUTE_ICONS[target]}
                        className={`h-4 w-4 ${active ? "text-accent" : "text-slate-400"}`}
                      />
                      {item.label}
                    </button>
                  </li>
                );
              })}
            </ul>
          </nav>

          <div className="border-t border-white/10 px-4 py-3">
            <p className="text-[11px] leading-relaxed text-slate-500">
              Catálogo de AniList y fuentes de tus extensiones.
            </p>
          </div>
        </aside>

        <div className="flex min-w-0 flex-1 flex-col">
          <header className="material sticky top-0 z-30 flex items-center gap-2.5 border-b border-white/10 px-4 py-2.5 md:hidden">
            <span aria-hidden="true" className="seal h-7 w-7 text-[12px]">
              奇
            </span>
            <span className="text-[15px] font-semibold text-paper">Kiseki</span>
          </header>

          <main
            className="mx-auto w-full max-w-[1040px] flex-1 touch-pan-y px-5 pb-28 pt-6 md:px-10 md:pb-16 md:pt-9"
            onTouchStart={startSwipe}
            onTouchEnd={finishSwipe}
          >
            {children}
          </main>
        </div>
      </div>

      <nav
        aria-label="Navegación móvil"
        className="material fixed inset-x-0 bottom-0 z-40 border-t border-white/10 px-2 pb-[env(safe-area-inset-bottom)] pt-1 md:hidden"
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
                  className={`flex w-full flex-col items-center gap-1 py-1.5 text-[10px] font-medium transition-colors ${
                    active ? "text-accent" : "text-slate-500"
                  }`}
                  onClick={() => onNavigate(target)}
                >
                  <Icon name={ROUTE_ICONS[target]} className="h-[22px] w-[22px]" />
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
