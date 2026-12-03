import { useLocalProgress } from "../hooks/useLocalProgress";
import { episodeProgress, resumeTarget } from "../services/stats";
import { Icon } from "./Icon";

interface ResumeCardProps {
  onSelect: (animeId: number) => void;
}

/** Tarjeta principal de Inicio: retoma el último título en curso. */
export function ResumeCard({ onSelect }: ResumeCardProps) {
  const { items } = useLocalProgress();

  if (items === null) {
    return <div className="skeleton h-44 w-full" aria-hidden="true" />;
  }

  const target = resumeTarget(items);

  if (target === null) {
    return (
      <section className="relative overflow-hidden rounded-2xl border border-oled-border/80 bg-gradient-to-br from-kiseki-600/15 via-oled-surface to-oled-surface p-6">
        <div className="pointer-events-none absolute -right-20 -top-24 h-64 w-64 rounded-full bg-kiseki-600/20 blur-3xl" />
        <div className="relative max-w-2xl space-y-4">
          <p className="eyebrow">Tu próxima historia</p>
          <h2 className="text-2xl font-semibold tracking-tight text-white md:text-3xl">
            Empieza por el catálogo
          </h2>
          <p className="text-sm leading-relaxed text-slate-400">
            Busca un título, guárdalo en tu biblioteca y retómalo justo donde lo dejaste. Tu
            progreso se guarda en local y se sincroniza con tus cuentas.
          </p>
          <div className="flex flex-wrap gap-2">
            <a href="#biblioteca" className="btn btn-primary">
              <Icon name="search" className="h-4 w-4" />
              Explorar catálogo
            </a>
            <a href="#ajustes" className="btn btn-secondary">
              <Icon name="film" className="h-4 w-4" />
              Configurar reproductor
            </a>
          </div>
        </div>
      </section>
    );
  }

  const percent = Math.round(episodeProgress(target) * 100);
  const total = target.totalEpisodes === null ? "" : ` de ${target.totalEpisodes}`;

  return (
    <section className="relative overflow-hidden rounded-2xl border border-oled-border/80 bg-gradient-to-br from-kiseki-600/25 via-oled-surface to-oled-surface p-6">
      <div className="pointer-events-none absolute -right-16 -top-20 h-60 w-60 rounded-full bg-kiseki-600/25 blur-3xl" />
      <div className="relative space-y-5">
        <p className="eyebrow flex items-center gap-2">
          <Icon name="play" className="h-3.5 w-3.5" />
          Seguir viendo
        </p>

        <div className="flex flex-wrap items-end justify-between gap-4">
          <div className="min-w-0 space-y-1.5">
            <h2 className="text-balance text-2xl font-semibold tracking-tight text-white md:text-3xl">
              {target.title}
            </h2>
            <p className="text-sm text-slate-400">
              Episodio {target.episode}
              {total}
              {percent > 0 ? ` · ${percent}% completado` : ""}
            </p>
          </div>

          <button
            type="button"
            className="btn btn-primary"
            onClick={() => onSelect(target.animeId)}
          >
            <Icon name="play" className="h-4 w-4" />
            Continuar
          </button>
        </div>

        <div className="h-2 w-full overflow-hidden rounded-full bg-white/10">
          <div
            className="h-full rounded-full bg-gradient-to-r from-kiseki-600 to-kiseki-300 transition-all duration-500"
            style={{ width: `${Math.max(percent, 2)}%` }}
          />
        </div>
      </div>
    </section>
  );
}
