//! Tests del cargador de manifiestos de extensiones.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use kiseki_anime_lib::db::Database;
use kiseki_anime_lib::extensions::{ExtensionError, ManifestLoader};

const MANIFEST: &str = r#"{"id":"mock-provider","name":"Mock Provider","version":"1.0.0","baseUrl":"https://example.com","languages":["es"],"capabilities":["search","stream-sources"]}"#;

/// Servidor HTTP que atiende una única petición con la respuesta indicada.
fn mock_server(status: &'static str, body: &'static str) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("listener de pruebas");
    let address = listener.local_addr().expect("dirección local");

    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("petición recibida");
        let mut buffer = [0u8; 4096];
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
fn installs_a_manifest_from_a_remote_url() {
    let (base, handle) = mock_server("200 OK", MANIFEST);
    let database = Database::open_in_memory().expect("base de datos");

    let url = format!("{base}/manifest.json");
    let installed = ManifestLoader::new()
        .install_url(&database, &url)
        .expect("instalación");

    assert_eq!(installed.id, "mock-provider");
    assert_eq!(installed.manifest_url.as_deref(), Some(url.as_str()));
    assert!(installed.enabled);

    let stored = database.list_extensions().expect("listado");
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].version, "1.0.0");
    assert!(stored[0].enabled);

    let request = handle.join().expect("servidor");
    assert!(request.starts_with("GET /manifest.json"));
}

#[test]
fn rejects_a_manifest_with_an_error_status() {
    let (base, handle) = mock_server("500 Internal Server Error", "boom");
    let database = Database::open_in_memory().expect("base de datos");

    let result = ManifestLoader::new().install_url(&database, &format!("{base}/manifest.json"));

    assert!(matches!(result, Err(ExtensionError::Failed(message)) if message.contains("500")));
    assert!(database.list_extensions().expect("listado").is_empty());

    handle.join().expect("servidor");
}

#[test]
fn rejects_non_http_manifest_urls_without_network_access() {
    let database = Database::open_in_memory().expect("base de datos");

    let result = ManifestLoader::new().install_url(&database, "ftp://example.com/manifest.json");

    assert!(matches!(result, Err(ExtensionError::Failed(message)) if message.contains("http(s)")));
    assert!(database.list_extensions().expect("listado").is_empty());
}

#[test]
fn installs_a_manifest_from_a_local_file() {
    let directory = tempfile::tempdir().expect("directorio temporal");
    let path = directory.path().join("manifest.json");
    std::fs::write(&path, MANIFEST).expect("manifiesto");

    let database = Database::open_in_memory().expect("base de datos");
    let installed = ManifestLoader::new()
        .install_file(&database, &path)
        .expect("instalación local");

    assert_eq!(installed.id, "mock-provider");
    assert_eq!(installed.manifest_url, None);

    let stored = database.list_extensions().expect("listado");
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].name, "Mock Provider");
}

#[test]
fn rejects_an_invalid_local_manifest() {
    let directory = tempfile::tempdir().expect("directorio temporal");
    let path = directory.path().join("manifest.json");
    std::fs::write(&path, r#"{"id":"Mock Provider"}"#).expect("manifiesto inválido");

    let database = Database::open_in_memory().expect("base de datos");
    let result = ManifestLoader::new().install_file(&database, &path);

    assert!(matches!(result, Err(ExtensionError::Failed(_))));
    assert!(database.list_extensions().expect("listado").is_empty());
}

#[test]
fn reports_a_missing_local_manifest() {
    let database = Database::open_in_memory().expect("base de datos");
    let result = ManifestLoader::new().install_file(&database, "/ruta/inexistente/manifest.json");

    assert!(
        matches!(result, Err(ExtensionError::Failed(message)) if message.contains("no se pudo leer"))
    );
}
