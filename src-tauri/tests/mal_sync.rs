//! Tests de la cola de sincronización contra MyAnimeList.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use kiseki_anime_lib::auth::mal::PROVIDER_MAL;
use kiseki_anime_lib::auth::PROVIDER_ANILIST;
use kiseki_anime_lib::db::{AnimeProgress, Database, MediaStatus, StoredToken};
use kiseki_anime_lib::sync::{pull_mal_library, push_mal_pending, SyncOutcome};
use kiseki_anime_lib::tracking::mal::MalClient;
use kiseki_anime_lib::tracking::TrackingError;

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
        provider: PROVIDER_MAL.to_string(),
        access_token: "token-mal".to_string(),
        refresh_token: Some("refresh-mal".to_string()),
        token_type: "Bearer".to_string(),
        expires_at,
    }
}

#[test]
fn pending_changes_are_sent_and_queue_is_emptied() {
    let (base, handle) = mock_server(vec![
        (
            "200 OK",
            r#"{"status":"watching","num_episodes_watched":3}"#,
        ),
        ("200 OK", r#"{"status":"on_hold","num_episodes_watched":7}"#),
    ]);

    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");
    database
        .enqueue_sync(PROVIDER_MAL, 21, 3, MediaStatus::Watching)
        .expect("primera entrada");
    database
        .enqueue_sync(PROVIDER_MAL, 1535, 7, MediaStatus::Paused)
        .expect("segunda entrada");

    let client = MalClient::with_endpoint(&base);
    let outcome = push_mal_pending(&database, None, &client).expect("sincronización");

    assert_eq!(
        outcome,
        SyncOutcome {
            synced: 2,
            pending: 0,
            last_error: None,
        }
    );
    assert_eq!(
        database
            .pending_sync_count(PROVIDER_ANILIST)
            .expect("cola de AniList"),
        0
    );

    let requests = handle.join().expect("servidor");
    assert!(requests[0].starts_with("PATCH /anime/21/my_list_status"));
    assert!(requests[0].contains("status=watching"));
    assert!(requests[0].contains("num_watched_episodes=3"));
    assert!(requests[1].contains("status=on_hold"));
}

#[test]
fn failed_entry_stays_pending_with_last_error() {
    let (base, handle) = mock_server(vec![("500 Internal Server Error", r#"{"error":"boom"}"#)]);

    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");
    database
        .enqueue_sync(PROVIDER_MAL, 21, 3, MediaStatus::Watching)
        .expect("encolado");

    let client = MalClient::with_endpoint(&base);
    let outcome = push_mal_pending(&database, None, &client).expect("sincronización");

    assert_eq!(outcome.synced, 0);
    assert_eq!(outcome.pending, 1);
    assert!(outcome.last_error.is_some());

    let pending = database.list_pending_sync(PROVIDER_MAL).expect("cola");
    assert_eq!(pending[0].attempts, 1);

    handle.join().expect("servidor");
}

#[test]
fn sync_without_token_reports_not_connected() {
    let database = Database::open_in_memory().expect("base de datos");
    database
        .enqueue_sync(PROVIDER_MAL, 21, 3, MediaStatus::Watching)
        .expect("encolado");

    let client = MalClient::with_endpoint("http://127.0.0.1:9/v2");

    assert!(matches!(
        push_mal_pending(&database, None, &client),
        Err(TrackingError::NotConnected)
    ));
}

#[test]
fn library_is_imported_with_score_and_local_position() {
    let library = r#"{"data":[
        {"node":{"id":21,"title":"Frieren","num_episodes":28},
         "list_status":{"status":"watching","score":8,"num_episodes_watched":9,"updated_at":"2024-01-02T03:04:05+00:00"}},
        {"node":{"id":1535,"title":"Death Note","num_episodes":37},
         "list_status":{"status":"completed","score":0,"num_episodes_watched":37,"updated_at":"2024-02-01T00:00:00+00:00"}}
    ]}"#;

    let (base, handle) = mock_server(vec![("200 OK", library)]);

    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");

    let mut local = AnimeProgress::new(21, "Frieren");
    local.episode = 9;
    local.position_seconds = 754;
    database
        .upsert_progress_at(&local, Some(1_600_000_000))
        .expect("progreso local anterior al cambio remoto");

    let client = MalClient::with_endpoint(&base);
    let outcome = pull_mal_library(&database, None, &client).expect("importación");

    assert_eq!(outcome.imported, 2);
    assert_eq!(outcome.skipped, 0);

    let frieren = database
        .get_progress(21)
        .expect("lectura")
        .expect("Frieren");
    assert_eq!(frieren.episode, 9);
    assert_eq!(frieren.position_seconds, 754);
    assert_eq!(frieren.score, Some(8));
    assert_eq!(frieren.total_episodes, Some(28));

    let death_note = database
        .get_progress(1535)
        .expect("lectura")
        .expect("Death Note");
    assert_eq!(death_note.status, MediaStatus::Completed);
    assert_eq!(death_note.score, None);
    assert_eq!(death_note.position_seconds, 0);

    handle.join().expect("servidor");
}

#[test]
fn newer_local_changes_are_kept_and_queued_for_mal() {
    let library = r#"{"data":[
        {"node":{"id":21,"title":"Frieren","num_episodes":28},
         "list_status":{"status":"watching","score":8,"num_episodes_watched":2,"updated_at":"2024-01-02T03:04:05+00:00"}}
    ]}"#;

    let (base, handle) = mock_server(vec![("200 OK", library)]);

    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");

    let mut local = AnimeProgress::new(21, "Frieren");
    local.episode = 11;
    local.status = MediaStatus::Paused;
    database.upsert_progress(&local).expect("progreso local");

    let client = MalClient::with_endpoint(&base);
    let outcome = pull_mal_library(&database, None, &client).expect("importación");

    assert_eq!(outcome.imported, 0);
    assert_eq!(outcome.skipped, 1);

    let kept = database
        .get_progress(21)
        .expect("lectura")
        .expect("Frieren");
    assert_eq!(kept.episode, 11);
    assert_eq!(kept.status, MediaStatus::Paused);
    // La nota remota se hereda aunque el progreso local mande.
    assert_eq!(kept.score, Some(8));

    let pending = database.list_pending_sync(PROVIDER_MAL).expect("cola");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].episode, 11);

    handle.join().expect("servidor");
}
