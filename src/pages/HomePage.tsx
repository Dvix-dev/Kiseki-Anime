import { useState } from "react";

import { AiringNow } from "../components/AiringNow";
import { BackupCard } from "../components/BackupCard";
import { AnimeDetail } from "../components/AnimeDetail";
import { ContinueWatching } from "../components/ContinueWatching";
import { DeviceCard } from "../components/DeviceCard";
import { ExtensionBrowserCard } from "../components/ExtensionBrowserCard";
import { ExternalPlayerCard } from "../components/ExternalPlayerCard";
import { ExtensionsCard } from "../components/ExtensionsCard";
import { GlobalSearch } from "../components/GlobalSearch";
import { LanguageCard } from "../components/LanguageCard";
import { PersonalLibrary } from "../components/PersonalLibrary";
import { PlaybackProfileCard } from "../components/PlaybackProfileCard";
import { ThemeCard } from "../components/ThemeCard";
import { UpdateCard } from "../components/UpdateCard";
import { TrackingCard } from "../components/TrackingCard";
import { APP_METADATA, STACK_LAYERS } from "../config";
import { TRACKING_PROVIDERS } from "../services/tracking";

/** Pantalla de inicio: seguimiento, biblioteca, catálogo y ficha de detalle. */
export function HomePage() {
  const [selectedAnime, setSelectedAnime] = useState<number | null>(null);

  return (
    <div className="space-y-6">
      <section id="inicio" className="space-y-2">
        <h1 className="text-3xl font-semibold text-white">Bienvenido a Kiseki Anime</h1>
        <p className="max-w-2xl text-sm text-slate-400">
          Cliente de código abierto, ultraligero y multiplataforma para disfrutar del anime en 4K
          reescalado y 60fps, con sincronización total y arquitectura 100% agnóstica.
        </p>
      </section>

      <section className="grid gap-4 md:grid-cols-3">
        {STACK_LAYERS.map((layer) => (
          <article key={layer.title} className="card">
            <p className="text-xs uppercase tracking-widest text-slate-500">{layer.title}</p>
            <p className="mt-2 text-base font-medium text-white">{layer.value}</p>
            <p className="mt-1 text-sm text-slate-400">{layer.detail}</p>
          </article>
        ))}
      </section>

      {selectedAnime === null ? null : (
        <AnimeDetail animeId={selectedAnime} onClose={() => setSelectedAnime(null)} />
      )}

      <ContinueWatching />

      <div id="biblioteca">
        <PersonalLibrary onSelect={setSelectedAnime} />
      </div>

      <AiringNow onSelect={setSelectedAnime} />

      <GlobalSearch onSelect={setSelectedAnime} />

      <PlaybackProfileCard />

      <div id="ajustes" className="space-y-6">
        <LanguageCard />
        <ThemeCard />
        <DeviceCard />
        <ExternalPlayerCard />
        <UpdateCard />
      </div>

      <BackupCard />

      <div id="extensiones" className="space-y-6">
        <ExtensionsCard />
        <ExtensionBrowserCard />
      </div>

      {TRACKING_PROVIDERS.map((provider) => (
        <TrackingCard key={provider.id} provider={provider} />
      ))}

      <section className="card">
        <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">
          Estado de la fase
        </h2>
        <p className="mt-2 text-sm text-slate-300">
          {APP_METADATA.name} v{APP_METADATA.version} · {APP_METADATA.phase}
        </p>
        <p className="mt-1 text-xs text-slate-500">{APP_METADATA.engineStatus}</p>
      </section>
    </div>
  );
}
