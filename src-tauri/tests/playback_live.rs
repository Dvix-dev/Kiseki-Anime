//! Prueba en vivo del motor de reproducción.
//!
//! Ejecuta mpv real con la extensión de ejemplo (`examples/mock-extension`):
//! comprueba que el estado avanza por IPC, el salto, la pausa, la reanudación
//! y los perfiles Kiseki 4K y Ultra con shaders Anime4K. La segunda prueba
//! consulta la API pública de AniSkip.
//!
//! Requiere red y una GPU con salida real, así que no forma parte de la suite
//! de CI:
//!
//! ```bash
//! KISEKI_MPV=src-tauri/target/release/mpv.exe \
//!   cargo test --test playback_live -- --ignored --nocapture
//! ```

use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use kiseki_anime_lib::db::Database;
use kiseki_anime_lib::extensions::{
    installed_extension, AnimeRequest, ManifestLoader, SearchQuery, SourceExtension, StreamRequest,
};
use kiseki_anime_lib::player::aniskip::{AniSkipClient, SkipKind};
use kiseki_anime_lib::player::ipc::{
    anime4k_shader_paths, playback_args, PlaybackContext, PlaybackStart, PlaybackStatus,
    PlayerSession,
};
use kiseki_anime_lib::player::QualityProfile;

/// Reproductor configurado para la prueba; sin él, la prueba no se ejecuta.
fn configured_player() -> Option<String> {
    let path = std::env::var("KISEKI_MPV").ok()?;

    PathBuf::from(&path).is_file().then_some(path)
}

/// Servidor de la extensión de ejemplo, apagado al terminar la prueba.
struct MockExtension {
    child: Child,
    origin: String,
}

impl Drop for MockExtension {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start_mock_extension() -> MockExtension {
    // El manifiesto de ejemplo declara su `baseUrl` en este puerto.
    let port = 8787;
    let server = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("examples")
        .join("mock-extension")
        .join("server.mjs");

    let child = Command::new("node")
        .arg(&server)
        .env("PORT", port.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("node arranca la extensión de ejemplo");

    let origin = format!("http://127.0.0.1:{port}");
    let http = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .expect("cliente HTTP");
    let mut server = MockExtension { child, origin };
    let deadline = Instant::now() + Duration::from_secs(10);

    while Instant::now() < deadline {
        let ready = http
            .get(format!("{}/manifest.json", server.origin))
            .send()
            .is_ok_and(|response| response.status().is_success());

        if ready {
            return server;
        }

        sleep(Duration::from_millis(100));
    }

    let _ = server.child.kill();
    let _ = server.child.wait();

    panic!("la extensión de ejemplo no respondió en {}", server.origin);
}

fn wait_for(
    session: &PlayerSession,
    timeout: Duration,
    check: impl Fn(&PlaybackStatus) -> bool,
) -> Option<PlaybackStatus> {
    let deadline = Instant::now() + timeout;

    loop {
        let status = session.status();

        if check(&status) {
            return Some(status);
        }

        if Instant::now() >= deadline {
            return None;
        }

        sleep(Duration::from_millis(100));
    }
}

fn playback_request(url: &str, profile: QualityProfile) -> PlaybackStart {
    PlaybackStart {
        url: url.to_string(),
        subtitle_url: None,
        title: Some("Big Buck Bunny · Episodio 1".to_string()),
        start_seconds: 0,
        profile,
        borderless: false,
        window_size: "720p".to_string(),
        context: Some(PlaybackContext {
            anime_id: 21,
            title: "Big Buck Bunny".to_string(),
            episode: 1,
            total_episodes: Some(1),
            mal_id: None,
        }),
    }
}

#[test]
#[ignore = "requiere mpv, GPU y red: KISEKI_MPV=... cargo test --test playback_live -- --ignored"]
fn plays_the_mock_extension_with_anime4k_resume_and_borderless() {
    let Some(player) = configured_player() else {
        eprintln!("KISEKI_MPV no apunta a un mpv válido: prueba en vivo omitida");
        return;
    };

    let server = start_mock_extension();
    let database = Database::open_in_memory().expect("base de datos en memoria");
    let installed = ManifestLoader::new()
        .install_url(&database, &format!("{}/manifest.json", server.origin))
        .expect("manifiesto instalado");
    let extension = installed_extension(&database, &installed.id).expect("extensión lista");

    let results = extension
        .search(&SearchQuery {
            query: "big buck".to_string(),
            language: "en".to_string(),
        })
        .expect("búsqueda en la extensión");
    assert_eq!(results.len(), 1);

    let anime_id = results[0].id.clone();
    let episodes = extension
        .episodes(&AnimeRequest {
            anime_id: anime_id.clone(),
            language: "en".to_string(),
        })
        .expect("episodios de la extensión");
    assert_eq!(episodes[0].number, 1);

    let url = extension
        .stream_sources(&StreamRequest {
            anime_id,
            episode: 1,
            audio_language: "en".to_string(),
            subtitle_languages: Vec::new(),
        })
        .expect("fuentes de la extensión")
        .into_iter()
        .next()
        .expect("una fuente reproducible")
        .url;

    eprintln!("extensión lista: {url}");

    let shaders_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("shaders")
        .join("anime4k");
    let fast = anime4k_shader_paths(&shaders_dir, QualityProfile::Kiseki4K);
    let hq = anime4k_shader_paths(&shaders_dir, QualityProfile::KisekiUltra);

    assert_eq!(fast.len(), 6);
    assert_eq!(hq.len(), 6);

    // Subtítulo externo temporal para comprobar el cambio de pista.
    let subtitle_path = std::env::temp_dir().join("kiseki-live.srt");
    fs::write(
        &subtitle_path,
        "1\n00:00:01,000 --> 00:00:04,000\nKiseki Anime\n\n2\n00:00:05,000 --> 00:00:08,000\nPrueba de subtítulos\n",
    )
    .expect("subtítulo temporal");

    let mut four_k = playback_request(&url, QualityProfile::Kiseki4K);
    four_k.subtitle_url = Some(subtitle_path.to_string_lossy().to_string());

    let args = playback_args(
        &four_k,
        &std::env::temp_dir().join("kiseki-live-4k.sock"),
        &fast,
        None,
    );
    assert!(args
        .iter()
        .any(|arg| arg.starts_with("--sub-file=") && arg.ends_with("kiseki-live.srt")));

    // Kiseki 4K: estado en vivo por IPC, cambio de pista, salto y pausa.
    eprintln!("arrancando Kiseki 4K");
    let session =
        PlayerSession::start(&player, &four_k, &fast, None).expect("mpv arranca con Kiseki 4K");

    let playing = wait_for(&session, Duration::from_secs(25), |status| {
        status.position > 1.0 && status.duration > 0.0
    })
    .unwrap_or_else(|| panic!("la posición no avanza: {:?}", session.status()));

    assert!(playing.active);
    assert!(
        (playing.duration - 10.0).abs() < 1.0,
        "duración inesperada: {}",
        playing.duration
    );
    assert!(playing.tracks.iter().any(|track| track.kind == "video"));
    assert_eq!(playing.context.map(|context| context.episode), Some(1));
    assert_eq!(
        playing.title.as_deref(),
        Some("Big Buck Bunny · Episodio 1")
    );

    let subtitle = playing
        .tracks
        .iter()
        .find(|track| track.kind == "sub")
        .expect("pista de subtítulos externa");
    assert!(subtitle.external);

    session
        .set_track("subtitle", Some(subtitle.id))
        .expect("activar subtítulos");
    wait_for(&session, Duration::from_secs(5), |status| {
        status
            .tracks
            .iter()
            .any(|track| track.kind == "sub" && track.selected)
    })
    .unwrap_or_else(|| panic!("el subtítulo no se activó: {:?}", session.status()));

    session
        .set_track("subtitle", None)
        .expect("desactivar subtítulos");
    wait_for(&session, Duration::from_secs(5), |status| {
        status
            .tracks
            .iter()
            .all(|track| track.kind != "sub" || !track.selected)
    })
    .unwrap_or_else(|| panic!("el subtítulo no se desactivó: {:?}", session.status()));
    eprintln!("subtítulos activados y desactivados");

    session.seek(6.0).expect("salto a 6 s");
    let seeked = wait_for(&session, Duration::from_secs(10), |status| {
        status.position >= 5.5
    })
    .unwrap_or_else(|| panic!("el salto no se aplicó: {:?}", session.status()));
    assert!(seeked.position >= 5.5);

    session.set_paused(true).expect("pausa");
    sleep(Duration::from_millis(400));
    let paused_at = session.status();
    sleep(Duration::from_millis(1_200));
    let still_paused = session.status();

    assert!(still_paused.paused);
    assert!(
        (still_paused.position - paused_at.position).abs() < 0.5,
        "la posición se movió en pausa"
    );

    session.set_paused(false).expect("reanudar la sesión");
    eprintln!("cerrando la sesión 4K");
    drop(session);
    eprintln!("sesión 4K cerrada");

    // Reanudación: mpv arranca en el segundo guardado.
    let mut resumed = playback_request(&url, QualityProfile::Kiseki4K);
    resumed.start_seconds = 5;
    resumed.window_size = "native".to_string();

    eprintln!("arrancando reanudación en 5 s");
    let resume_session =
        PlayerSession::start(&player, &resumed, &[], None).expect("mpv arranca para reanudar");
    let resumed_status = wait_for(&resume_session, Duration::from_secs(20), |status| {
        status.position >= 5.0
    })
    .unwrap_or_else(|| panic!("no reanudó donde tocaba: {:?}", resume_session.status()));
    assert!(resumed_status.position >= 5.0);
    drop(resume_session);
    eprintln!("reanudación comprobada");

    // Kiseki Ultra: shaders HQ, interpolación, ventana sin bordes y tamaño fijo.
    let mut ultra = playback_request(&url, QualityProfile::KisekiUltra);
    ultra.borderless = true;
    ultra.window_size = "1080p".to_string();

    let args = playback_args(
        &ultra,
        &std::env::temp_dir().join("kiseki-live.sock"),
        &hq,
        None,
    );
    assert!(args.contains(&"--no-border".to_string()));
    assert!(args.contains(&"--geometry=1920x1080".to_string()));
    assert!(args.contains(&"--interpolation=yes".to_string()));
    assert_eq!(
        args.iter()
            .filter(|arg| arg.starts_with("--glsl-shaders-append="))
            .count(),
        6
    );

    eprintln!("arrancando Kiseki Ultra sin bordes");
    let ultra_session =
        PlayerSession::start(&player, &ultra, &hq, None).expect("mpv arranca con Kiseki Ultra");
    let ultra_status = wait_for(&ultra_session, Duration::from_secs(30), |status| {
        status.position > 0.5
    })
    .unwrap_or_else(|| panic!("Ultra no reproduce: {:?}", ultra_session.status()));
    assert!(ultra_status.active);
    drop(ultra_session);

    // Experimental (IA) sin script: degrada al escalado nativo y reproduce.
    let mut experimental = playback_request(&url, QualityProfile::ExperimentalAi);
    experimental.window_size = "native".to_string();

    let args = playback_args(
        &experimental,
        &std::env::temp_dir().join("kiseki-live-vpy.sock"),
        &[],
        None,
    );
    assert!(!args.iter().any(|arg| arg.starts_with("--vf=")));

    eprintln!("arrancando Experimental sin script");
    let experimental_session = PlayerSession::start(&player, &experimental, &[], None)
        .expect("mpv arranca con Experimental");
    let experimental_status = wait_for(&experimental_session, Duration::from_secs(30), |status| {
        status.position > 0.5
    })
    .unwrap_or_else(|| {
        panic!(
            "Experimental no reproduce: {:?}",
            experimental_session.status()
        )
    });
    assert!(experimental_status.active);

    drop(experimental_session);
    fs::remove_file(&subtitle_path).ok();
}

#[test]
#[ignore = "requiere mpv y ffmpeg: genera el medio de prueba en local"]
fn switches_audio_tracks_on_a_local_file() {
    let Some(player) = configured_player() else {
        eprintln!("KISEKI_MPV no apunta a un mpv válido: prueba omitida");
        return;
    };

    let media = std::env::temp_dir().join("kiseki-audio.mp4");
    let built = Command::new("ffmpeg")
        .args([
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=320x180:rate=30",
            "-f",
            "lavfi",
            "-i",
            "anullsrc=r=48000:cl=stereo",
            "-f",
            "lavfi",
            "-i",
            "anullsrc=r=48000:cl=stereo",
            "-map",
            "0:v",
            "-map",
            "1:a",
            "-map",
            "2:a",
            "-t",
            "12",
            "-metadata:s:a:0",
            "language=spa",
            "-metadata:s:a:1",
            "language=jpn",
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-c:a",
            "aac",
        ])
        .arg(&media)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    if !matches!(built, Ok(status) if status.success()) {
        eprintln!("ffmpeg no disponible: prueba de audio omitida");
        return;
    }

    let mut request = playback_request(&media.display().to_string(), QualityProfile::Standard);
    request.title = Some("Prueba de audio".to_string());
    request.window_size = "native".to_string();

    let session = PlayerSession::start(&player, &request, &[], None).expect("mpv arranca en local");
    let playing = wait_for(&session, Duration::from_secs(20), |status| {
        status.position > 1.0 && status.tracks.len() > 1
    })
    .unwrap_or_else(|| panic!("el medio local no avanza: {:?}", session.status()));

    let mut audio: Vec<_> = playing
        .tracks
        .iter()
        .filter(|track| track.kind == "audio")
        .collect();

    assert_eq!(audio.len(), 2);
    audio.sort_by_key(|track| track.id);

    let (first, second) = (audio[0].id, audio[1].id);

    session
        .set_track("audio", Some(second))
        .expect("segunda pista");
    wait_for(&session, Duration::from_secs(5), |status| {
        status
            .tracks
            .iter()
            .any(|track| track.kind == "audio" && track.id == second && track.selected)
    })
    .unwrap_or_else(|| panic!("la segunda pista no se activó: {:?}", session.status()));

    session
        .set_track("audio", Some(first))
        .expect("primera pista");
    wait_for(&session, Duration::from_secs(5), |status| {
        status
            .tracks
            .iter()
            .any(|track| track.kind == "audio" && track.id == first && track.selected)
    })
    .unwrap_or_else(|| panic!("la primera pista no se activó: {:?}", session.status()));

    drop(session);
    fs::remove_file(&media).ok();
}

#[test]
#[ignore = "consulta la API pública de AniSkip"]
fn aniskip_returns_real_skip_times() {
    let times = AniSkipClient::new()
        .skip_times(52991, 1, None)
        .expect("AniSkip responde sin duración conocida");

    assert!(times.iter().any(|time| time.kind == SkipKind::Opening));
    assert!(times.iter().any(|time| time.kind == SkipKind::Ending));
    assert!(times
        .iter()
        .all(|time| time.end_seconds > time.start_seconds));

    let filtered = AniSkipClient::new()
        .skip_times(52991, 1, Some(1_510))
        .expect("AniSkip responde con la duración real");

    assert!(!filtered.is_empty());
    assert!(filtered
        .iter()
        .all(|time| time.end_seconds > time.start_seconds));
}
