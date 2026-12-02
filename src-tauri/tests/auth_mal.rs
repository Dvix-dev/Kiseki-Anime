//! Tests del flujo OAuth2 de MyAnimeList (PKCE plain y autenticación Basic).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use kiseki_anime_lib::auth::mal::{MalOAuth, PROVIDER_MAL};
use kiseki_anime_lib::auth::AuthError;

const REDIRECT_URI: &str = "http://127.0.0.1:1422/auth/mal/callback";

fn oauth() -> MalOAuth {
    MalOAuth::new("123", "secreto", REDIRECT_URI).expect("configuración válida")
}

fn mock_server(status: &'static str, body: &'static str) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("listener de pruebas");
    let address = listener.local_addr().expect("dirección local");

    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("petición recibida");
        let mut buffer = [0u8; 8192];
        let read = stream.read(&mut buffer).expect("lectura");
        let request = String::from_utf8_lossy(&buffer[..read]).to_string();

        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(response.as_bytes()).expect("respuesta");
        request
    });

    (format!("http://{address}/token"), handle)
}

#[test]
fn authorize_url_uses_plain_pkce_and_encodes_the_redirect() {
    let url = oauth().authorize_url("estado-123", "verificador-456");

    assert!(url.starts_with("https://myanimelist.net/v1/oauth2/authorize?"));
    assert!(url.contains("response_type=code"));
    assert!(url.contains("client_id=123"));
    assert!(url.contains("state=estado-123"));
    assert!(url.contains("code_challenge=verificador-456"));
    assert!(url.contains("code_challenge_method=plain"));
    assert!(url.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A1422%2Fauth%2Fmal%2Fcallback"));
}

#[test]
fn credentials_are_read_from_environment() {
    assert!(matches!(
        MalOAuth::from_env(),
        Err(AuthError::MissingConfig(_))
    ));
}

#[test]
fn exchange_code_authenticates_with_basic_and_returns_tokens() {
    let (token_url, handle) = mock_server(
        "200 OK",
        r#"{"access_token":"token-mal","refresh_token":"refresh-mal","token_type":"Bearer","expires_in":2678400}"#,
    );

    let oauth = MalOAuth::with_endpoints(
        "123",
        "secreto",
        REDIRECT_URI,
        "https://myanimelist.net/v1/oauth2/authorize",
        &token_url,
    )
    .expect("configuración válida");

    let token = oauth
        .exchange_code("codigo-1", "verificador-1")
        .expect("canje");

    assert_eq!(token.access_token, "token-mal");
    assert_eq!(token.refresh_token.as_deref(), Some("refresh-mal"));
    assert!(token.expires_at > 0);
    assert_eq!(token.to_stored(PROVIDER_MAL).provider, "mal");

    let request = handle.join().expect("servidor de pruebas");
    assert!(request.starts_with("POST /token"));
    assert!(request.to_lowercase().contains("authorization: basic "));
    assert!(request.contains("Basic MTIzOnNlY3JldG8="));
    assert!(request.contains("grant_type=authorization_code"));
    assert!(request.contains("code=codigo-1"));
    assert!(request.contains("code_verifier=verificador-1"));
    assert!(request.contains("client_id=123"));
}

#[test]
fn exchange_code_surfaces_provider_errors() {
    let (token_url, handle) = mock_server("400 Bad Request", r#"{"error":"invalid_grant"}"#);

    let oauth = MalOAuth::with_endpoints(
        "123",
        "secreto",
        REDIRECT_URI,
        "https://myanimelist.net/v1/oauth2/authorize",
        &token_url,
    )
    .expect("configuración válida");

    assert!(matches!(
        oauth.exchange_code("caducado", "verificador"),
        Err(AuthError::Provider(_))
    ));
    handle.join().expect("servidor de pruebas");
}

#[test]
fn refresh_posts_refresh_token_grant() {
    let (token_url, handle) = mock_server(
        "200 OK",
        r#"{"access_token":"nuevo","token_type":"Bearer","expires_in":3600}"#,
    );

    let oauth = MalOAuth::with_endpoints(
        "123",
        "secreto",
        REDIRECT_URI,
        "https://myanimelist.net/v1/oauth2/authorize",
        &token_url,
    )
    .expect("configuración válida");

    let token = oauth.refresh("refresh-mal").expect("renovación");
    assert_eq!(token.access_token, "nuevo");
    assert_eq!(token.refresh_token, None);

    let request = handle.join().expect("servidor de pruebas");
    assert!(request.contains("grant_type=refresh_token"));
    assert!(request.contains("refresh_token=refresh-mal"));
    assert!(request.contains("Basic MTIzOnNlY3JldG8="));
}

#[test]
fn invalid_redirect_uri_is_rejected() {
    assert!(matches!(
        MalOAuth::new("123", "secreto", "no-es-una-url"),
        Err(AuthError::InvalidRedirectUri(_))
    ));
}
