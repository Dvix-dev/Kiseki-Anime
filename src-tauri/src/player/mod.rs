//! Motor de reproducción de Kiseki Anime.
//!
//! La reproducción la hace un **mpv externo controlado por su canal IPC**
//! (`--input-ipc-server`); la sesión y sus eventos viven en [`ipc`]. Este
//! módulo reúne lo que comparten todos los lanzamientos: los perfiles de
//! calidad, los argumentos de medio y el umbral de auto-tracking.

use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod aniskip;
pub mod external;
pub mod installed;
pub mod ipc;

/// Porcentaje de reproducción a partir del cual el episodio cuenta como visto.
pub const COMPLETION_THRESHOLD: f64 = 0.85;

/// Errores del motor de reproducción y de sus servicios auxiliares.
#[derive(Debug, Error)]
pub enum PlayerError {
    /// Fallo de red al contactar con un servicio del reproductor.
    #[error("error de red del reproductor: {0}")]
    Network(String),
    /// La respuesta no tiene el formato esperado.
    #[error("respuesta inválida del reproductor: {0}")]
    InvalidResponse(String),
    /// El servicio respondió con un estado de error.
    #[error("el reproductor respondió con un error: {0}")]
    Http(String),
    /// No se pudo lanzar el reproductor externo.
    #[error("no se pudo lanzar el reproductor externo: {0}")]
    Launch(String),
}

/// Indica si la posición alcanzada cubre el umbral de finalización.
///
/// mpv informa de la posición en segundos decimales. Una duración
/// desconocida (0) nunca marca el episodio como visto.
pub fn is_mostly_watched(position: f64, duration: f64) -> bool {
    duration > 0.0 && position / duration >= COMPLETION_THRESHOLD
}

/// Argumentos de medio comunes a cualquier mpv: inicio, subtítulo, título y URL.
///
/// Los comparten el motor interno y el lanzamiento directo en un reproductor
/// externo, para que ambos acepten el mismo contrato.
pub fn media_arguments(
    url: &str,
    subtitle_url: Option<&str>,
    title: Option<&str>,
    start_seconds: u64,
) -> Vec<String> {
    let mut args = Vec::new();

    if start_seconds > 0 {
        args.push(format!("--start={start_seconds}"));
    }

    if let Some(subtitle) = subtitle_url
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        args.push(format!("--sub-file={subtitle}"));
    }

    if let Some(title) = title.map(str::trim).filter(|value| !value.is_empty()) {
        args.push(format!("--force-media-title={title}"));
    }

    args.push(url.to_string());
    args
}

/// Perfil de calidad visual seleccionable por el usuario.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum QualityProfile {
    /// Reproducción nativa, sin filtros.
    #[serde(rename = "standard")]
    Standard,
    /// Reescalado 4K con shaders Anime4K.
    #[serde(rename = "kiseki-4k")]
    Kiseki4K,
    /// Anime4K + interpolación nativa de MPV a 60fps.
    #[default]
    #[serde(rename = "kiseki-ultra")]
    KisekiUltra,
    /// VapourSynth + RIFE en GPUs compatibles.
    #[serde(rename = "experimental-ai")]
    ExperimentalAi,
}

impl QualityProfile {
    /// Todos los perfiles disponibles, en el orden de la interfaz.
    pub const ALL: [Self; 4] = [
        Self::Standard,
        Self::Kiseki4K,
        Self::KisekiUltra,
        Self::ExperimentalAi,
    ];

    /// Valor persistido en SQLite y usado por la UI.
    pub const fn setting_value(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Kiseki4K => "kiseki-4k",
            Self::KisekiUltra => "kiseki-ultra",
            Self::ExperimentalAi => "experimental-ai",
        }
    }

    /// Convierte el valor persistido en el perfil correspondiente.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|profile| profile.setting_value() == value)
    }

    /// Etiqueta mostrada en los ajustes del reproductor.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Standard => "Estándar",
            Self::Kiseki4K => "Kiseki 4K (Anime4K)",
            Self::KisekiUltra => "Kiseki Ultra (4K + 60fps)",
            Self::ExperimentalAi => "Experimental (IA)",
        }
    }

    /// Indica si el perfil carga shaders GLSL de Anime4K.
    pub const fn uses_anime4k(self) -> bool {
        matches!(self, Self::Kiseki4K | Self::KisekiUltra)
    }

    /// Indica si el perfil activa interpolación de fotogramas.
    pub const fn targets_60fps(self) -> bool {
        matches!(self, Self::KisekiUltra | Self::ExperimentalAi)
    }
}

/// Argumento `--geometry` para el tamaño de ventana de un perfil de escalado.
///
/// Los perfiles fijan una ventana de entrada estable para escaladores externos
/// como Lossless Scaling o Magpie. `native` y cualquier valor desconocido no
/// añaden restricciones.
pub fn scaling_geometry(size: &str) -> Option<String> {
    let dimensions = match size {
        "720p" => "1280x720",
        "1080p" => "1920x1080",
        "1440p" => "2560x1440",
        "2160p" => "3840x2160",
        _ => return None,
    };

    Some(format!("--geometry={dimensions}"))
}

/// Argumento de `mpv` para aplicar un script de VapourSynth.
///
/// Solo se acepta un archivo `.vpy` existente: el filtro `vapoursynth` de mpv
/// no admite un script ausente y el perfil experimental debe degradar sin
/// romper el arranque. La ruta va con la etiqueta `file=`: sin ella mpv
/// interpreta el valor como su primera opción (`buffered-frames`) y aborta al
/// analizar la línea de comandos.
pub fn vapoursynth_filter(script: Option<&Path>) -> Option<String> {
    script
        .filter(|path| {
            path.is_file() && path.extension().is_some_and(|extension| extension == "vpy")
        })
        .map(|path| format!("--vf=vapoursynth=file={}", path.display()))
}

/// Opciones de `mpv` asociadas a un perfil de calidad.
///
/// Son opciones nativas y válidas de mpv: los perfiles con reescalado usan el
/// escalador de alta calidad y los de 60 fps activan la interpolación. Los
/// shaders GLSL de Anime4K y el filtro de VapourSynth se añaden aparte en
/// [`ipc::playback_args`], solo cuando sus archivos existen.
pub fn mpv_options_for(profile: QualityProfile) -> Vec<String> {
    let mut options = vec!["--vo=gpu".to_string(), "--hwdec=auto-safe".to_string()];

    if profile.uses_anime4k() {
        options.extend([
            "--scale=ewa_lanczossharp".to_string(),
            "--cscale=ewa_lanczossharp".to_string(),
            "--dscale=mitchell".to_string(),
            "--correct-downscaling=yes".to_string(),
            "--linear-downscaling=yes".to_string(),
        ]);
    }

    if profile.targets_60fps() {
        options.extend([
            "--interpolation=yes".to_string(),
            "--tscale=oversample".to_string(),
            "--video-sync=display-resample".to_string(),
        ]);
    }

    options
}
