//! Delegación de la reproducción a reproductores externos en móvil.
//!
//! En Android no hay motor propio: el episodio se entrega al reproductor que el
//! usuario tenga instalado (VLC, mpv-android, MX Player, svPlayer…) mediante un
//! `Intent` del sistema. El puente lo pone un plugin Kotlin registrado al
//! arrancar, y el frontend lo invoca a través del comando de app
//! [`crate::external_player_play_android`].
//!
//! iOS queda pendiente: allí el equivalente son los URL Schemes y
//! `UIDocumentInteractionController`.

use serde::Serialize;
use tauri::{AppHandle, Runtime};

use crate::player::external::ExternalPlaybackRequest;

/// Nombre del plugin de Tauri que habla con el código Android.
pub const ANDROID_PLUGIN_NAME: &str = "external-player";

/// Paquete Kotlin declarado en el proyecto Android.
pub const ANDROID_PLUGIN_IDENTIFIER: &str = "com.kiseki.anime";

/// Clase Kotlin que implementa el selector de reproductores.
pub const ANDROID_PLUGIN_CLASS: &str = "ExternalPlayerPlugin";

/// Comando del plugin Kotlin que abre el selector.
pub const ANDROID_PLAY_COMMAND: &str = "play";

/// Argumentos que recibe el plugin Kotlin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AndroidPlayArgs {
    /// URL del medio.
    pub url: String,
    /// Título del episodio; los reproductores lo muestran en sus controles.
    pub title: Option<String>,
    /// Subtítulo externo opcional.
    pub subtitle_url: Option<String>,
    /// Segundo desde el que empezar.
    pub start_seconds: u64,
}

impl AndroidPlayArgs {
    /// Traduce la petición del frontend a los extras del intent.
    ///
    /// Un título o un subtítulo en blanco se descartan para no enviar extras
    /// vacíos que algunos reproductores interpretan como pistas sin ruta.
    pub fn from_request(request: &ExternalPlaybackRequest) -> Self {
        Self {
            url: request.url.clone(),
            title: non_empty(request.title.as_deref()),
            subtitle_url: non_empty(request.subtitle_url.as_deref()),
            start_seconds: request.start_seconds,
        }
    }
}

fn non_empty(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// Error al delegar en el reproductor del sistema.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum MobilePlayError {
    /// La plataforma actual no tiene selector nativo.
    #[cfg_attr(target_os = "android", allow(dead_code))]
    #[error("el selector de reproductores solo está disponible en Android")]
    Unsupported,
    /// El plugin Kotlin no se registró al arrancar.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    #[error("el lanzador de Android no está registrado")]
    NotRegistered,
    /// El sistema rechazó la apertura.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    #[error("no se pudo abrir el reproductor: {0}")]
    Native(String),
}

/// Abre el medio en el selector de reproductores del sistema.
///
/// Fuera de Android devuelve [`MobilePlayError::Unsupported`]: el escritorio
/// usa [`crate::player::external::launch_external_player`] con la ruta
/// configurada del reproductor.
pub fn play<R: Runtime>(
    app: &AppHandle<R>,
    request: &ExternalPlaybackRequest,
) -> Result<(), MobilePlayError> {
    #[cfg(target_os = "android")]
    {
        android::play(app, request)
    }

    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, request);
        Err(MobilePlayError::Unsupported)
    }
}

#[cfg(target_os = "android")]
pub use android::external_player_plugin;

#[cfg(target_os = "android")]
mod android {
    use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
    use tauri::{AppHandle, Manager, Runtime};

    use super::{AndroidPlayArgs, MobilePlayError};
    use crate::player::external::ExternalPlaybackRequest;

    /// Handle del plugin Kotlin guardado en el estado de la app.
    struct AndroidPlayerHandle<R: Runtime>(PluginHandle<R>);

    /// Registra el plugin que delega en el selector de reproductores.
    pub fn external_player_plugin<R: Runtime>() -> TauriPlugin<R> {
        Builder::new(super::ANDROID_PLUGIN_NAME)
            .setup(|app, api| {
                let handle = api
                    .register_android_plugin(
                        super::ANDROID_PLUGIN_IDENTIFIER,
                        super::ANDROID_PLUGIN_CLASS,
                    )
                    .map_err(|error| error.to_string())?;

                app.manage(AndroidPlayerHandle(handle));

                Ok(())
            })
            .build()
    }

    /// Envía la petición al plugin Kotlin y espera su respuesta.
    pub(super) fn play<R: Runtime>(
        app: &AppHandle<R>,
        request: &ExternalPlaybackRequest,
    ) -> Result<(), MobilePlayError> {
        let state = app
            .try_state::<AndroidPlayerHandle<R>>()
            .ok_or(MobilePlayError::NotRegistered)?;

        state
            .0
            .run_mobile_plugin::<serde_json::Value>(
                super::ANDROID_PLAY_COMMAND,
                AndroidPlayArgs::from_request(request),
            )
            .map(|_| ())
            .map_err(|error| MobilePlayError::Native(error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> ExternalPlaybackRequest {
        ExternalPlaybackRequest {
            url: "https://example.test/episode.mp4".to_string(),
            subtitle_url: Some("https://example.test/episode.es.vtt".to_string()),
            title: Some("Big Buck Bunny · Episodio 1".to_string()),
            start_seconds: 95,
        }
    }

    #[test]
    fn copia_la_peticion_a_los_extras_del_intent() {
        let args = AndroidPlayArgs::from_request(&request());

        assert_eq!(args.url, "https://example.test/episode.mp4");
        assert_eq!(args.title.as_deref(), Some("Big Buck Bunny · Episodio 1"));
        assert_eq!(
            args.subtitle_url.as_deref(),
            Some("https://example.test/episode.es.vtt")
        );
        assert_eq!(args.start_seconds, 95);
    }

    #[test]
    fn descarta_titulo_y_subtitulo_vacios() {
        let mut request = request();
        request.title = Some("   ".to_string());
        request.subtitle_url = Some(String::new());

        let args = AndroidPlayArgs::from_request(&request);

        assert_eq!(args.title, None);
        assert_eq!(args.subtitle_url, None);
    }

    #[test]
    fn serializa_los_campos_en_camel_case() {
        let json = serde_json::to_value(AndroidPlayArgs::from_request(&request()))
            .expect("los argumentos del plugin deben serializarse");

        assert_eq!(json["subtitleUrl"], "https://example.test/episode.es.vtt");
        assert_eq!(json["startSeconds"], 95);
    }

    #[test]
    fn fuera_de_android_el_selector_no_existe() {
        assert_eq!(
            MobilePlayError::Unsupported.to_string(),
            "el selector de reproductores solo está disponible en Android"
        );
    }
}
