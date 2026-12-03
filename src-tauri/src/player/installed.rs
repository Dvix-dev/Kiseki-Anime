//! Detección de reproductores compatibles con mpv instalados en el sistema.
//!
//! La app lanza el reproductor con argumentos de mpv (`--start`, `--sub-file`,
//! `--force-media-title`), así que solo se ofrecen binarios que aceptan ese
//! contrato: `mpv` y `mpv.net`. Cualquier otro ejecutable se puede elegir a
//! mano con el diálogo del sistema.

use std::env;
use std::path::PathBuf;

use serde::Serialize;

/// Ejecutables aceptados y su nombre visible.
const CANDIDATES: [(&str, &str); 3] = [
    ("mpv.exe", "mpv"),
    ("mpv", "mpv"),
    ("mpvnet.exe", "mpv.net"),
];

/// Reproductor detectado en el equipo del usuario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledPlayer {
    /// Nombre visible del reproductor.
    pub name: String,
    /// Ruta del ejecutable.
    pub path: String,
}

/// Carpetas donde se busca un reproductor: `PATH`, instalaciones habituales y
/// la carpeta del propio ejecutable (para copias portables).
pub fn search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    if let Some(path) = env::var_os("PATH") {
        dirs.extend(env::split_paths(&path));
    }

    dirs.extend(common_install_dirs());

    if let Ok(executable) = env::current_exe() {
        if let Some(parent) = executable.parent() {
            dirs.push(parent.to_path_buf());
        }
    }

    dirs
}

/// Rutas de instalación habituales según el sistema operativo.
fn common_install_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    if cfg!(windows) {
        for variable in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            let Some(base) = env::var_os(variable) else {
                continue;
            };
            let base = PathBuf::from(base);
            dirs.push(base.join("mpv"));
            dirs.push(base.join("mpv.net"));
            dirs.push(base.join("Programs").join("mpv"));
            dirs.push(base.join("Programs").join("mpv.net"));
        }
    } else if cfg!(target_os = "macos") {
        dirs.push(PathBuf::from("/Applications/mpv.app/Contents/MacOS"));
        dirs.push(PathBuf::from("/opt/homebrew/bin"));
        dirs.push(PathBuf::from("/usr/local/bin"));
    } else {
        dirs.push(PathBuf::from("/usr/bin"));
        dirs.push(PathBuf::from("/usr/local/bin"));
        dirs.push(PathBuf::from("/snap/bin"));
    }

    dirs
}

/// Busca reproductores en las carpetas indicadas, sin repetir rutas.
pub fn discover_players(dirs: &[PathBuf]) -> Vec<InstalledPlayer> {
    let mut players: Vec<InstalledPlayer> = Vec::new();
    let mut seen: Vec<PathBuf> = Vec::new();

    for dir in dirs {
        for (file, label) in CANDIDATES {
            let candidate = dir.join(file);
            if !candidate.is_file() {
                continue;
            }

            let identity = candidate
                .canonicalize()
                .unwrap_or_else(|_| candidate.clone());

            if seen.contains(&identity) {
                continue;
            }

            seen.push(identity);
            players.push(InstalledPlayer {
                name: label.to_string(),
                path: candidate.to_string_lossy().into_owned(),
            });
        }
    }

    players
}
