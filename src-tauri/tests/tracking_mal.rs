//! Tests del cliente REST de MyAnimeList y de las marcas ISO-8601.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use kiseki_anime_lib::db::MediaStatus;
use kiseki_anime_lib::tracking::mal::{mal_status, status_from_mal, MalClient, MAL_API_URL};
use kiseki_anime_lib::tracking::{seconds_from_iso8601, TrackingError};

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

#[test]
fn iso8601_is_converted_to_unix_seconds() {
    assert_eq!(
        seconds_from_iso8601("2024-01-02T03:04:05+00:00"),
        Some(1_704_164_645)
    );
    assert_eq!(
        seconds_from_iso8601("2024-01-02T03:04:05Z"),
        Some(1_704_164_645)
    );
    assert_eq!(
        seconds_from_iso8601("2024-01-02T04:04:05+01:00"),
        Some(1_704_164_645)
    );
    assert_eq!(
        seconds_from_iso8601("2024-01-02T02:04:05-01:00"),
        Some(1_704_164_645)
    );
    assert_eq!(seconds_from_iso8601("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(
        seconds_from_iso8601("2024-01-02T03:04:05.123+00:00"),
        Some(1_704_164_645)
    );
    assert_eq!(seconds_from_iso8601("ayer"), None);
    assert_eq!(seconds_from_iso8601("2024-13-02T03:04:05Z"), None);
}

#[test]
fn mal_statuses_map_both_ways() {
    assert_eq!(status_from_mal("watching"), Some(MediaStatus::Watching));
    assert_eq!(status_from_mal("completed"), Some(MediaStatus::Completed));
    assert_eq!(status_from_mal("on_hold"), Some(MediaStatus::Paused));
    assert_eq!(status_from_mal("dropped"), Some(MediaStatus::Dropped));
    assert_eq!(
        status_from_mal("plan_to_watch"),
        Some(MediaStatus::Planning)
    );
    assert_eq!(status_from_mal("desconocido"), None);

    assert_eq!(mal_status(MediaStatus::Watching), "watching");
    assert_eq!(mal_status(MediaStatus::Completed), "completed");
    assert_eq!(mal_status(MediaStatus::Paused), "on_hold");
    assert_eq!(mal_status(MediaStatus::Dropped), "dropped");
    assert_eq!(mal_status(MediaStatus::Planning), "plan_to_watch");
}

#[test]
fn viewer_returns_the_connected_account() {
    let user = r#"{"id":7,"name":"kiseki_dev","picture":"https://example.com/a.png"}"#;
    let (base, handle) = mock_server(vec![("200 OK", user)]);

    let client = MalClient::with_endpoint(&base);
    let viewer = client.viewer("token-mal").expect("cuenta");

    assert_eq!(viewer.id, 7);
    assert_eq!(viewer.name, "kiseki_dev");
    assert_eq!(
        viewer.avatar_url.as_deref(),
        Some("https://example.com/a.png")
    );

    let requests = handle.join().expect("servidor");
    assert!(requests[0].starts_with("GET /users/@me "));
    assert!(requests[0].contains("Bearer token-mal"));
}

#[test]
fn library_is_normalized_to_the_local_model() {
    let library = r#"{"data":[
        {"node":{"id":21,"title":"Frieren","num_episodes":28},
         "list_status":{"status":"watching","score":8,"num_episodes_watched":9,"updated_at":"2024-01-02T03:04:05+00:00"}},
        {"node":{"id":1535,"title":"Death Note","num_episodes":37},
         "list_status":{"status":"on_hold","score":0,"num_episodes_watched":12,"updated_at":"2024-02-01T00:00:00+00:00"}},
        {"node":{"id":77,"num_episodes":null},
         "list_status":{"status":"weird"}},
        {"node":{"id":88,"title":"Sin estado"}}
    ]}"#;

    let (base, handle) = mock_server(vec![("200 OK", library)]);

    let client = MalClient::with_endpoint(&base);
    let entries = client.library("token-mal").expect("biblioteca");

    assert_eq!(entries.len(), 2);

    assert_eq!(entries[0].media_id, 21);
    assert_eq!(entries[0].title, "Frieren");
    assert_eq!(entries[0].progress, 9);
    assert_eq!(entries[0].total_episodes, Some(28));
    assert_eq!(entries[0].status, MediaStatus::Watching);
    assert_eq!(entries[0].score, Some(8));
    assert_eq!(entries[0].updated_at, Some(1_704_164_645));

    assert_eq!(entries[1].status, MediaStatus::Paused);
    assert_eq!(entries[1].score, None);

    let requests = handle.join().expect("servidor");
    assert!(requests[0].starts_with("GET /users/@me/animelist?"));
    assert!(requests[0].contains("fields=list_status"));
    assert!(requests[0].contains("nsfw=true"));
}

#[test]
fn save_entry_patches_the_list_status() {
    let (base, handle) = mock_server(vec![(
        "200 OK",
        r#"{"status":"on_hold","num_episodes_watched":4}"#,
    )]);

    let client = MalClient::with_endpoint(&base);
    client
        .save_entry("token-mal", 21, 4, MediaStatus::Paused)
        .expect("envío");

    let requests = handle.join().expect("servidor");
    assert!(requests[0].starts_with("PATCH /anime/21/my_list_status "));
    assert!(requests[0].contains("status=on_hold"));
    assert!(requests[0].contains("num_watched_episodes=4"));
    assert!(requests[0].contains("Bearer token-mal"));
}

#[test]
fn provider_errors_are_surfaced() {
    let (base, handle) = mock_server(vec![("404 Not Found", r#"{"error":"not_found"}"#)]);

    let client = MalClient::with_endpoint(&base);

    match client.library("token-mal") {
        Err(TrackingError::Provider(message)) => assert!(message.contains("404")),
        other => panic!("se esperaba un error del proveedor, se obtuvo {other:?}"),
    }

    handle.join().expect("servidor");
}

#[test]
fn unauthorized_responses_are_reported() {
    let (base, handle) = mock_server(vec![("401 Unauthorized", r#"{"error":"invalid_token"}"#)]);

    let client = MalClient::with_endpoint(&base);

    assert!(matches!(
        client.library("token-caducado"),
        Err(TrackingError::Unauthorized)
    ));

    handle.join().expect("servidor");
}

#[test]
fn default_endpoint_is_the_official_api() {
    assert_eq!(MAL_API_URL, "https://api.myanimelist.net/v2");
}
