//! Tests de la cola de sincronización y del envío de progreso a AniList.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use kiseki_anime_lib::auth::{AniListOAuth, PROVIDER_ANILIST};
use kiseki_anime_lib::db::{AnimeProgress, Database, MediaStatus, StoredToken};
use kiseki_anime_lib::sync::{push_pending, SyncOutcome};
use kiseki_anime_lib::tracking::anilist::{AniListClient, TrackingError};

const REDIRECT_URI: &str = "http://127.0.0.1:1421/auth/anilist/callback";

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
        refresh_token: Some("refresh-valido".to_string()),
        token_type: "Bearer".to_string(),
        expires_at,
    }
}

fn database_with_progress() -> Database {
    let database = Database::open_in_memory().expect("base de datos");

    let mut first = AnimeProgress::new(21, "Frieren");
    first.episode = 3;
    database.upsert_progress(&first).expect("progreso");

    let mut second = AnimeProgress::new(1535, "Death Note");
    second.episode = 7;
    second.status = MediaStatus::Paused;
    database.upsert_progress(&second).expect("progreso");

    database
}

#[test]
fn enqueue_keeps_one_entry_per_anime() {
    let database = Database::open_in_memory().expect("base de datos");

    database
        .enqueue_sync(PROVIDER_ANILIST, 21, 1, MediaStatus::Watching)
        .expect("primera entrada");
    database
        .enqueue_sync(PROVIDER_ANILIST, 21, 4, MediaStatus::Completed)
        .expect("segunda entrada");

    let pending = database.list_pending_sync(PROVIDER_ANILIST).expect("cola");

    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].episode, 4);
    assert_eq!(pending[0].status, MediaStatus::Completed);
    assert_eq!(pending[0].attempts, 0);
}

#[test]
fn pending_changes_are_sent_and_queue_is_emptied() {
    let (base, handle) = mock_server(vec![
        ("200 OK", r#"{"data":{"SaveMediaListEntry":{"id":1}}}"#),
        ("200 OK", r#"{"data":{"SaveMediaListEntry":{"id":2}}}"#),
    ]);

    let database = database_with_progress();
    database.save_token(&token()).expect("token");
    database
        .enqueue_local_progress(PROVIDER_ANILIST)
        .expect("encolado");
    assert_eq!(
        database
            .pending_sync_count(PROVIDER_ANILIST)
            .expect("pendientes"),
        2
    );

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let outcome = push_pending(&database, None, &client).expect("sincronización");

    assert_eq!(
        outcome,
        SyncOutcome {
            synced: 2,
            pending: 0,
            last_error: None,
        }
    );

    let requests = handle.join().expect("servidor");
    assert!(requests
        .iter()
        .all(|request| request.contains("SaveMediaListEntry")));
    assert!(requests.iter().any(|request| request.contains("CURRENT")));
    assert!(requests.iter().any(|request| request.contains("PAUSED")));
    assert!(requests
        .iter()
        .any(|request| request.contains(r#""progress":3"#)));
}

#[test]
fn failed_entry_stays_pending_with_last_error() {
    let (base, handle) = mock_server(vec![(
        "500 Internal Server Error",
        r#"{"errors":[{"message":"boom"}]}"#,
    )]);

    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");
    database
        .enqueue_sync(PROVIDER_ANILIST, 21, 3, MediaStatus::Watching)
        .expect("encolado");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let outcome = push_pending(&database, None, &client).expect("sincronización");

    assert_eq!(outcome.synced, 0);
    assert_eq!(outcome.pending, 1);
    assert!(outcome.last_error.is_some());

    let pending = database.list_pending_sync(PROVIDER_ANILIST).expect("cola");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].attempts, 1);
    assert!(pending[0].last_error.is_some());

    handle.join().expect("servidor");
}

#[test]
fn unauthorized_entry_renews_the_session_and_retries() {
    let (base, handle) = mock_server(vec![
        ("401 Unauthorized", r#"{"error":"invalid_token"}"#),
        (
            "200 OK",
            r#"{"access_token":"token-nuevo","refresh_token":"refresh-nuevo","token_type":"Bearer","expires_in":3600}"#,
        ),
        ("200 OK", r#"{"data":{"SaveMediaListEntry":{"id":11}}}"#),
    ]);

    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");
    database
        .enqueue_sync(PROVIDER_ANILIST, 21, 3, MediaStatus::Watching)
        .expect("encolado");

    let oauth = AniListOAuth::with_endpoints(
        "123",
        "secreto",
        REDIRECT_URI,
        "https://anilist.co/api/v2/oauth/authorize",
        format!("{base}/token"),
    )
    .expect("oauth");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let outcome = push_pending(&database, Some(&oauth), &client).expect("sincronización");

    assert_eq!(outcome.synced, 1);
    assert_eq!(outcome.pending, 0);
    assert_eq!(
        database
            .get_token(PROVIDER_ANILIST)
            .expect("lectura")
            .expect("token")
            .access_token,
        "token-nuevo"
    );

    let requests = handle.join().expect("servidor");
    assert!(requests[0].contains("SaveMediaListEntry"));
    assert!(requests[1].starts_with("POST /token"));
    assert!(requests[2].contains("Bearer token-nuevo"));
}

#[test]
fn failed_entry_is_retried_on_the_next_attempt() {
    let (base, handle) = mock_server(vec![
        (
            "500 Internal Server Error",
            r#"{"errors":[{"message":"boom"}]}"#,
        ),
        ("200 OK", r#"{"data":{"SaveMediaListEntry":{"id":21}}}"#),
    ]);

    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");
    database
        .enqueue_sync(PROVIDER_ANILIST, 21, 3, MediaStatus::Watching)
        .expect("encolado");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));

    let first = push_pending(&database, None, &client).expect("primer intento");
    assert_eq!(first.synced, 0);
    assert_eq!(first.pending, 1);

    let second = push_pending(&database, None, &client).expect("reintento");
    assert_eq!(
        second,
        SyncOutcome {
            synced: 1,
            pending: 0,
            last_error: None,
        }
    );

    let requests = handle.join().expect("servidor");
    assert_eq!(requests.len(), 2);
    assert!(requests[1].contains(r#""progress":3"#));
}

#[test]
fn empty_queue_does_not_call_the_network() {
    let database = Database::open_in_memory().expect("base de datos");
    database.save_token(&token()).expect("token");

    let client = AniListClient::with_endpoint("http://127.0.0.1:9/graphql");
    let outcome = push_pending(&database, None, &client).expect("cola vacía");

    assert_eq!(
        outcome,
        SyncOutcome {
            synced: 0,
            pending: 0,
            last_error: None,
        }
    );
}

#[test]
fn sync_without_token_reports_not_connected() {
    let database = Database::open_in_memory().expect("base de datos");
    database
        .enqueue_sync(PROVIDER_ANILIST, 21, 3, MediaStatus::Watching)
        .expect("encolado");

    let client = AniListClient::with_endpoint("http://127.0.0.1:9/graphql");

    assert!(matches!(
        push_pending(&database, None, &client),
        Err(TrackingError::NotConnected)
    ));
}
