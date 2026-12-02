//! Tests de la configuración base del backend y de los contratos de tipos.

use kiseki_anime_lib::extensions::{
    is_valid_slug, validate_manifest, ExtensionCapability, ExtensionError, ExtensionManifest,
    REQUIRED_CONTRACT_METHODS,
};
use kiseki_anime_lib::player::{mpv_options_for, PlaybackRequest, QualityProfile};
use kiseki_anime_lib::{APP_NAME, APP_VERSION};

#[test]
fn app_metadata_is_exposed() {
    assert_eq!(APP_NAME, "Kiseki Anime");
    assert_eq!(APP_VERSION, env!("CARGO_PKG_VERSION"));
    assert!(!APP_VERSION.is_empty());
}

#[test]
fn quality_profiles_are_serialized_in_kebab_case() {
    let json = serde_json::to_string(&QualityProfile::KisekiUltra).expect("serialización");
    assert_eq!(json, "\"kiseki-ultra\"");

    let profile: QualityProfile = serde_json::from_str("\"kiseki-4k\"").expect("deserialización");
    assert_eq!(profile, QualityProfile::Kiseki4K);
    assert_eq!(profile.label(), "Kiseki 4K (Anime4K)");
    assert!(profile.uses_anime4k());
    assert!(!profile.targets_60fps());
}

#[test]
fn ultra_profile_enables_interpolation() {
    let options = mpv_options_for(QualityProfile::KisekiUltra);

    assert!(options.iter().any(|option| option == "--interpolation=yes"));
    assert!(options.iter().any(|option| option == "--tscale=oversample"));

    let standard = mpv_options_for(QualityProfile::Standard);
    assert!(!standard
        .iter()
        .any(|option| option.contains("interpolation")));
}

#[test]
fn playback_request_round_trips_as_json() {
    let request = PlaybackRequest::new("https://example.com/video.mp4", QualityProfile::Kiseki4K);
    let json = serde_json::to_string(&request).expect("serialización");
    let restored: PlaybackRequest = serde_json::from_str(&json).expect("deserialización");

    assert_eq!(restored, request);
    assert_eq!(restored.start_seconds, 0);
    assert!(restored.subtitle_url.is_none());
}

fn manifest() -> ExtensionManifest {
    ExtensionManifest {
        id: "mock-provider".to_string(),
        name: "Mock Provider".to_string(),
        version: "1.0.0".to_string(),
        description: None,
        base_url: "https://example.com".to_string(),
        languages: vec!["es".to_string()],
        capabilities: vec![
            ExtensionCapability::Search,
            ExtensionCapability::StreamSources,
        ],
    }
}

#[test]
fn manifest_deserializes_from_camel_case_json() {
    let json = r#"{
        "id": "mock-provider",
        "name": "Mock Provider",
        "version": "1.0.0",
        "baseUrl": "https://example.com",
        "languages": ["es"],
        "capabilities": ["search"]
    }"#;

    let parsed: ExtensionManifest = serde_json::from_str(json).expect("manifiesto");

    assert_eq!(parsed.base_url, "https://example.com");
    assert_eq!(parsed.capabilities, vec![ExtensionCapability::Search]);
}

#[test]
fn extension_contract_declares_required_methods() {
    assert_eq!(
        REQUIRED_CONTRACT_METHODS,
        [
            "search",
            "get_anime_info",
            "get_episodes",
            "get_stream_sources"
        ]
    );
}

#[test]
fn manifest_validation_accepts_valid_and_rejects_invalid() {
    assert!(validate_manifest(&manifest()).is_ok());

    let mut invalid_id = manifest();
    invalid_id.id = "Mock Provider".to_string();
    assert_eq!(
        validate_manifest(&invalid_id),
        Err(ExtensionError::InvalidId("Mock Provider".to_string()))
    );

    let mut invalid_url = manifest();
    invalid_url.base_url = "ftp://example.com".to_string();
    assert!(matches!(
        validate_manifest(&invalid_url),
        Err(ExtensionError::InvalidBaseUrl(_))
    ));

    let mut no_capabilities = manifest();
    no_capabilities.capabilities.clear();
    assert_eq!(
        validate_manifest(&no_capabilities),
        Err(ExtensionError::NoCapabilities)
    );

    assert!(is_valid_slug("mock-provider"));
    assert!(!is_valid_slug("-mock"));
    assert!(!is_valid_slug("mock--provider"));
}
