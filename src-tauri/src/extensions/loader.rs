//! Carga de manifiestos de extensiones desde un archivo local o una URL.
//!
//! El cargador valida el manifiesto antes de registrarlo y limita su tamaño
//! para no aceptar descargas arbitrarias. El núcleo solo guarda el manifiesto:
//! nunca ejecuta código de la extensión ni aloja su contenido.

use std::path::Path;
use std::time::Duration;

use crate::db::{Database, InstalledExtension};

use super::{validate_manifest, ExtensionError, ExtensionManifest};

/// Tamaño máximo aceptado para un manifiesto (256 KiB).
pub const MAX_MANIFEST_BYTES: usize = 256 * 1024;

/// Instala manifiestos de extensiones en la base de datos local.
#[derive(Debug, Clone)]
pub struct ManifestLoader {
    http: reqwest::blocking::Client,
}

impl Default for ManifestLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl ManifestLoader {
    /// Cargador con el tiempo de espera por defecto para manifiestos remotos.
    pub fn new() -> Self {
        let http = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .unwrap_or_default();

        Self { http }
    }

    /// Lee y valida un manifiesto local.
    pub fn read_file(path: impl AsRef<Path>) -> Result<ExtensionManifest, ExtensionError> {
        let path = path.as_ref();
        let metadata = std::fs::metadata(path).map_err(|error| {
            ExtensionError::Failed(format!("no se pudo leer {}: {error}", path.display()))
        })?;

        if metadata.len() as usize > MAX_MANIFEST_BYTES {
            return Err(ExtensionError::Failed(format!(
                "el manifiesto supera {} bytes",
                MAX_MANIFEST_BYTES
            )));
        }

        let contents = std::fs::read_to_string(path).map_err(|error| {
            ExtensionError::Failed(format!("no se pudo leer {}: {error}", path.display()))
        })?;

        parse_manifest(&contents)
    }

    /// Descarga y valida un manifiesto remoto.
    pub fn read_url(&self, url: &str) -> Result<ExtensionManifest, ExtensionError> {
        validate_manifest_url(url)?;

        let response = self.http.get(url).send().map_err(|error| {
            ExtensionError::Failed(format!("no se pudo descargar el manifiesto: {error}"))
        })?;

        if !response.status().is_success() {
            return Err(ExtensionError::Failed(format!(
                "el manifiesto respondió con estado {}",
                response.status()
            )));
        }

        let body = response.text().map_err(|error| {
            ExtensionError::Failed(format!("no se pudo leer el manifiesto: {error}"))
        })?;

        if body.len() > MAX_MANIFEST_BYTES {
            return Err(ExtensionError::Failed(format!(
                "el manifiesto supera {} bytes",
                MAX_MANIFEST_BYTES
            )));
        }

        parse_manifest(&body)
    }

    /// Instala una extensión desde un manifiesto local.
    pub fn install_file(
        &self,
        database: &Database,
        path: impl AsRef<Path>,
    ) -> Result<InstalledExtension, ExtensionError> {
        let manifest = Self::read_file(path)?;

        register(database, manifest, None)
    }

    /// Instala o actualiza una extensión desde su manifiesto remoto.
    pub fn install_url(
        &self,
        database: &Database,
        url: &str,
    ) -> Result<InstalledExtension, ExtensionError> {
        let manifest = self.read_url(url)?;

        register(database, manifest, Some(url.to_string()))
    }
}

fn parse_manifest(contents: &str) -> Result<ExtensionManifest, ExtensionError> {
    let manifest: ExtensionManifest = serde_json::from_str(contents).map_err(|error| {
        ExtensionError::Failed(format!("el manifiesto no es un JSON válido: {error}"))
    })?;

    validate_manifest(&manifest)?;

    Ok(manifest)
}

fn validate_manifest_url(url: &str) -> Result<(), ExtensionError> {
    let parsed = url::Url::parse(url).map_err(|error| {
        ExtensionError::Failed(format!("la URL del manifiesto no es válida: {error}"))
    })?;

    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(ExtensionError::Failed(format!(
            "el manifiesto debe servirse por http(s): {url}"
        )));
    }

    Ok(())
}

fn register(
    database: &Database,
    manifest: ExtensionManifest,
    manifest_url: Option<String>,
) -> Result<InstalledExtension, ExtensionError> {
    let manifest_json = serde_json::to_string(&manifest).map_err(|error| {
        ExtensionError::Failed(format!("no se pudo guardar el manifiesto: {error}"))
    })?;

    let extension = InstalledExtension {
        id: manifest.id,
        name: manifest.name,
        version: manifest.version,
        manifest_url,
        manifest_json: Some(manifest_json),
        enabled: true,
        installed_at: String::new(),
    };

    database
        .install_extension(&extension)
        .map_err(|error| ExtensionError::Failed(error.to_string()))?;

    Ok(extension)
}
