//! Proveedor de pruebas con vídeo libre de derechos.
//!
//! `MockProvider` implementa el contrato completo en memoria, sin red ni
//! dependencias externas, para validar búsqueda, episodios y fuentes antes de
//! integrar el reproductor. El único medio es *Big Buck Bunny*, de Blender
//! Foundation, distribuido con licencia Creative Commons.

use super::{
    AnimeInfo, AnimeRequest, EpisodeSummary, ExtensionCapability, ExtensionError,
    ExtensionManifest, SearchQuery, SearchResultItem, SourceExtension, StreamRequest, StreamSource,
    SubtitleTrack,
};

/// Identificador del proveedor de pruebas.
pub const MOCK_PROVIDER_ID: &str = "mock-provider";

/// Medio libre de derechos usado por el proveedor de pruebas.
pub const BIG_BUCK_BUNNY_URL: &str =
    "https://test-videos.co.uk/vids/bigbuckbunny/mp4/h264/360/Big_Buck_Bunny_360_10s_1MB.mp4";

const ANIME_ID: &str = "big-buck-bunny";

/// Extensión de pruebas con un catálogo en memoria.
#[derive(Debug, Clone)]
pub struct MockProvider {
    manifest: ExtensionManifest,
}

impl Default for MockProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl MockProvider {
    /// Crea el proveedor con su manifiesto declarado.
    pub fn new() -> Self {
        Self {
            manifest: ExtensionManifest {
                id: MOCK_PROVIDER_ID.to_string(),
                name: "Mock Provider".to_string(),
                version: "1.0.0".to_string(),
                description: Some(
                    "Extensión de pruebas con Big Buck Bunny, vídeo libre de derechos.".to_string(),
                ),
                base_url: "https://download.blender.org".to_string(),
                languages: vec!["en".to_string()],
                capabilities: vec![
                    ExtensionCapability::Search,
                    ExtensionCapability::AnimeInfo,
                    ExtensionCapability::Episodes,
                    ExtensionCapability::StreamSources,
                ],
            },
        }
    }
}

impl SourceExtension for MockProvider {
    fn manifest(&self) -> &ExtensionManifest {
        &self.manifest
    }

    fn search(&self, query: &SearchQuery) -> Result<Vec<SearchResultItem>, ExtensionError> {
        let needle = query.query.trim().to_lowercase();
        let matches = needle.is_empty() || "big buck bunny".contains(&needle);

        if !matches {
            return Ok(Vec::new());
        }

        Ok(vec![SearchResultItem {
            id: ANIME_ID.to_string(),
            title: "Big Buck Bunny".to_string(),
            year: Some(2008),
            cover_url: None,
        }])
    }

    fn anime_info(&self, request: &AnimeRequest) -> Result<AnimeInfo, ExtensionError> {
        if request.anime_id != ANIME_ID {
            return Err(ExtensionError::Failed(format!(
                "título desconocido: {}",
                request.anime_id
            )));
        }

        Ok(AnimeInfo {
            id: ANIME_ID.to_string(),
            title: "Big Buck Bunny".to_string(),
            synopsis: Some(
                "Un conejo bonachón se enfrenta a tres roedores que abusan de los demás animales del bosque."
                    .to_string(),
            ),
            episode_count: Some(1),
            languages: vec!["en".to_string()],
        })
    }

    fn episodes(&self, request: &AnimeRequest) -> Result<Vec<EpisodeSummary>, ExtensionError> {
        if request.anime_id != ANIME_ID {
            return Err(ExtensionError::Failed(format!(
                "título desconocido: {}",
                request.anime_id
            )));
        }

        Ok(vec![EpisodeSummary {
            id: "big-buck-bunny-1".to_string(),
            number: 1,
            title: Some("Big Buck Bunny".to_string()),
            audio_languages: vec!["en".to_string()],
            subtitles: Vec::<SubtitleTrack>::new(),
        }])
    }

    fn stream_sources(&self, request: &StreamRequest) -> Result<Vec<StreamSource>, ExtensionError> {
        if request.anime_id != ANIME_ID {
            return Err(ExtensionError::Failed(format!(
                "título desconocido: {}",
                request.anime_id
            )));
        }

        if request.episode != 1 {
            return Err(ExtensionError::Failed(format!(
                "episodio inexistente: {}",
                request.episode
            )));
        }

        Ok(vec![StreamSource {
            url: BIG_BUCK_BUNNY_URL.to_string(),
            quality: "320x180".to_string(),
            language: "en".to_string(),
            subtitles: Vec::<SubtitleTrack>::new(),
        }])
    }
}
