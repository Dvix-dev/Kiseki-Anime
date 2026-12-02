//! Tests del lanzador de reproductores externos.

use kiseki_anime_lib::player::external::{
    external_player_args, launch_external_player, ExternalPlaybackRequest,
};
use kiseki_anime_lib::player::PlayerError;

#[test]
fn args_include_start_subtitles_and_title() {
    let mut request = ExternalPlaybackRequest::new("https://example.com/bbb.mp4");
    request.start_seconds = 754;
    request.subtitle_url = Some("https://example.com/sub.es.srt".to_string());
    request.title = Some("Big Buck Bunny".to_string());

    assert_eq!(
        external_player_args(&request),
        vec![
            "--start=754".to_string(),
            "--sub-file=https://example.com/sub.es.srt".to_string(),
            "--force-media-title=Big Buck Bunny".to_string(),
            "https://example.com/bbb.mp4".to_string(),
        ]
    );
}

#[test]
fn args_only_include_the_url_when_there_is_nothing_else() {
    let request = ExternalPlaybackRequest::new("https://example.com/bbb.mp4");

    assert_eq!(
        external_player_args(&request),
        vec!["https://example.com/bbb.mp4".to_string()]
    );
}

#[test]
fn blank_optional_values_are_ignored() {
    let mut request = ExternalPlaybackRequest::new("https://example.com/bbb.mp4");
    request.subtitle_url = Some("   ".to_string());
    request.title = Some(String::new());

    assert_eq!(
        external_player_args(&request),
        vec!["https://example.com/bbb.mp4".to_string()]
    );
}

#[test]
fn missing_executable_is_reported() {
    let request = ExternalPlaybackRequest::new("https://example.com/bbb.mp4");
    let result = launch_external_player("/ruta/inexistente/mpv", &request);

    assert!(matches!(result, Err(PlayerError::Launch(message)) if message.contains("no existe")));
}

#[test]
fn empty_url_is_reported() {
    let request = ExternalPlaybackRequest::new("   ");
    let result = launch_external_player("/ruta/inexistente/mpv", &request);

    assert!(matches!(result, Err(PlayerError::Launch(message)) if message.contains("vacía")));
}
