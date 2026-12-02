import type { ReactNode } from "react";

const NAV_ITEMS = [
  { label: "Inicio", active: true },
  { label: "Biblioteca", active: false },
  { label: "Extensiones", active: false },
  { label: "Ajustes", active: false },
] as const;

interface AppShellProps {
  children: ReactNode;
}

/** Armazón visual de la aplicación: barra lateral de navegación + contenido. */
export function AppShell({ children }: AppShellProps) {
  return (
    <div className="flex min-h-full flex-col bg-oled-black">
      <header className="flex items-center justify-between border-b border-oled-border px-6 py-4">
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
          className="w-48 shrink-0 border-r border-oled-border p-4"
        >
          <ul className="space-y-1">
            {NAV_ITEMS.map((item) => (
              <li key={item.label}>
                <span
                  aria-current={item.active ? "page" : undefined}
                  className={
                    item.active
                      ? "block rounded-lg bg-oled-raised px-3 py-2 text-sm font-medium text-kiseki-300"
                      : "block rounded-lg px-3 py-2 text-sm text-slate-500"
                  }
                >
                  {item.label}
                </span>
              </li>
            ))}
          </ul>
        </nav>

        <main className="flex-1 p-6">{children}</main>
      </div>
    </div>
  );
}
