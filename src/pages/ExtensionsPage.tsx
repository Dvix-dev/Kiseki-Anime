import { ExtensionBrowserCard } from "../components/ExtensionBrowserCard";
import { ExtensionsCard } from "../components/ExtensionsCard";
import { PageHeader } from "../components/PageHeader";

/** Extensiones: gestor de plugins y explorador de fuentes. */
export function ExtensionsPage() {
  return (
    <div className="space-y-8">
      <PageHeader
        eyebrow="Extensiones"
        title="Fuentes que tú aportas"
        description="Instala, activa y explora las extensiones externas que resuelven las fuentes de contenido."
      />

      <ExtensionsCard />
      <ExtensionBrowserCard />
    </div>
  );
}
