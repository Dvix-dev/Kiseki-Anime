//! Tests de la importación de la biblioteca de AniList al progreso local.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use kiseki_anime_lib::auth::PROVIDER_ANILIST;
use kiseki_anime_lib::db::{AnimeProgress, Database, MediaStatus, StoredToken};
use kiseki_anime_lib::sync::pull_library;
use kiseki_anime_lib::tracking::anilist::{status_from_anilist, AniListClient};

fn mock_server(
    responses: Vec<(&'static str, &'static str)>,
) -> (String, thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("listener de pruebas");
    let address = listener.local_addr().expect("dirección local");

    let handle = thread::spawn(move || {
        let mut requests = Vec::new();

        for (status, body) in responses {
            let (mut stream, _) = listener.accept().expect("petición recibida");
            let mut buffer = [0u8; 8192];
            let read = stream.read(&mut buffer).expect("lectura");
            requests.push(String::from_utf8_lossy(&buffer[..read]).to_string());

            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).expect("respuesta");
        }

        requests
    });

    (format!("http://{address}"), handle)
}

fn token() -> StoredToken {
    let expires_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("reloj")
        .as_secs() as i64
        + 3600;

    StoredToken {
        provider: PROVIDER_ANILIST.to_string(),
        access_token: "token-valido".to_string(),
        refresh_token: None,
        token_type: "Bearer".to_string(),
        expires_at,
    }
}

const VIEWER: &str = r#"{"data":{"Viewer":{"id":42,"name":"kiseki_dev"}}}"#;

#[test]
fn library_is_imported_and_local_position_is_preserved() {
    let library = r#"{"data":{"MediaListCollection":{"lists":[{"entries":[
        {"mediaId":21,"progress":3,"status":"CURRENT","media":{"episodes":28,"title":{"userPreferred":"Frieren"}}},
        {"mediaId":1535,"progress":12,"status":"COMPLETED","media":{"episodes":37,"title":{"userPreferred":"Death Note"}}}
    ]}]}}}"#;

    let (base, handle) = mock_server(vec![("200 OK", VIEWER), ("200 OK", library)]);

    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");

    let mut local = AnimeProgress::new(21, "Frieren");
    local.episode = 3;
    local.position_seconds = 754;
    database.upsert_progress(&local).expect("progreso local");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let outcome = pull_library(&database, None, &client).expect("importación");

    assert_eq!(outcome.imported, 2);
    assert_eq!(outcome.skipped, 0);

    let frieren = database
        .get_progress(21)
        .expect("lectura")
        .expect("Frieren");
    assert_eq!(frieren.episode, 3);
    assert_eq!(frieren.position_seconds, 754);
    assert_eq!(frieren.total_episodes, Some(28));

    let death_note = database
        .get_progress(1535)
        .expect("lectura")
        .expect("Death Note");
    assert_eq!(death_note.episode, 12);
    assert_eq!(death_note.position_seconds, 0);
    assert_eq!(death_note.status, MediaStatus::Completed);
    assert_eq!(death_note.total_episodes, Some(37));

    let requests = handle.join().expect("servidor");
    assert!(requests[0].contains("Viewer"));
    assert!(requests[1].contains("MediaListCollection"));
    assert!(requests[1].contains(r#""userId":42"#));
}

#[test]
fn entries_with_pending_local_changes_are_skipped() {
    let library = r#"{"data":{"MediaListCollection":{"lists":[{"entries":[
        {"mediaId":21,"progress":3,"status":"CURRENT","media":{"episodes":28,"title":{"userPreferred":"Frieren"}}}
    ]}]}}}"#;

    let (base, handle) = mock_server(vec![("200 OK", VIEWER), ("200 OK", library)]);

    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");

    let mut local = AnimeProgress::new(21, "Frieren");
    local.episode = 9;
    database.upsert_progress(&local).expect("progreso local");
    database
        .enqueue_sync(PROVIDER_ANILIST, 21, 9, MediaStatus::Watching)
        .expect("cambio pendiente");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let outcome = pull_library(&database, None, &client).expect("importación");

    assert_eq!(outcome.imported, 0);
    assert_eq!(outcome.skipped, 1);
    assert_eq!(
        database
            .get_progress(21)
            .expect("lectura")
            .expect("Frieren")
            .episode,
        9
    );

    handle.join().expect("servidor");
}

#[test]
fn score_and_remote_timestamp_are_imported() {
    let library = r#"{"data":{"MediaListCollection":{"lists":[{"entries":[
        {"mediaId":21,"progress":8,"status":"CURRENT","score":85,"updatedAt":1700000000,"media":{"episodes":28,"title":{"userPreferred":"Frieren"}}}
    ]}]}}}"#;

    let (base, handle) = mock_server(vec![("200 OK", VIEWER), ("200 OK", library)]);

    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let outcome = pull_library(&database, None, &client).expect("importación");

    assert_eq!(outcome.imported, 1);
    assert_eq!(outcome.skipped, 0);

    let frieren = database
        .get_progress(21)
        .expect("lectura")
        .expect("Frieren");
    assert_eq!(frieren.score, Some(85));
    assert_eq!(frieren.episode, 8);
    assert_eq!(
        database.progress_updated_at(21).expect("marca temporal"),
        Some(1_700_000_000)
    );

    handle.join().expect("servidor");
}

#[test]
fn newer_local_changes_are_kept_and_queued() {
    let library = r#"{"data":{"MediaListCollection":{"lists":[{"entries":[
        {"mediaId":21,"progress":1,"status":"CURRENT","score":70,"updatedAt":1700000000,"media":{"episodes":28,"title":{"userPreferred":"Frieren"}}}
    ]}]}}}"#;

    let (base, handle) = mock_server(vec![("200 OK", VIEWER), ("200 OK", library)]);

    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");

    let mut local = AnimeProgress::new(21, "Frieren");
    local.episode = 9;
    local.status = MediaStatus::Paused;
    local.score = Some(95);
    database.upsert_progress(&local).expect("progreso local");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let outcome = pull_library(&database, None, &client).expect("importación");

    assert_eq!(outcome.imported, 0);
    assert_eq!(outcome.skipped, 1);

    let kept = database
        .get_progress(21)
        .expect("lectura")
        .expect("Frieren");
    assert_eq!(kept.episode, 9);
    assert_eq!(kept.status, MediaStatus::Paused);
    assert_eq!(kept.score, Some(95));

    let pending = database.list_pending_sync(PROVIDER_ANILIST).expect("cola");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].episode, 9);
    assert_eq!(pending[0].status, MediaStatus::Paused);

    handle.join().expect("servidor");
}

#[test]
fn remote_change_wins_over_older_local_progress() {
    let library = r#"{"data":{"MediaListCollection":{"lists":[{"entries":[
        {"mediaId":21,"progress":12,"status":"COMPLETED","score":60,"updatedAt":1700000000,"media":{"episodes":28,"title":{"userPreferred":"Frieren"}}}
    ]}]}}}"#;

    let (base, handle) = mock_server(vec![("200 OK", VIEWER), ("200 OK", library)]);

    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");

    let mut local = AnimeProgress::new(21, "Frieren");
    local.episode = 4;
    local.position_seconds = 300;
    database
        .upsert_progress_at(&local, Some(1_600_000_000))
        .expect("progreso local antiguo");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let outcome = pull_library(&database, None, &client).expect("importación");

    assert_eq!(outcome.imported, 1);
    assert_eq!(outcome.skipped, 0);

    let reconciled = database
        .get_progress(21)
        .expect("lectura")
        .expect("Frieren");
    assert_eq!(reconciled.episode, 12);
    assert_eq!(reconciled.status, MediaStatus::Completed);
    assert_eq!(reconciled.score, Some(60));
    // Al cambiar de episodio la posición local ya no aplica.
    assert_eq!(reconciled.position_seconds, 0);
    assert_eq!(
        database.progress_updated_at(21).expect("marca temporal"),
        Some(1_700_000_000)
    );

    handle.join().expect("servidor");
}

#[test]
fn unknown_status_is_ignored_and_title_falls_back() {
    let library = r#"{"data":{"MediaListCollection":{"lists":[{"entries":[
        {"mediaId":77,"progress":1,"status":"WEIRD","media":null},
        {"mediaId":88,"progress":2,"status":"PLANNING","media":null}
    ]}]}}}"#;

    let (base, handle) = mock_server(vec![("200 OK", VIEWER), ("200 OK", library)]);

    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let outcome = pull_library(&database, None, &client).expect("importación");

    assert_eq!(outcome.imported, 1);
    assert!(database.get_progress(77).expect("lectura").is_none());

    let fallback = database
        .get_progress(88)
        .expect("lectura")
        .expect("entrada");
    assert_eq!(fallback.title, "Anime 88");
    assert_eq!(fallback.total_episodes, None);
    assert_eq!(fallback.status, MediaStatus::Planning);

    handle.join().expect("servidor");
}

#[test]
fn empty_library_imports_nothing() {
    let library = r#"{"data":{"MediaListCollection":{"lists":[]}}}"#;
    let (base, handle) = mock_server(vec![("200 OK", VIEWER), ("200 OK", library)]);

    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let outcome = pull_library(&database, None, &client).expect("importación");

    assert_eq!(outcome.imported, 0);
    assert_eq!(outcome.skipped, 0);
    handle.join().expect("servidor");
}

#[test]
fn anilist_statuses_map_to_local_model() {
    assert_eq!(status_from_anilist("CURRENT"), Some(MediaStatus::Watching));
    assert_eq!(
        status_from_anilist("REPEATING"),
        Some(MediaStatus::Watching)
    );
    assert_eq!(
        status_from_anilist("COMPLETED"),
        Some(MediaStatus::Completed)
    );
    assert_eq!(status_from_anilist("PAUSED"), Some(MediaStatus::Paused));
    assert_eq!(status_from_anilist("DROPPED"), Some(MediaStatus::Dropped));
    assert_eq!(status_from_anilist("PLANNING"), Some(MediaStatus::Planning));
    assert_eq!(status_from_anilist("DESCONOCIDO"), None);
}
