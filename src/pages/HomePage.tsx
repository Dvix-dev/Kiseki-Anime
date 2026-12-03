import { AiringNow } from "../components/AiringNow";
import { ContinueWatching } from "../components/ContinueWatching";
import { PageHeader } from "../components/PageHeader";

interface HomePageProps {
  onSelect: (animeId: number) => void;
}

/** Inicio: seguimiento en curso y catálogo en emisión. */
export function HomePage({ onSelect }: HomePageProps) {
  return (
    <div className="space-y-6">
      <PageHeader
        title="Inicio"
        description="Retoma lo que estabas viendo y descubre qué se emite ahora."
      />

      <ContinueWatching />
      <AiringNow onSelect={onSelect} />
    </div>
  );
}
