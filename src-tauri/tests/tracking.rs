//! Tests del cliente GraphQL de AniList y de la renovación de sesión.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use kiseki_anime_lib::auth::AniListOAuth;
use kiseki_anime_lib::db::{Database, StoredToken};
use kiseki_anime_lib::tracking::anilist::{
    connected_viewer, AniListClient, SearchFilters, TrackingError,
};

const REDIRECT_URI: &str = "http://127.0.0.1:1421/auth/anilist/callback";

/// Servidor HTTP que responde a `responses.len()` peticiones en orden.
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

fn stored_token(expires_at: i64) -> StoredToken {
    StoredToken {
        provider: "anilist".to_string(),
        access_token: "token-actual".to_string(),
        refresh_token: Some("refresh-actual".to_string()),
        token_type: "Bearer".to_string(),
        expires_at,
    }
}

fn future_timestamp() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("reloj")
        .as_secs() as i64
        + 3600
}

#[test]
fn viewer_returns_the_connected_account() {
    let (base, handle) = mock_server(vec![(
        "200 OK",
        r#"{"data":{"Viewer":{"id":42,"name":"kiseki_dev","avatar":{"large":"https://example.com/a.png"}}}}"#,
    )]);

    let database = Database::open_in_memory().expect("base de datos");
    database
        .save_token(&stored_token(future_timestamp()))
        .expect("token");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let viewer = connected_viewer(&database, None, &client).expect("cuenta");

    assert_eq!(viewer.id, 42);
    assert_eq!(viewer.name, "kiseki_dev");
    assert_eq!(
        viewer.avatar_url.as_deref(),
        Some("https://example.com/a.png")
    );

    let requests = handle.join().expect("servidor");
    assert!(requests[0].starts_with("POST /graphql"));
    assert!(requests[0].contains("Bearer token-actual"));
}

#[test]
fn trending_returns_releasing_anime_without_authentication() {
    let payload = r#"{"data":{"Page":{"media":[
        {"id":21,"title":{"userPreferred":"Frieren"},"coverImage":{"large":"https://example.com/frieren.jpg"},"episodes":28},
        {"id":77,"title":null,"coverImage":null,"episodes":null}
    ]}}}"#;

    let (base, handle) = mock_server(vec![("200 OK", payload)]);

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let media = client.trending().expect("catálogo");

    assert_eq!(media.len(), 2);
    assert_eq!(media[0].id, 21);
    assert_eq!(media[0].title, "Frieren");
    assert_eq!(
        media[0].cover_url.as_deref(),
        Some("https://example.com/frieren.jpg")
    );
    assert_eq!(media[0].episodes, Some(28));

    assert_eq!(media[1].title, "Anime 77");
    assert_eq!(media[1].cover_url, None);
    assert_eq!(media[1].episodes, None);

    let requests = handle.join().expect("servidor");
    assert!(requests[0].contains("TRENDING_DESC"));
    assert!(requests[0].contains("RELEASING"));
    assert!(!requests[0].contains("Bearer"));
}

#[test]
fn empty_trending_page_returns_no_media() {
    let (base, handle) = mock_server(vec![("200 OK", r#"{"data":{"Page":{"media":[]}}}"#)]);

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));

    assert!(client.trending().expect("catálogo").is_empty());
    handle.join().expect("servidor");
}

#[test]
fn search_sends_filters_and_returns_metadata() {
    let payload = r#"{"data":{"Page":{"media":[
        {"id":5,"title":{"userPreferred":"Bocchi the Rock!"},"coverImage":{"large":"https://example.com/bocchi.jpg"},"episodes":12,"format":"TV","status":"FINISHED","seasonYear":2022,"averageScore":86}
    ]}}}"#;

    let (base, handle) = mock_server(vec![("200 OK", payload)]);

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let filters = SearchFilters {
        search: "  bocchi  ".to_string(),
        genre: Some("Comedy".to_string()),
        year: Some(2022),
        format: Some("TV".to_string()),
        status: Some("FINISHED".to_string()),
    };

    let media = client.search(&filters).expect("búsqueda");

    assert_eq!(media.len(), 1);
    assert_eq!(media[0].title, "Bocchi the Rock!");
    assert_eq!(media[0].format.as_deref(), Some("TV"));
    assert_eq!(media[0].status.as_deref(), Some("FINISHED"));
    assert_eq!(media[0].season_year, Some(2022));
    assert_eq!(media[0].average_score, Some(86));

    let requests = handle.join().expect("servidor");
    assert!(requests[0].contains(r#""search":"bocchi""#));
    assert!(requests[0].contains(r#""genre":"Comedy""#));
    assert!(requests[0].contains(r#""year":2022"#));
    assert!(requests[0].contains("SEARCH_MATCH"));
    assert!(!requests[0].contains("Bearer"));
}

#[test]
fn search_without_text_sorts_by_popularity_and_omits_empty_filters() {
    let (base, handle) = mock_server(vec![("200 OK", r#"{"data":{"Page":{"media":[]}}}"#)]);

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let filters = SearchFilters {
        search: "   ".to_string(),
        genre: Some(String::new()),
        ..SearchFilters::default()
    };

    assert!(client.search(&filters).expect("búsqueda").is_empty());

    let requests = handle.join().expect("servidor");
    assert!(requests[0].contains(r#""sort":["POPULARITY_DESC"]"#));
    assert!(requests[0].contains(r#""search":null"#));
    assert!(requests[0].contains(r#""genre":null"#));
}

#[test]
fn detail_returns_synopsis_and_episode_metadata() {
    let payload = r#"{"data":{"Media":{
        "id":21,"idMal":52991,"title":{"userPreferred":"Frieren"},
        "description":"Una maga <i>elfa</i>.<br>Viaja al norte.",
        "coverImage":{"large":"https://example.com/frieren.jpg"},
        "bannerImage":"https://example.com/frieren-banner.jpg",
        "episodes":28,"duration":24,"format":"TV","status":"FINISHED",
        "seasonYear":2023,"averageScore":87,"genres":["Adventure","Fantasy"]
    }}}"#;

    let (base, handle) = mock_server(vec![("200 OK", payload)]);

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let detail = client.detail(21).expect("ficha");

    assert_eq!(detail.title, "Frieren");
    assert_eq!(
        detail.description.as_deref(),
        Some("Una maga elfa.\nViaja al norte.")
    );
    assert_eq!(
        detail.banner_url.as_deref(),
        Some("https://example.com/frieren-banner.jpg")
    );
    assert_eq!(detail.id_mal, Some(52991));
    assert_eq!(detail.episodes, Some(28));
    assert_eq!(detail.duration, Some(24));
    assert_eq!(detail.season_year, Some(2023));
    assert_eq!(detail.average_score, Some(87));
    assert_eq!(detail.genres, vec!["Adventure", "Fantasy"]);

    let requests = handle.join().expect("servidor");
    assert!(requests[0].contains("Media(id:"));
    assert!(requests[0].contains(r#""id":21"#));
    assert!(!requests[0].contains("Bearer"));
}

#[test]
fn viewer_requires_a_stored_token() {
    let database = Database::open_in_memory().expect("base de datos");
    let client = AniListClient::with_endpoint("http://127.0.0.1:9/graphql");

    assert!(matches!(
        connected_viewer(&database, None, &client),
        Err(TrackingError::NotConnected)
    ));
}

#[test]
fn expired_token_is_refreshed_before_querying() {
    let (base, handle) = mock_server(vec![
        (
            "200 OK",
            r#"{"access_token":"token-renovado","refresh_token":"refresh-nuevo","token_type":"Bearer","expires_in":3600}"#,
        ),
        (
            "200 OK",
            r#"{"data":{"Viewer":{"id":7,"name":"renovado_ok","avatar":null}}}"#,
        ),
    ]);

    let database = Database::open_in_memory().expect("base de datos");
    database
        .save_token(&stored_token(1))
        .expect("token caducado");

    let oauth = AniListOAuth::with_endpoints(
        "123",
        "secreto",
        REDIRECT_URI,
        "https://anilist.co/api/v2/oauth/authorize",
        format!("{base}/token"),
    )
    .expect("oauth");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let viewer = connected_viewer(&database, Some(&oauth), &client).expect("cuenta");

    assert_eq!(viewer.name, "renovado_ok");
    assert_eq!(viewer.avatar_url, None);

    let stored = database
        .get_token("anilist")
        .expect("lectura")
        .expect("token");
    assert_eq!(stored.access_token, "token-renovado");
    assert_eq!(stored.refresh_token.as_deref(), Some("refresh-nuevo"));

    let requests = handle.join().expect("servidor");
    assert!(requests[0].starts_with("POST /token"));
    assert!(requests[0].contains("grant_type=refresh_token"));
    assert!(requests[1].starts_with("POST /graphql"));
    assert!(requests[1].contains("Bearer token-renovado"));
}

#[test]
fn unauthorized_response_triggers_one_refresh_and_retry() {
    let (base, handle) = mock_server(vec![
        ("401 Unauthorized", r#"{"error":"invalid_token"}"#),
        (
            "200 OK",
            r#"{"access_token":"token-nuevo","token_type":"Bearer","expires_in":3600}"#,
        ),
        (
            "200 OK",
            r#"{"data":{"Viewer":{"id":9,"name":"reintentado"}}}"#,
        ),
    ]);

    let database = Database::open_in_memory().expect("base de datos");
    database
        .save_token(&stored_token(future_timestamp()))
        .expect("token");

    let oauth = AniListOAuth::with_endpoints(
        "123",
        "secreto",
        REDIRECT_URI,
        "https://anilist.co/api/v2/oauth/authorize",
        format!("{base}/token"),
    )
    .expect("oauth");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let viewer = connected_viewer(&database, Some(&oauth), &client).expect("cuenta");

    assert_eq!(viewer.name, "reintentado");
    handle.join().expect("servidor");
}

#[test]
fn missing_refresh_token_reports_expired_session() {
    let (base, handle) = mock_server(vec![("401 Unauthorized", "{}")]);

    let database = Database::open_in_memory().expect("base de datos");
    let mut token = stored_token(future_timestamp());
    token.refresh_token = None;
    database.save_token(&token).expect("token");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));
    let result = connected_viewer(&database, None, &client);

    assert!(matches!(result, Err(TrackingError::SessionExpired)));
    handle.join().expect("servidor");
}

#[test]
fn graphql_errors_are_surfaced() {
    let (base, handle) = mock_server(vec![(
        "200 OK",
        r#"{"errors":[{"message":"Invalid token"}]}"#,
    )]);

    let database = Database::open_in_memory().expect("base de datos");
    database
        .save_token(&stored_token(future_timestamp()))
        .expect("token");

    let client = AniListClient::with_endpoint(format!("{base}/graphql"));

    match connected_viewer(&database, None, &client) {
        Err(TrackingError::GraphQl(message)) => assert!(message.contains("Invalid token")),
        other => panic!("se esperaba error GraphQL, se obtuvo {other:?}"),
    }

    handle.join().expect("servidor");
}
