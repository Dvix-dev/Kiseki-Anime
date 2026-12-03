import { useLocalProgress } from "../hooks/useLocalProgress";
import { libraryStats } from "../services/stats";

/** Resumen rápido de la biblioteca: en curso, terminados y episodios vistos. */
export function HomeStats() {
  const { items } = useLocalProgress();
  const stats = items === null ? null : libraryStats(items);

  const cards = [
    { label: "En curso", value: stats?.watching, hint: "títulos" },
    { label: "Terminados", value: stats?.completed, hint: "títulos" },
    { label: "Episodios vistos", value: stats?.episodes, hint: "en total" },
    { label: "Biblioteca", value: stats?.total, hint: "títulos" },
  ];

  return (
    <dl className="grid grid-cols-2 gap-3 lg:grid-cols-4">
      {cards.map((card) => (
        <div key={card.label} className="card p-4">
          <dt className="stat-label">{card.label}</dt>
          <dd className="stat-value">{card.value ?? "—"}</dd>
          <p className="mt-1 text-[11px] text-slate-600">{card.hint}</p>
        </div>
      ))}
    </dl>
  );
}
