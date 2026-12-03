import { ContinueWatching } from "../components/ContinueWatching";
import { GlobalSearch } from "../components/GlobalSearch";
import { PageHeader } from "../components/PageHeader";
import { PersonalLibrary } from "../components/PersonalLibrary";

interface LibraryPageProps {
  onSelect: (animeId: number) => void;
}

/** Biblioteca: progreso local, búsqueda en el catálogo y sincronización. */
export function LibraryPage({ onSelect }: LibraryPageProps) {
  return (
    <div className="space-y-10">
      <PageHeader
        title="Biblioteca"
        description="Tu progreso guardado en local, la búsqueda en el catálogo y la sincronización con tus cuentas."
      />

      <PersonalLibrary onSelect={onSelect} />
      <GlobalSearch onSelect={onSelect} />
      <ContinueWatching />
    </div>
  );
}
