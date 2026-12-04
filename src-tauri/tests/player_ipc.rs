//! Tests del motor mpv controlado por IPC.

use std::fs;
use std::path::PathBuf;

use kiseki_anime_lib::player::ipc::{
    anime4k_shader_paths, apply_event, playback_args, track_property, PlaybackStart, PlaybackStatus,
};
use kiseki_anime_lib::player::{scaling_geometry, vapoursynth_filter, QualityProfile};

fn request(profile: QualityProfile) -> PlaybackStart {
    PlaybackStart {
        url: "https://example.com/bbb.mp4".to_string(),
        subtitle_url: None,
        title: None,
        start_seconds: 0,
        profile,
        borderless: false,
        window_size: "native".to_string(),
        context: None,
    }
}

#[test]
fn args_open_the_ipc_channel_and_end_with_the_url() {
    let ipc = PathBuf::from("kiseki-test.sock");
    let args = playback_args(&request(QualityProfile::Standard), &ipc, &[], None);

    assert!(args.contains(&format!("--input-ipc-server={}", ipc.display())));
    assert!(args.contains(&"--force-window=yes".to_string()));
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

    let args = playback_args(&request, &PathBuf::from("kiseki-test.sock"), &[], None);

    assert!(args.contains(&"--start=90".to_string()));
    assert!(args.contains(&"--sub-file=https://example.com/sub.es.srt".to_string()));
    assert!(args.contains(&"--force-media-title=Frieren · Episodio 3".to_string()));
    assert!(args.contains(&"--interpolation=yes".to_string()));
}

#[test]
fn borderless_requests_drop_the_window_frame() {
    let ipc = PathBuf::from("kiseki-test.sock");
    let windowed = request(QualityProfile::Standard);
    assert!(!playback_args(&windowed, &ipc, &[], None).contains(&"--no-border".to_string()));

    let mut borderless = request(QualityProfile::Standard);
    borderless.borderless = true;
    assert!(playback_args(&borderless, &ipc, &[], None).contains(&"--no-border".to_string()));
}

#[test]
fn shader_sets_are_complete_and_shipped() {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("shaders")
        .join("anime4k");

    assert!(anime4k_shader_paths(&directory, QualityProfile::Standard).is_empty());
    assert_eq!(
        anime4k_shader_paths(&directory, QualityProfile::Kiseki4K).len(),
        6
    );
    assert_eq!(
        anime4k_shader_paths(&directory, QualityProfile::KisekiUltra).len(),
        6
    );
}

#[test]
fn shaders_are_appended_to_the_player_arguments() {
    let shaders = vec![
        PathBuf::from("/shaders/a.glsl"),
        PathBuf::from("/shaders/b.glsl"),
    ];
    let args = playback_args(
        &request(QualityProfile::KisekiUltra),
        &PathBuf::from("kiseki-test.sock"),
        &shaders,
        None,
    );

    assert!(args.contains(&"--glsl-shaders-append=/shaders/a.glsl".to_string()));
    assert!(args.contains(&"--glsl-shaders-append=/shaders/b.glsl".to_string()));
    assert!(
        args.iter()
            .position(|arg| arg == "--glsl-shaders-append=/shaders/a.glsl")
            .unwrap()
            < args
                .iter()
                .position(|arg| arg == "--glsl-shaders-append=/shaders/b.glsl")
                .unwrap()
    );
}

#[test]
fn vapoursynth_scripts_must_be_present_and_vpy() {
    let directory = std::env::temp_dir().join(format!("kiseki-vpy-{}", std::process::id()));
    fs::create_dir_all(&directory).expect("directorio temporal");

    let script = directory.join("rife.vpy");
    let text = directory.join("notas.txt");
    fs::write(&script, "import vapoursynth as vs").expect("script");
    fs::write(&text, "x").expect("texto");

    assert!(vapoursynth_filter(None).is_none());
    assert!(vapoursynth_filter(Some(&text)).is_none());
    assert!(vapoursynth_filter(Some(&directory.join("ausente.vpy"))).is_none());

    // mpv exige la etiqueta `file=`; sin ella trata la ruta como
    // `buffered-frames` y aborta al analizar las opciones.
    let filter = vapoursynth_filter(Some(&script)).expect("filtro");
    assert!(filter.starts_with("--vf=vapoursynth=file="));
    assert!(filter.ends_with("rife.vpy"));

    let args = playback_args(
        &request(QualityProfile::ExperimentalAi),
        &PathBuf::from("kiseki-test.sock"),
        &[],
        Some(&script),
    );
    assert!(args.iter().any(|arg| arg.starts_with("--vf=vapoursynth=")));

    fs::remove_dir_all(&directory).ok();
}

#[test]
fn window_size_profiles_map_to_mpv_geometry() {
    assert!(scaling_geometry("native").is_none());
    assert!(scaling_geometry("desconocido").is_none());
    assert_eq!(
        scaling_geometry("1080p").as_deref(),
        Some("--geometry=1920x1080")
    );
    assert_eq!(
        scaling_geometry("2160p").as_deref(),
        Some("--geometry=3840x2160")
    );

    let mut sized = request(QualityProfile::Standard);
    sized.window_size = "1440p".to_string();
    let args = playback_args(&sized, &PathBuf::from("kiseki-test.sock"), &[], None);

    assert!(args.contains(&"--geometry=2560x1440".to_string()));
}

#[test]
fn blank_optional_values_are_ignored() {
    let mut request = request(QualityProfile::Standard);
    request.subtitle_url = Some("   ".to_string());
    request.title = Some(String::new());

    let args = playback_args(&request, &PathBuf::from("kiseki-test.sock"), &[], None);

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
fn end_of_file_closes_the_session() {
    let mut status = PlaybackStatus {
        active: true,
        ..PlaybackStatus::default()
    };

    assert!(apply_event(
        r#"{"event":"end-file","reason":"eof"}"#,
        &mut status
    ));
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
    let json = r#"{"url":"https://example.com/v.mp4","profile":"kiseki-4k","context":{"animeId":21,"title":"Frieren","episode":3,"totalEpisodes":28,"malId":52991}}"#;
    let parsed: PlaybackStart = serde_json::from_str(json).expect("petición");
    let context = parsed.context.expect("contexto");

    assert_eq!(context.anime_id, 21);
    assert_eq!(context.title, "Frieren");
    assert_eq!(context.episode, 3);
    assert_eq!(context.total_episodes, Some(28));
    assert_eq!(context.mal_id, Some(52991));
    assert!(!parsed.borderless);
}

#[test]
fn status_carries_the_session_context() {
    let mut status = PlaybackStatus {
        active: true,
        ..PlaybackStatus::default()
    };

    assert!(status.context.is_none());

    status.context = Some(kiseki_anime_lib::player::ipc::PlaybackContext {
        anime_id: 21,
        title: "Frieren".to_string(),
        episode: 3,
        total_episodes: Some(28),
        mal_id: Some(52991),
    });

    assert_eq!(
        status.context.and_then(|context| context.mal_id),
        Some(52991)
    );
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
