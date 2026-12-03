import type { ReactNode } from "react";

import { BackupCard } from "../components/BackupCard";
import { DeviceCard } from "../components/DeviceCard";
import { ExternalPlayerCard } from "../components/ExternalPlayerCard";
import { LanguageCard } from "../components/LanguageCard";
import { PageHeader } from "../components/PageHeader";
import { PlaybackProfileCard } from "../components/PlaybackProfileCard";
import { PlaybackWindowCard } from "../components/PlaybackWindowCard";
import { ThemeCard } from "../components/ThemeCard";
import { TrackingCard } from "../components/TrackingCard";
import { UpdateCard } from "../components/UpdateCard";
import { VapourSynthCard } from "../components/VapourSynthCard";
import { TRACKING_PROVIDERS } from "../services/tracking";

interface SettingsSectionProps {
  title: string;
  description: string;
  children: ReactNode;
}

function SettingsSection({ title, description, children }: SettingsSectionProps) {
  return (
    <section className="space-y-5">
      <div className="flex flex-wrap items-baseline justify-between gap-x-8 gap-y-1">
        <h2 className="subhead">{title}</h2>
        <p className="text-[12px] text-slate-500">{description}</p>
      </div>

      <div className="grid gap-4 xl:grid-cols-2">{children}</div>
    </section>
  );
}

/** Ajustes: apariencia, reproducción, cuentas, actualizaciones y copias. */
export function SettingsPage() {
  return (
    <div className="space-y-12">
      <PageHeader
        title="Ajustes"
        description="Cuentas, reproducción, apariencia y copias de seguridad. Todo se guarda en tu equipo."
      />

      <SettingsSection title="Cuentas" description="Client ID, secreto y sesión de cada proveedor">
        {TRACKING_PROVIDERS.map((provider) => (
          <TrackingCard key={provider.id} provider={provider} />
        ))}
      </SettingsSection>

      <SettingsSection
        title="Reproducción"
        description="Perfil de calidad, reproductor y pistas de idioma"
      >
        <PlaybackProfileCard />
        <PlaybackWindowCard />
        <VapourSynthCard />
        <ExternalPlayerCard />
        <LanguageCard />
      </SettingsSection>

      <SettingsSection title="Apariencia" description="Tema, acento y pantalla móvil">
        <ThemeCard />
        <DeviceCard />
      </SettingsSection>

      <SettingsSection title="Aplicación" description="Actualizaciones y copias de seguridad">
        <UpdateCard />
        <BackupCard />
      </SettingsSection>
    </div>
  );
}
