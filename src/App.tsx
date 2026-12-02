import { AppShell } from "./components/AppShell";
import { HomePage } from "./pages/HomePage";

/**
 * Raíz de la aplicación: la capa de presentación solo compone páginas dentro
 * del armazón común (`AppShell`). La lógica vive en `services` y `types`.
 */
export default function App() {
  return (
    <AppShell>
      <HomePage />
    </AppShell>
  );
}
