import { BackupCard } from "../components/BackupCard";
import { DeviceCard } from "../components/DeviceCard";
import { ExternalPlayerCard } from "../components/ExternalPlayerCard";
import { LanguageCard } from "../components/LanguageCard";
import { PageHeader } from "../components/PageHeader";
import { PlaybackProfileCard } from "../components/PlaybackProfileCard";
import { ThemeCard } from "../components/ThemeCard";
import { TrackingCard } from "../components/TrackingCard";
import { UpdateCard } from "../components/UpdateCard";
import { TRACKING_PROVIDERS } from "../services/tracking";

/** Ajustes: apariencia, reproducción, cuentas, actualizaciones y copias. */
export function SettingsPage() {
  return (
    <div className="space-y-6">
      <PageHeader
        title="Ajustes"
        description="Configura la apariencia, el reproductor, tus cuentas de tracking y las copias de seguridad."
      />

      <section className="space-y-4">
        <h2 className="text-sm font-semibold uppercase tracking-widest text-slate-500">Cuentas</h2>

        {TRACKING_PROVIDERS.map((provider) => (
          <TrackingCard key={provider.id} provider={provider} />
        ))}
      </section>

      <PlaybackProfileCard />
      <LanguageCard />
      <ThemeCard />
      <DeviceCard />
      <ExternalPlayerCard />
      <UpdateCard />
      <BackupCard />
    </div>
  );
}
