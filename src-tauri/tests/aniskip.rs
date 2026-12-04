//! Tests del cliente de AniSkip con un servidor simulado.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use kiseki_anime_lib::player::aniskip::{AniSkipClient, SkipKind};
use kiseki_anime_lib::player::PlayerError;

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

    (format!("http://{address}"), handle)
}

#[test]
fn parses_opening_and_ending_times() {
    let payload = r#"{"found":true,"results":[
        {"interval":{"startTime":12.5,"endTime":102.4},"skipType":"op","episodeLength":1440},
        {"interval":{"startTime":1320.0,"endTime":1400.0},"skipType":"ed","episodeLength":1440},
        {"interval":{"startTime":0.0,"endTime":10.0},"skipType":"recap","episodeLength":1440}
    ]}"#;

    let (base, handle) = mock_server("200 OK", payload);
    let client = AniSkipClient::with_endpoint(format!("{base}/skip-times"));

    let times = client.skip_times(21, 3, Some(1440)).expect("tiempos");

    assert_eq!(times.len(), 2);
    assert_eq!(times[0].kind, SkipKind::Opening);
    assert_eq!(times[0].start_seconds, 12.5);
    assert_eq!(times[0].end_seconds, 102.4);
    assert_eq!(times[1].kind, SkipKind::Ending);

    let request = handle.join().expect("servidor");
    assert!(request.starts_with("GET /skip-times/21/3?"));
    assert!(request.contains("types%5B%5D=op"));
    assert!(request.contains("types%5B%5D=ed"));
    assert!(request.contains("episodeLength=1440"));
}

#[test]
fn missing_length_queries_every_release() {
    let (base, handle) = mock_server(
        "200 OK",
        r#"{"found":false,"results":[],"message":"No skip times found"}"#,
    );

    let client = AniSkipClient::with_endpoint(format!("{base}/skip-times"));
    let times = client.skip_times(21, 1, None).expect("tiempos");

    assert!(times.is_empty());

    // AniSkip responde 400 si falta el parámetro: sin duración se pide con 0.
    let request = handle.join().expect("servidor");
    assert!(request.contains("episodeLength=0"));
}

#[test]
fn not_found_returns_an_empty_list() {
    let (base, handle) = mock_server("404 Not Found", r#"{"message":"Not found"}"#);

    let client = AniSkipClient::with_endpoint(format!("{base}/skip-times"));

    assert!(client.skip_times(21, 1, None).expect("tiempos").is_empty());
    handle.join().expect("servidor");
}

#[test]
fn server_errors_are_surfaced() {
    let (base, handle) = mock_server("500 Internal Server Error", "boom");

    let client = AniSkipClient::with_endpoint(format!("{base}/skip-times"));
    let result = client.skip_times(21, 1, None);

    assert!(matches!(result, Err(PlayerError::Http(message)) if message.contains("500")));
    handle.join().expect("servidor");
}
