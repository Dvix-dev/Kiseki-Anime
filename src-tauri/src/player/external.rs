//! Lanzador de reproductores externos de escritorio.
//!
//! El núcleo no reproduce por sí mismo en esta fase: entrega la URL resuelta
//! por una extensión al reproductor que el usuario tenga instalado, con
//! argumentos compatibles con mpv (`--start`, `--sub-file`,
//! `--force-media-title`).

use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

use super::PlayerError;

/// Datos necesarios para abrir un medio en un reproductor externo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalPlaybackRequest {
    /// URL del medio resuelta por una extensión.
    pub url: String,
    /// Subtítulo opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle_url: Option<String>,
    /// Título mostrado por el reproductor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Segundo desde el que empezar.
    #[serde(default)]
    pub start_seconds: u64,
}

impl ExternalPlaybackRequest {
    /// Crea una petición desde el inicio del medio.
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            subtitle_url: None,
            title: None,
            start_seconds: 0,
        }
    }
}

/// Argumentos de línea de comandos para el reproductor externo.
pub fn external_player_args(request: &ExternalPlaybackRequest) -> Vec<String> {
    let mut args = Vec::new();

    if request.start_seconds > 0 {
        args.push(format!("--start={}", request.start_seconds));
    }

    if let Some(subtitle) = request.subtitle_url.as_deref().map(str::trim) {
        if !subtitle.is_empty() {
            args.push(format!("--sub-file={subtitle}"));
        }
    }

    if let Some(title) = request.title.as_deref().map(str::trim) {
        if !title.is_empty() {
            args.push(format!("--force-media-title={title}"));
        }
    }

    args.push(request.url.clone());
    args
}

/// Lanza el reproductor externo y devuelve el PID del proceso.
///
/// La ruta debe apuntar a un ejecutable existente. El proceso se espera en un
/// hilo aparte para no bloquear el backend hasta que el usuario lo cierre.
pub fn launch_external_player(
    path: &str,
    request: &ExternalPlaybackRequest,
) -> Result<u32, PlayerError> {
    if request.url.trim().is_empty() {
        return Err(PlayerError::Launch(
            "la URL del medio está vacía".to_string(),
        ));
    }

    if !Path::new(path).is_file() {
        return Err(PlayerError::Launch(format!(
            "el reproductor no existe: {path}"
        )));
    }

    let child = Command::new(path)
        .args(external_player_args(request))
        .spawn()
        .map_err(|error| PlayerError::Launch(error.to_string()))?;

    let pid = child.id();

    std::thread::spawn(move || {
        let mut child = child;
        let _ = child.wait();
    });

    Ok(pid)
}
