//! Motor de reproducción de Kiseki Anime (libmpv + shaders Anime4K).
//!
//! La integración nativa con `libmpv` se implementa en la Fase 3 del roadmap.
//! Este módulo define ya el contrato de perfiles de calidad y la lógica de
//! auto-tracking para que la UI y la persistencia no dependan de la
//! implementación final.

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
/// Una duración desconocida (0) nunca marca el episodio como visto.
pub fn is_watched(position_seconds: u64, duration_seconds: u64) -> bool {
    duration_seconds > 0
        && position_seconds as f64 / duration_seconds as f64 >= COMPLETION_THRESHOLD
}

/// Variante con segundos decimales, para la posición que informa mpv.
pub fn is_mostly_watched(position: f64, duration: f64) -> bool {
    duration > 0.0 && position / duration >= COMPLETION_THRESHOLD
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

/// Petición de reproducción emitida por la UI hacia el motor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaybackRequest {
    /// URL de la fuente resuelta por una extensión externa.
    pub url: String,
    /// Subtítulo opcional asociado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle_url: Option<String>,
    /// Segundo desde el que reanudar la reproducción.
    #[serde(default)]
    pub start_seconds: u64,
    /// Perfil de calidad visual.
    pub profile: QualityProfile,
}

impl PlaybackRequest {
    /// Crea una petición de reproducción desde el inicio del episodio.
    pub fn new(url: impl Into<String>, profile: QualityProfile) -> Self {
        Self {
            url: url.into(),
            subtitle_url: None,
            start_seconds: 0,
            profile,
        }
    }
}

/// Opciones de `mpv` asociadas a un perfil de calidad.
///
/// Son opciones nativas y válidas de mpv: los perfiles con reescalado usan el
/// escalador de alta calidad y los de 60 fps activan la interpolación. Los
/// shaders GLSL de Anime4K se cargarán desde su propia carpeta cuando el
/// usuario los aporte; hasta entonces no se inventan nombres de perfil que mpv
/// rechazaría al arrancar.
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
