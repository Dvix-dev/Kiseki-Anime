import { useCallback, useEffect, useState } from "react";

import { fetchLocalProgress } from "../services/library";
import type { AnimeProgress } from "../types";

/** Progreso local compartido por las tarjetas de Inicio. */
export interface LocalProgressState {
  items: AnimeProgress[] | null;
  error: string | null;
}

/** Carga el progreso local y lo refresca cuando cambia desde la ficha. */
export function useLocalProgress(): LocalProgressState {
  const [items, setItems] = useState<AnimeProgress[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(() => {
    fetchLocalProgress()
      .then(setItems)
      .catch((cause: unknown) => {
        setError(cause instanceof Error ? cause.message : String(cause));
      });
  }, []);

  useEffect(() => {
    load();

    const handleUpdate = () => load();

    window.addEventListener("kiseki:progress-updated", handleUpdate);

    return () => window.removeEventListener("kiseki:progress-updated", handleUpdate);
  }, [load]);

  return { items, error };
}
