import { useLocalProgress } from "../hooks/useLocalProgress";
import { episodeProgress, resumeTarget } from "../services/stats";
import { Icon } from "./Icon";

interface ResumeCardProps {
  onSelect: (animeId: number) => void;
}

function updatedLabel(iso: string): string | null {
  const date = new Date(iso);

  if (Number.isNaN(date.getTime())) {
    return null;
  }

  return new Intl.DateTimeFormat("es", { day: "numeric", month: "long" }).format(date);
}

/** Tarjeta principal de Inicio: el episodio que quedó a medias. */
export function ResumeCard({ onSelect }: ResumeCardProps) {
  const { items } = useLocalProgress();

  if (items === null) {
    return <div className="skeleton h-48 w-full" aria-hidden="true" />;
  }

  const target = resumeTarget(items);

  if (target === null) {
    return (
      <section className="card p-5">
        <p className="text-[13px] text-slate-400">Seguir viendo</p>
        <h2 className="mt-1 text-[22px] font-semibold tracking-[-0.015em]">
          Aún no hay nada empezado
        </h2>
        <p className="mt-1.5 max-w-md text-[13px] leading-relaxed text-slate-400">
          Busca un título en el catálogo y guárdalo. El progreso se guarda en local y se sincroniza
          con tus cuentas.
        </p>
        <a href="#biblioteca" className="btn btn-primary mt-5">
          <Icon name="search" className="h-4 w-4" />
          Buscar en el catálogo
        </a>
      </section>
    );
  }

  const percent = Math.round(episodeProgress(target) * 100);
  const updated = updatedLabel(target.updatedAt);

  return (
    <section aria-labelledby="resume-title" className="card p-5">
      <p className="text-[13px] text-slate-400">Seguir viendo</p>

      <div className="mt-1 flex items-start justify-between gap-4">
        <div className="min-w-0">
          <h2 id="resume-title" className="truncate text-[22px] font-semibold tracking-[-0.015em]">
            {target.title}
          </h2>
          <p className="mt-1 text-[13px] text-slate-400">
            Episodio {target.episode}
            {target.totalEpisodes === null ? "" : ` de ${target.totalEpisodes}`}
          </p>
        </div>
      </div>

      <div className="mt-5 h-1 w-full overflow-hidden rounded-full bg-white/15">
        <div
          className="h-full rounded-full bg-accent-strong transition-[width] duration-500 ease-smooth"
          style={{ width: `${Math.max(percent, 1.5)}%` }}
        />
      </div>

      <div className="mt-4 flex flex-wrap items-center justify-between gap-3">
        <p className="text-[12px] text-slate-500">
          {percent > 0 ? `${percent}% de la serie` : "Sin progreso de serie"}
          {updated === null ? "" : ` · ${updated}`}
        </p>

        <button type="button" className="btn btn-primary" onClick={() => onSelect(target.animeId)}>
          <Icon name="play" className="h-3.5 w-3.5" />
          Continuar
        </button>
      </div>
    </section>
  );
}
