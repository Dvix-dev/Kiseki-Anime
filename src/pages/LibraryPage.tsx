import { GlobalSearch } from "../components/GlobalSearch";
import { PageHeader } from "../components/PageHeader";
import { PersonalLibrary } from "../components/PersonalLibrary";

interface LibraryPageProps {
  onSelect: (animeId: number) => void;
}

/** Biblioteca: buscador del catálogo y progreso personal. */
export function LibraryPage({ onSelect }: LibraryPageProps) {
  return (
    <div className="space-y-8">
      <PageHeader
        eyebrow="Biblioteca"
        title="Tu colección"
        description="Busca en el catálogo y consulta los títulos que ya tienes en seguimiento."
      />

      <GlobalSearch onSelect={onSelect} />
      <PersonalLibrary onSelect={onSelect} />
    </div>
  );
}
