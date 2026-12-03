interface PageHeaderProps {
  title: string;
  description: string;
}

/** Título y descripción al inicio de cada página. */
export function PageHeader({ title, description }: PageHeaderProps) {
  return (
    <section className="space-y-2">
      <h1 className="text-3xl font-semibold text-white">{title}</h1>
      <p className="max-w-2xl text-sm text-slate-400">{description}</p>
    </section>
  );
}
