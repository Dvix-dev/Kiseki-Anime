import { AiringNow } from "../components/AiringNow";
import { ContinueWatching } from "../components/ContinueWatching";
import { HomeStats } from "../components/HomeStats";
import { PageHeader } from "../components/PageHeader";
import { ResumeCard } from "../components/ResumeCard";

interface HomePageProps {
  onSelect: (animeId: number) => void;
}

/** Inicio: retomar lo pendiente, resumen de la biblioteca y catálogo en emisión. */
export function HomePage({ onSelect }: HomePageProps) {
  return (
    <div className="space-y-8">
      <PageHeader
        eyebrow="Inicio"
        title="Tu sesión de anime"
        description="Retoma lo que estabas viendo, revisa tu progreso y descubre qué se emite ahora."
      />

      <ResumeCard onSelect={onSelect} />
      <HomeStats />
      <ContinueWatching />
      <AiringNow onSelect={onSelect} />
    </div>
  );
}
