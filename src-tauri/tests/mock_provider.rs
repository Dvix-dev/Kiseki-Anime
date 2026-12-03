//! Tests del proveedor de pruebas con vídeo libre de derechos.

use kiseki_anime_lib::extensions::{
    validate_manifest, AnimeRequest, ExtensionError, MockProvider, SearchQuery, SourceExtension,
    StreamRequest, BIG_BUCK_BUNNY_URL, MOCK_PROVIDER_ID,
};

fn provider() -> MockProvider {
    MockProvider::new()
}

#[test]
fn manifest_is_valid_and_declares_every_capability() {
    let provider = provider();
    let manifest = provider.manifest();

    assert_eq!(manifest.id, MOCK_PROVIDER_ID);
    assert!(validate_manifest(manifest).is_ok());
    assert_eq!(manifest.capabilities.len(), 4);
}

#[test]
fn search_matches_partial_titles_ignoring_case() {
    let provider = provider();

    for query in ["", "big", "BUNNY", "buck bunny"] {
        let results = provider
            .search(&SearchQuery {
                query: query.to_string(),
                language: "es".to_string(),
            })
            .expect("búsqueda");

        assert_eq!(results.len(), 1, "consulta: {query}");
        assert_eq!(results[0].id, "big-buck-bunny");
        assert_eq!(results[0].year, Some(2008));
    }

    assert!(provider
        .search(&SearchQuery {
            query: "sintel".to_string(),
            language: "es".to_string(),
        })
        .expect("búsqueda")
        .is_empty());
}

#[test]
fn info_and_episodes_describe_the_mock_anime() {
    let provider = provider();
    let request = AnimeRequest {
        anime_id: "big-buck-bunny".to_string(),
        language: "es".to_string(),
    };

    let info = provider.anime_info(&request).expect("ficha");
    assert_eq!(info.title, "Big Buck Bunny");
    assert_eq!(info.episode_count, Some(1));

    let episodes = provider.episodes(&request).expect("episodios");
    assert_eq!(episodes.len(), 1);
    assert_eq!(episodes[0].number, 1);
    assert_eq!(episodes[0].audio_languages, vec!["en".to_string()]);
}

#[test]
fn stream_sources_point_to_the_free_video() {
    let provider = provider();

    let sources = provider
        .stream_sources(&StreamRequest {
            anime_id: "big-buck-bunny".to_string(),
            episode: 1,
            audio_language: "en".to_string(),
            subtitle_languages: Vec::new(),
        })
        .expect("fuentes");

    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].url, BIG_BUCK_BUNNY_URL);
    assert!(sources[0].url.starts_with("https://"));
    assert!(sources[0].url.ends_with(".mp4"));
    assert_eq!(sources[0].language, "en");
}

#[test]
fn unknown_titles_and_episodes_are_rejected() {
    let provider = provider();

    let unknown = provider.anime_info(&AnimeRequest {
        anime_id: "otro".to_string(),
        language: "es".to_string(),
    });
    assert!(
        matches!(unknown, Err(ExtensionError::Failed(message)) if message.contains("desconocido"))
    );

    let missing_episode = provider.stream_sources(&StreamRequest {
        anime_id: "big-buck-bunny".to_string(),
        episode: 2,
        audio_language: "en".to_string(),
        subtitle_languages: Vec::new(),
    });
    assert!(
        matches!(missing_episode, Err(ExtensionError::Failed(message)) if message.contains("inexistente"))
    );
}
