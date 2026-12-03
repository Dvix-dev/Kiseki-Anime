import { AiringNow } from "../components/AiringNow";
import { HomeStats } from "../components/HomeStats";
import { PageHeader } from "../components/PageHeader";
import { ResumeCard } from "../components/ResumeCard";

interface HomePageProps {
  onSelect: (animeId: number) => void;
}

/** Inicio: el episodio pendiente como pieza principal y el catálogo en emisión. */
export function HomePage({ onSelect }: HomePageProps) {
  return (
    <div className="space-y-9">
      <PageHeader
        title="Inicio"
        description="Retoma el último episodio, revisa el avance de tu biblioteca y mira qué se emite ahora mismo."
      />

      <section
        aria-label="Continuar y resumen"
        className="grid items-start gap-5 lg:grid-cols-[minmax(0,1.65fr)_minmax(0,1fr)]"
      >
        <ResumeCard onSelect={onSelect} />
        <HomeStats />
      </section>

      <AiringNow onSelect={onSelect} />
    </div>
  );
}
