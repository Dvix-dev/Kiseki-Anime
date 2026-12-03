import { useEffect } from "react";

import { AppShell } from "./components/AppShell";
import { HomePage } from "./pages/HomePage";
import { UpdateDialog } from "./components/UpdateDialog";
import { applyOrientation, fetchOrientationPreference } from "./services/orientation";
import { applyThemePreferences, fetchThemePreferences } from "./services/theme";

/**
 * Raíz de la aplicación: la capa de presentación solo compone páginas dentro
 * del armazón común (`AppShell`). La lógica vive en `services` y `types`.
 */
export default function App() {
  useEffect(() => {
    let active = true;

    fetchThemePreferences()
      .then((preferences) => {
        if (active) {
          applyThemePreferences(preferences);
        }
      })
      .catch(() => undefined);

    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    let active = true;

    fetchOrientationPreference()
      .then((preference) => {
        if (active) {
          void applyOrientation(preference);
        }
      })
      .catch(() => undefined);

    return () => {
      active = false;
    };
  }, []);

  return (
    <AppShell>
      <HomePage />
      <UpdateDialog />
    </AppShell>
  );
}
