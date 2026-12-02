//! Tests del flujo OAuth2 de AniList (PKCE, callback y canje del código).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use kiseki_anime_lib::auth::{parse_callback, AniListOAuth, AuthError, PkcePair, PROVIDER_ANILIST};

const REDIRECT_URI: &str = "http://127.0.0.1:1421/auth/anilist/callback";

fn oauth() -> AniListOAuth {
    AniListOAuth::new("123", "secreto", REDIRECT_URI).expect("configuración válida")
}

/// Levanta un servidor HTTP de un solo uso y devuelve su URL y la petición recibida.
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
fn pkce_matches_the_rfc7636_vector() {
    let pair = PkcePair::from_verifier("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk");

    assert_eq!(
        pair.challenge,
        "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    );
}

#[test]
fn generated_pkce_is_url_safe_and_unique() {
    let first = PkcePair::generate();
    let second = PkcePair::generate();

    assert_ne!(first.verifier, second.verifier);
    assert!(first
        .verifier
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || "-_".contains(character)));
    assert_eq!(PkcePair::from_verifier(&first.verifier), first);
}

#[test]
fn authorize_url_carries_pkce_and_encoded_redirect() {
    let url = oauth().authorize_url("estado-123", "reto-456");

    assert!(url.starts_with("https://anilist.co/api/v2/oauth/authorize?"));
    assert!(url.contains("client_id=123"));
    assert!(url.contains("response_type=code"));
    assert!(url.contains("state=estado-123"));
    assert!(url.contains("code_challenge=reto-456"));
    assert!(url.contains("code_challenge_method=S256"));
    assert!(url.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A1421%2Fauth%2Fanilist%2Fcallback"));
}

#[test]
fn credentials_are_read_from_environment() {
    assert!(matches!(
        AniListOAuth::from_env(),
        Err(AuthError::MissingConfig(_))
    ));
}

#[test]
fn callback_parsing_extracts_code_and_state() {
    let request =
        "GET /auth/anilist/callback?code=abc123&state=xyz HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n";
    let params = parse_callback(request).expect("callback válido");

    assert_eq!(params.code.as_deref(), Some("abc123"));
    assert_eq!(params.state.as_deref(), Some("xyz"));
    assert_eq!(params.error, None);
}

#[test]
fn callback_parsing_reports_denied_authorization() {
    let request = "GET /auth/anilist/callback?error=access_denied&state=xyz HTTP/1.1\r\n\r\n";
    let params = parse_callback(request).expect("callback válido");

    assert_eq!(params.error.as_deref(), Some("access_denied"));
    assert_eq!(params.code, None);
}

#[test]
fn callback_parsing_rejects_malformed_requests() {
    assert!(matches!(
        parse_callback(""),
        Err(AuthError::InvalidCallback(_))
    ));
    assert!(matches!(
        parse_callback("GET\r\n\r\n"),
        Err(AuthError::InvalidCallback(_))
    ));
}

#[test]
fn exchange_code_posts_form_and_returns_tokens() {
    let (token_url, handle) = mock_server(
        "200 OK",
        r#"{"access_token":"token-abc","refresh_token":"refresh-abc","token_type":"Bearer","expires_in":3600}"#,
    );

    let oauth = AniListOAuth::with_endpoints(
        "123",
        "secreto",
        REDIRECT_URI,
        "https://anilist.co/api/v2/oauth/authorize",
        &token_url,
    )
    .expect("configuración válida");

    let token = oauth
        .exchange_code("codigo-1", "verificador-1")
        .expect("canje");

    assert_eq!(token.access_token, "token-abc");
    assert_eq!(token.refresh_token.as_deref(), Some("refresh-abc"));
    assert_eq!(token.token_type, "Bearer");
    assert!(token.expires_at > 0);
    assert_eq!(token.to_stored(PROVIDER_ANILIST).provider, "anilist");

    let request = handle.join().expect("servidor de pruebas");
    assert!(request.starts_with("POST /token"));
    assert!(request.contains("grant_type=authorization_code"));
    assert!(request.contains("code=codigo-1"));
    assert!(request.contains("code_verifier=verificador-1"));
}

#[test]
fn exchange_code_surfaces_provider_errors() {
    let (token_url, handle) = mock_server("400 Bad Request", r#"{"error":"invalid_grant"}"#);

    let oauth = AniListOAuth::with_endpoints(
        "123",
        "secreto",
        REDIRECT_URI,
        "https://anilist.co/api/v2/oauth/authorize",
        &token_url,
    )
    .expect("configuración válida");

    let result = oauth.exchange_code("caducado", "verificador");

    assert!(matches!(result, Err(AuthError::Provider(_))));
    handle.join().expect("servidor de pruebas");
}

#[test]
fn refresh_posts_refresh_token_grant() {
    let (token_url, handle) = mock_server(
        "200 OK",
        r#"{"access_token":"nuevo","token_type":"Bearer","expires_in":3600}"#,
    );

    let oauth = AniListOAuth::with_endpoints(
        "123",
        "secreto",
        REDIRECT_URI,
        "https://anilist.co/api/v2/oauth/authorize",
        &token_url,
    )
    .expect("configuración válida");

    let token = oauth.refresh("refresh-abc").expect("renovación");
    assert_eq!(token.access_token, "nuevo");
    assert_eq!(token.refresh_token, None);

    let request = handle.join().expect("servidor de pruebas");
    assert!(request.contains("grant_type=refresh_token"));
    assert!(request.contains("refresh_token=refresh-abc"));
}
