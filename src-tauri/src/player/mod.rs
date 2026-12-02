//! Motor de reproducción de Kiseki Anime (libmpv + shaders Anime4K).
//!
//! La integración nativa con `libmpv` se implementa en la Fase 3 del roadmap.
//! Este módulo define ya el contrato de perfiles de calidad para que la UI y la
//! capa de persistencia no dependan de la implementación final.

use serde::{Deserialize, Serialize};

/// Perfil de calidad visual seleccionable por el usuario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QualityProfile {
    /// Reproducción nativa, sin filtros.
    #[serde(rename = "standard")]
    Standard,
    /// Reescalado 4K con shaders Anime4K.
    #[serde(rename = "kiseki-4k")]
    Kiseki4K,
    /// Anime4K + interpolación nativa de MPV a 60fps.
    #[serde(rename = "kiseki-ultra")]
    KisekiUltra,
    /// VapourSynth + RIFE en GPUs compatibles.
    #[serde(rename = "experimental-ai")]
    ExperimentalAi,
}

impl QualityProfile {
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

/// Opciones de `mpv` asociadas a un perfil, sin depender todavía de libmpv.
pub fn mpv_options_for(profile: QualityProfile) -> Vec<String> {
    let mut options = vec![match profile {
        QualityProfile::Standard => "--vo=gpu".to_string(),
        QualityProfile::Kiseki4K => "--profile=anime4k-fast".to_string(),
        QualityProfile::KisekiUltra => "--profile=anime4k-hq".to_string(),
        QualityProfile::ExperimentalAi => "--profile=vapoursynth-rife".to_string(),
    }];

    if profile.targets_60fps() {
        options.push("--interpolation=yes".to_string());
        options.push("--tscale=oversample".to_string());
    }

    options
}
