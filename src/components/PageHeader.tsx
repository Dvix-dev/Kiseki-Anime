import type { ReactNode } from "react";

interface PageHeaderProps {
  eyebrow: string;
  title: string;
  description: string;
  actions?: ReactNode;
}

/** Cabecera común de cada página: sección, título, descripción y acciones. */
export function PageHeader({ eyebrow, title, description, actions }: PageHeaderProps) {
  return (
    <section className="flex flex-wrap items-end justify-between gap-4">
      <div className="space-y-2">
        <p className="eyebrow">{eyebrow}</p>
        <h1 className="text-balance text-3xl font-semibold tracking-tight text-white md:text-4xl">
          {title}
        </h1>
        <p className="max-w-2xl text-sm leading-relaxed text-slate-400">{description}</p>
      </div>

      {actions ? <div className="flex flex-wrap gap-2">{actions}</div> : null}
    </section>
  );
}
