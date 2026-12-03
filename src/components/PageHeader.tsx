import type { ReactNode } from "react";

interface PageHeaderProps {
  title: string;
  description: string;
  meta?: ReactNode;
  actions?: ReactNode;
}

/** Cabecera de página: gran titular, descripción breve y acciones alineadas. */
export function PageHeader({ title, description, meta, actions }: PageHeaderProps) {
  return (
    <header>
      <div className="flex flex-wrap items-end justify-between gap-x-8 gap-y-4">
        <div className="min-w-0">
          <h1 className="display text-balance">{title}</h1>
          <p className="deck mt-1.5 max-w-xl">{description}</p>
        </div>

        {meta !== undefined || actions !== undefined ? (
          <div className="flex flex-wrap items-end gap-x-6 gap-y-3">
            {meta}
            {actions ? <div className="button-row">{actions}</div> : null}
          </div>
        ) : null}
      </div>
    </header>
  );
}
