import { useLocalProgress } from "../hooks/useLocalProgress";
import { libraryStats } from "../services/stats";

/** Resumen de la biblioteca en una lista agrupada. */
export function HomeStats() {
  const { items } = useLocalProgress();
  const stats = items === null ? null : libraryStats(items);

  const rows = [
    { label: "Títulos", value: stats?.total },
    { label: "En curso", value: stats?.watching },
    { label: "Terminados", value: stats?.completed },
    { label: "Episodios vistos", value: stats?.episodes },
  ];

  return (
    <section aria-labelledby="library-summary-title" className="card overflow-hidden p-0">
      <div className="flex items-baseline justify-between px-4 pb-2 pt-4">
        <h2 id="library-summary-title" className="text-[17px] font-semibold tracking-[-0.01em]">
          Biblioteca
        </h2>
        <a href="#biblioteca" className="text-[13px] text-accent">
          Ver todo
        </a>
      </div>

      <dl>
        {rows.map((row) => (
          <div
            key={row.label}
            className="flex items-baseline justify-between gap-4 border-t border-white/5 px-4 py-2.5"
          >
            <dt className="text-[14px] text-slate-300">{row.label}</dt>
            <dd className="numeric text-[15px] font-medium text-paper">{row.value ?? "—"}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
