//! Tests del motor mpv controlado por IPC.

use std::path::PathBuf;

use kiseki_anime_lib::player::ipc::{
    apply_event, playback_args, track_property, PlaybackStart, PlaybackStatus,
};
use kiseki_anime_lib::player::QualityProfile;

fn request(profile: QualityProfile) -> PlaybackStart {
    PlaybackStart {
        url: "https://example.com/bbb.mp4".to_string(),
        subtitle_url: None,
        title: None,
        start_seconds: 0,
        profile,
        context: None,
    }
}

#[test]
fn args_open_the_ipc_channel_and_end_with_the_url() {
    let ipc = PathBuf::from("kiseki-test.sock");
    let args = playback_args(&request(QualityProfile::Standard), &ipc);

    assert!(args.contains(&format!("--input-ipc-server={}", ipc.display())));
    assert!(args.contains(&"--idle=yes".to_string()));
    assert_eq!(
        args.last().map(String::as_str),
        Some("https://example.com/bbb.mp4")
    );
}

#[test]
fn args_include_start_subtitles_title_and_profile() {
    let mut request = request(QualityProfile::KisekiUltra);
    request.start_seconds = 90;
    request.subtitle_url = Some("https://example.com/sub.es.srt".to_string());
    request.title = Some("Frieren · Episodio 3".to_string());

    let args = playback_args(&request, &PathBuf::from("kiseki-test.sock"));

    assert!(args.contains(&"--start=90".to_string()));
    assert!(args.contains(&"--sub-file=https://example.com/sub.es.srt".to_string()));
    assert!(args.contains(&"--force-media-title=Frieren · Episodio 3".to_string()));
    assert!(args.contains(&"--interpolation=yes".to_string()));
}

#[test]
fn blank_optional_values_are_ignored() {
    let mut request = request(QualityProfile::Standard);
    request.subtitle_url = Some("   ".to_string());
    request.title = Some(String::new());

    let args = playback_args(&request, &PathBuf::from("kiseki-test.sock"));

    assert!(!args.iter().any(|arg| arg.starts_with("--sub-file")));
    assert!(!args
        .iter()
        .any(|arg| arg.starts_with("--force-media-title")));
}

#[test]
fn property_events_update_the_status() {
    let mut status = PlaybackStatus {
        active: true,
        ..PlaybackStatus::default()
    };

    assert!(apply_event(
        r#"{"event":"property-change","name":"duration","data":24.5}"#,
        &mut status
    ));
    assert!(apply_event(
        r#"{"event":"property-change","name":"time-pos","data":12.25}"#,
        &mut status
    ));
    assert!(apply_event(
        r#"{"event":"property-change","name":"pause","data":true}"#,
        &mut status
    ));
    assert!(apply_event(
        r#"{"event":"property-change","name":"media-title","data":"Frieren"}"#,
        &mut status
    ));

    assert_eq!(status.duration, 24.5);
    assert_eq!(status.position, 12.25);
    assert!(status.paused);
    assert_eq!(status.title.as_deref(), Some("Frieren"));
}

#[test]
fn end_of_file_marks_the_status_as_ended() {
    let mut status = PlaybackStatus {
        active: true,
        ..PlaybackStatus::default()
    };

    assert!(apply_event(
        r#"{"event":"end-file","reason":"eof"}"#,
        &mut status
    ));
    assert!(status.ended);
    assert!(!status.active);
}

#[test]
fn track_list_events_describe_audio_and_subtitles() {
    let mut status = PlaybackStatus::default();

    assert!(apply_event(
        r#"{"event":"property-change","name":"track-list","data":[{"id":1,"type":"audio","lang":"ja","title":"Japonés","codec":"aac","selected":true,"external":false},{"id":2,"type":"sub","lang":"es","codec":"ass","selected":false,"external":true}]}"#,
        &mut status
    ));

    assert_eq!(status.tracks.len(), 2);
    assert_eq!(status.tracks[0].kind, "audio");
    assert_eq!(status.tracks[0].title.as_deref(), Some("Japonés"));
    assert!(status.tracks[0].selected);
    assert_eq!(status.tracks[1].language.as_deref(), Some("es"));
    assert!(status.tracks[1].external);
    assert!(!status.tracks[1].selected);
}

#[test]
fn context_is_parsed_from_camel_case_json() {
    let json = r#"{"url":"https://example.com/v.mp4","profile":"kiseki-4k","context":{"animeId":21,"title":"Frieren","episode":3,"totalEpisodes":28}}"#;
    let parsed: PlaybackStart = serde_json::from_str(json).expect("petición");
    let context = parsed.context.expect("contexto");

    assert_eq!(context.anime_id, 21);
    assert_eq!(context.title, "Frieren");
    assert_eq!(context.episode, 3);
    assert_eq!(context.total_episodes, Some(28));
}

#[test]
fn context_is_optional() {
    let json = r#"{"url":"https://example.com/v.mp4","profile":"standard"}"#;
    let parsed: PlaybackStart = serde_json::from_str(json).expect("petición");

    assert!(parsed.context.is_none());
}

#[test]
fn track_properties_match_mpv_options() {
    assert_eq!(track_property("audio"), Some("aid"));
    assert_eq!(track_property("subtitle"), Some("sid"));
    assert_eq!(track_property("video"), Some("vid"));
    assert_eq!(track_property("otra"), None);
}

#[test]
fn unknown_lines_and_properties_are_ignored() {
    let mut status = PlaybackStatus::default();

    assert!(!apply_event("no es json", &mut status));
    assert!(!apply_event(
        r#"{"event":"property-change","name":"volume","data":50}"#,
        &mut status
    ));
    assert!(!apply_event(r#"{"event":"video-reconfig"}"#, &mut status));

    assert_eq!(status, PlaybackStatus::default());
    assert!(status.tracks.is_empty());
}
