//! Tests del motor mpv controlado por IPC.

use std::path::PathBuf;

use kiseki_anime_lib::player::ipc::{apply_event, playback_args, PlaybackStart, PlaybackStatus};
use kiseki_anime_lib::player::QualityProfile;

fn request(profile: QualityProfile) -> PlaybackStart {
    PlaybackStart {
        url: "https://example.com/bbb.mp4".to_string(),
        subtitle_url: None,
        title: None,
        start_seconds: 0,
        profile,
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
fn unknown_lines_and_properties_are_ignored() {
    let mut status = PlaybackStatus::default();

    assert!(!apply_event("no es json", &mut status));
    assert!(!apply_event(
        r#"{"event":"property-change","name":"volume","data":50}"#,
        &mut status
    ));
    assert!(!apply_event(r#"{"event":"video-reconfig"}"#, &mut status));

    assert_eq!(status, PlaybackStatus::default());
}
