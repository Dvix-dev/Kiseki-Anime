import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";

import { AppShell } from "./components/AppShell";
import { AnimeDetail } from "./components/AnimeDetail";
import { PlayerBar } from "./components/PlayerBar";
import { UpdateDialog } from "./components/UpdateDialog";
import { ExtensionsPage } from "./pages/ExtensionsPage";
import { HomePage } from "./pages/HomePage";
import { LibraryPage } from "./pages/LibraryPage";
import { SettingsPage } from "./pages/SettingsPage";
import { isDesktopRuntime } from "./services/auth";
import { applyOrientation, fetchOrientationPreference } from "./services/orientation";
import { routeFromHash, type AppRoute } from "./services/navigation";
import { PROGRESS_SAVED_EVENT } from "./services/playerSession";
import { applyThemePreferences, fetchThemePreferences } from "./services/theme";

/**
 * Raíz de la aplicación: enruta por hash entre páginas independientes y monta
 * las capas globales (ficha de anime y aviso de actualizaciones).
 */
export default function App() {
  const [route, setRoute] = useState<AppRoute>(() =>
    typeof window === "undefined" ? "#inicio" : routeFromHash(window.location.hash),
  );
  const [selectedAnime, setSelectedAnime] = useState<number | null>(null);

  useEffect(() => {
    const syncRoute = () => {
      setRoute(routeFromHash(window.location.hash));
      setSelectedAnime(null);
      window.scrollTo({ top: 0, behavior: "auto" });
    };

    window.addEventListener("hashchange", syncRoute);

    return () => window.removeEventListener("hashchange", syncRoute);
  }, []);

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

  useEffect(() => {
    if (!isDesktopRuntime()) {
      return undefined;
    }

    let active = true;
    let unlisten: (() => void) | null = null;

    listen(PROGRESS_SAVED_EVENT, () => {
      window.dispatchEvent(new Event("kiseki:progress-updated"));
    })
      .then((stop) => {
        if (active) {
          unlisten = stop;
        } else {
          stop();
        }
      })
      .catch(() => undefined);

    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  const closeAnime = useCallback(() => setSelectedAnime(null), []);

  const navigate = (target: AppRoute) => {
    if (window.location.hash === target) {
      setRoute(target);
      window.scrollTo({ top: 0, behavior: "auto" });
      return;
    }

    window.location.hash = target;
  };

  return (
    <AppShell route={route} onNavigate={navigate}>
      {route === "#biblioteca" ? (
        <LibraryPage onSelect={setSelectedAnime} />
      ) : route === "#extensiones" ? (
        <ExtensionsPage />
      ) : route === "#ajustes" ? (
        <SettingsPage />
      ) : (
        <HomePage onSelect={setSelectedAnime} />
      )}

      {selectedAnime === null ? null : <AnimeDetail animeId={selectedAnime} onClose={closeAnime} />}

      <PlayerBar />
      <UpdateDialog />
    </AppShell>
  );
}
