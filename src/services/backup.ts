import { invoke } from "@tauri-apps/api/core";

import { isDesktopRuntime } from "./auth";

/** Resumen de los datos exportados o importados. */
export interface BackupSummary {
  settings: number;
  progress: number;
  extensions: number;
}

/** Nombre sugerido para una copia fechada. */
export function defaultBackupFileName(date: Date = new Date()): string {
  return `kiseki-backup-${date.toISOString().slice(0, 10)}.json`;
}

function requireDesktop(): void {
  if (!isDesktopRuntime()) {
    throw new Error("Las copias de seguridad requieren la app de escritorio");
  }
}

/** Escribe una copia de seguridad en la ruta indicada. */
export async function exportBackup(path: string): Promise<BackupSummary> {
  requireDesktop();

  return invoke<BackupSummary>("backup_export", { path });
}

/** Fusiona una copia de seguridad con los datos actuales. */
export async function importBackup(path: string): Promise<BackupSummary> {
  requireDesktop();

  return invoke<BackupSummary>("backup_import", { path });
}
