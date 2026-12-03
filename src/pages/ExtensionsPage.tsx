import { ExtensionBrowserCard } from "../components/ExtensionBrowserCard";
import { ExtensionsCard } from "../components/ExtensionsCard";
import { PageHeader } from "../components/PageHeader";

/** Extensiones: gestor de plugins y explorador de fuentes. */
export function ExtensionsPage() {
  return (
    <div className="space-y-6">
      <PageHeader
        title="Extensiones"
        description="Instala, activa y explora las extensiones que aportan las fuentes de contenido."
      />

      <ExtensionsCard />
      <ExtensionBrowserCard />
    </div>
  );
}
