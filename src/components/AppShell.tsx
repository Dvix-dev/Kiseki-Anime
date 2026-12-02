import type { ReactNode } from "react";

const NAV_ITEMS = [
  { label: "Inicio", href: "#inicio" },
  { label: "Biblioteca", href: "#biblioteca" },
  { label: "Extensiones", href: "#extensiones" },
  { label: "Ajustes", href: "#ajustes" },
] as const;

interface AppShellProps {
  children: ReactNode;
}

/**
 * Armazón visual de la aplicación: barra lateral en escritorio y barra
 * inferior en pantallas pequeñas, con el contenido en el centro.
 */
export function AppShell({ children }: AppShellProps) {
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

        <main className="min-w-0 flex-1 p-4 pb-24 md:p-6">{children}</main>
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
