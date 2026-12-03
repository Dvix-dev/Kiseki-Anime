import { ExtensionBrowserCard } from "../components/ExtensionBrowserCard";
import { ExtensionsCard } from "../components/ExtensionsCard";
import { PageHeader } from "../components/PageHeader";

/** Extensiones: gestor de plugins y explorador de fuentes. */
export function ExtensionsPage() {
  return (
    <div className="space-y-10">
      <PageHeader
        title="Extensiones"
        description="Las fuentes las instalas tú. Kiseki solo las ejecuta: no incluye ni aloja contenido."
      />

      <ExtensionsCard />
      <ExtensionBrowserCard />
    </div>
  );
}
