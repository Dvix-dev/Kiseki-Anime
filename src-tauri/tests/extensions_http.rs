//! Tests del cliente HTTP que ejecuta el contrato de una extensión.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use kiseki_anime_lib::db::{Database, InstalledExtension};
use kiseki_anime_lib::extensions::{
    installed_extension, ExtensionError, HttpExtension, SearchQuery, SourceExtension, StreamRequest,
};

/// Servidor HTTP que atiende una única llamada y devuelve la petición recibida.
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

fn installed(base_url: &str) -> InstalledExtension {
    let manifest = serde_json::json!({
        "id": "mock-provider",
        "name": "Mock Provider",
        "version": "1.0.0",
        "baseUrl": base_url,
        "languages": ["es"],
        "capabilities": ["search", "anime-info", "episodes", "stream-sources"],
    });

    InstalledExtension {
        id: "mock-provider".to_string(),
        name: "Mock Provider".to_string(),
        version: "1.0.0".to_string(),
        manifest_url: None,
        manifest_json: Some(manifest.to_string()),
        enabled: true,
        installed_at: String::new(),
    }
}

#[test]
fn search_sends_method_and_params() {
    let payload = r#"{"result":[{"id":"bbb","title":"Big Buck Bunny","year":2008}]}"#;
    let (base, handle) = mock_server("200 OK", payload);

    let extension = HttpExtension::from_installed(&installed(&base)).expect("extensión");
    let results = extension
        .search(&SearchQuery {
            query: "bunny".to_string(),
            language: "es".to_string(),
        })
        .expect("búsqueda");

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].title, "Big Buck Bunny");
    assert_eq!(results[0].year, Some(2008));

    let request = handle.join().expect("servidor");
    assert!(request.starts_with("POST /"));
    assert!(request.contains(r#""method":"search""#));
    assert!(request.contains(r#""query":"bunny""#));
    assert!(request.contains(r#""language":"es""#));
}

#[test]
fn stream_sources_uses_the_contract_method_name() {
    let (base, handle) = mock_server("200 OK", r#"{"result":[]}"#);

    let extension = HttpExtension::from_installed(&installed(&base)).expect("extensión");
    let sources = extension
        .stream_sources(&StreamRequest {
            anime_id: "bbb".to_string(),
            episode: 1,
            audio_language: "es".to_string(),
            subtitle_languages: vec!["es".to_string()],
        })
        .expect("fuentes");

    assert!(sources.is_empty());

    let request = handle.join().expect("servidor");
    assert!(request.contains(r#""method":"getStreamSources""#));
    assert!(request.contains(r#""audioLanguage":"es""#));
    assert!(request.contains(r#""subtitleLanguages":["es"]"#));
}

#[test]
fn error_reply_is_surfaced() {
    let (base, handle) = mock_server("200 OK", r#"{"error":"sin resultados"}"#);

    let extension = HttpExtension::from_installed(&installed(&base)).expect("extensión");
    let result = extension.search(&SearchQuery {
        query: "nada".to_string(),
        language: "es".to_string(),
    });

    assert!(matches!(result, Err(ExtensionError::Failed(message)) if message == "sin resultados"));
    handle.join().expect("servidor");
}

#[test]
fn http_errors_are_surfaced() {
    let (base, handle) = mock_server("503 Service Unavailable", "down");

    let extension = HttpExtension::from_installed(&installed(&base)).expect("extensión");
    let result = extension.search(&SearchQuery {
        query: "bunny".to_string(),
        language: "es".to_string(),
    });

    assert!(matches!(result, Err(ExtensionError::Failed(message)) if message.contains("503")));
    handle.join().expect("servidor");
}

#[test]
fn installed_extensions_can_be_opened_only_when_enabled() {
    let database = Database::open_in_memory().expect("base de datos");
    database
        .install_extension(&installed("http://127.0.0.1:9"))
        .expect("instalación");

    let extension = installed_extension(&database, "mock-provider").expect("extensión abierta");
    assert_eq!(extension.manifest().id, "mock-provider");

    database
        .set_extension_enabled("mock-provider", false)
        .expect("desactivación");
    assert!(
        matches!(installed_extension(&database, "mock-provider"), Err(ExtensionError::Failed(message)) if message.contains("desactivada"))
    );

    assert!(
        matches!(installed_extension(&database, "otra"), Err(ExtensionError::Failed(message)) if message.contains("no está instalada"))
    );
}

#[test]
fn installed_extension_without_manifest_cannot_be_loaded() {
    let mut extension = installed("https://example.com");
    extension.manifest_json = None;

    let result = HttpExtension::from_installed(&extension);

    assert!(
        matches!(result, Err(ExtensionError::Failed(message)) if message.contains("manifiesto guardado"))
    );
}
