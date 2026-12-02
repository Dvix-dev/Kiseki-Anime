//! Kiseki Anime — backend en Rust.
//!
//! La arquitectura mantiene separadas las responsabilidades:
//! - [`player`]: motor de reproducción (libmpv y shaders Anime4K).
//! - [`db`]: capa de persistencia local (SQLite).
//! - [`extensions`]: motor agnóstico de extensiones externas.

pub mod db;
pub mod extensions;
pub mod player;

/// Nombre visible de la aplicación.
pub const APP_NAME: &str = "Kiseki Anime";

/// Versión del backend, tomada del manifiesto de Cargo.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Arranca la aplicación de escritorio.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error al iniciar la ventana de Kiseki Anime");
}
