//! Tests del contrato estándar de extensiones de fuentes.

use kiseki_anime_lib::extensions::{
    AnimeInfo, AnimeRequest, EpisodeSummary, ExtensionCapability, ExtensionError,
    ExtensionManifest, SearchQuery, SearchResultItem, SourceExtension, StreamRequest, StreamSource,
    SubtitleFormat, SubtitleTrack,
};

struct MockExtension {
    manifest: ExtensionManifest,
}

impl SourceExtension for MockExtension {
    fn manifest(&self) -> &ExtensionManifest {
        &self.manifest
    }

    fn search(&self, query: &SearchQuery) -> Result<Vec<SearchResultItem>, ExtensionError> {
        if query.query.trim().is_empty() {
            return Err(ExtensionError::Failed("consulta vacía".to_string()));
        }

        Ok(vec![SearchResultItem {
            id: "bbb".to_string(),
            title: "Big Buck Bunny".to_string(),
            year: Some(2008),
            cover_url: None,
        }])
    }

    fn anime_info(&self, request: &AnimeRequest) -> Result<AnimeInfo, ExtensionError> {
        Ok(AnimeInfo {
            id: request.anime_id.clone(),
            title: "Big Buck Bunny".to_string(),
            synopsis: Some("Un conejo y sus amigos.".to_string()),
            episode_count: Some(1),
            languages: vec![request.language.clone()],
        })
    }

    fn episodes(&self, request: &AnimeRequest) -> Result<Vec<EpisodeSummary>, ExtensionError> {
        Ok(vec![EpisodeSummary {
            id: format!("{}-1", request.anime_id),
            number: 1,
            title: Some("Piloto".to_string()),
            audio_languages: vec!["en".to_string()],
            subtitles: vec![SubtitleTrack {
                url: "https://example.com/sub.es.srt".to_string(),
                language: "es".to_string(),
                format: SubtitleFormat::Srt,
            }],
        }])
    }

    fn stream_sources(&self, request: &StreamRequest) -> Result<Vec<StreamSource>, ExtensionError> {
        Ok(vec![StreamSource {
            url: format!(
                "https://example.com/{}/{}",
                request.anime_id, request.episode
            ),
            quality: "1080p".to_string(),
            language: request.audio_language.clone(),
            subtitles: Vec::new(),
        }])
    }
}

fn mock_extension() -> MockExtension {
    MockExtension {
        manifest: ExtensionManifest {
            id: "mock-provider".to_string(),
            name: "Mock Provider".to_string(),
            version: "1.0.0".to_string(),
            description: Some("Proveedor de pruebas".to_string()),
            base_url: "https://example.com".to_string(),
            languages: vec!["es".to_string(), "en".to_string()],
            capabilities: vec![
                ExtensionCapability::Search,
                ExtensionCapability::AnimeInfo,
                ExtensionCapability::Episodes,
                ExtensionCapability::StreamSources,
            ],
        },
    }
}

#[test]
fn contract_is_object_safe_and_covers_every_capability() {
    let extension: Box<dyn SourceExtension> = Box::new(mock_extension());

    let results = extension
        .search(&SearchQuery {
            query: "bunny".to_string(),
            language: "es".to_string(),
        })
        .expect("búsqueda");

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].title, "Big Buck Bunny");

    let info = extension
        .anime_info(&AnimeRequest {
            anime_id: "bbb".to_string(),
            language: "es".to_string(),
        })
        .expect("ficha");
    assert_eq!(info.episode_count, Some(1));

    let episodes = extension
        .episodes(&AnimeRequest {
            anime_id: "bbb".to_string(),
            language: "es".to_string(),
        })
        .expect("episodios");
    assert_eq!(episodes[0].subtitles[0].format, SubtitleFormat::Srt);

    let sources = extension
        .stream_sources(&StreamRequest {
            anime_id: "bbb".to_string(),
            episode: 1,
            audio_language: "en".to_string(),
            subtitle_languages: vec!["es".to_string()],
        })
        .expect("fuentes");
    assert_eq!(sources[0].url, "https://example.com/bbb/1");
}

#[test]
fn empty_search_reports_the_extension_error() {
    let extension = mock_extension();

    let result = extension.search(&SearchQuery {
        query: "  ".to_string(),
        language: "es".to_string(),
    });

    assert!(matches!(result, Err(ExtensionError::Failed(message)) if message == "consulta vacía"));
}

#[test]
fn contract_types_serialize_in_camel_case() {
    let source = StreamSource {
        url: "https://example.com/stream.mp4".to_string(),
        quality: "4K".to_string(),
        language: "es".to_string(),
        subtitles: vec![SubtitleTrack {
            url: "https://example.com/sub.ass".to_string(),
            language: "es".to_string(),
            format: SubtitleFormat::Ass,
        }],
    };

    let value = serde_json::to_value(&source).expect("json");

    assert_eq!(value["url"], "https://example.com/stream.mp4");
    assert_eq!(value["subtitles"][0]["format"], "ass");

    let item = SearchResultItem {
        id: "bbb".to_string(),
        title: "Big Buck Bunny".to_string(),
        year: Some(2008),
        cover_url: Some("https://example.com/cover.jpg".to_string()),
    };

    let value = serde_json::to_value(&item).expect("json");

    assert_eq!(value["coverUrl"], "https://example.com/cover.jpg");
}
