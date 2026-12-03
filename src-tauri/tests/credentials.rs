//! Tests de las credenciales OAuth configurables desde Ajustes.

use kiseki_anime_lib::credentials::{
    effective, is_secret_setting, save, view, CredentialInput, CredentialsError,
    ANILIST_CLIENT_SECRET_SETTING, ANILIST_DEFAULT_REDIRECT,
};
use kiseki_anime_lib::db::backup::export_backup;
use kiseki_anime_lib::db::Database;

fn input(client_id: &str, client_secret: &str, redirect_uri: &str) -> CredentialInput {
    CredentialInput {
        client_id: client_id.to_string(),
        client_secret: client_secret.to_string(),
        redirect_uri: redirect_uri.to_string(),
    }
}

#[test]
fn saves_credentials_and_never_returns_the_secret() {
    let database = Database::open_in_memory().expect("base de datos");

    let saved = save(&database, "anilist", input("1234", "super-secreto", "")).expect("guardar");

    assert_eq!(saved.client_id, "1234");
    assert_eq!(saved.redirect_uri, ANILIST_DEFAULT_REDIRECT);
    assert!(saved.has_secret);
    assert!(saved.configured);

    let view = view(&database, "anilist").expect("vista");

    assert_eq!(view.client_id, "1234");
    assert!(view.has_secret);

    let effective = effective(&database, "anilist")
        .expect("efectivas")
        .expect("configuradas");

    assert_eq!(effective.client_id, "1234");
    assert_eq!(effective.client_secret, "super-secreto");
    assert_eq!(effective.redirect_uri, ANILIST_DEFAULT_REDIRECT);
}

#[test]
fn empty_secret_keeps_the_stored_one() {
    let database = Database::open_in_memory().expect("base de datos");
    save(&database, "mal", input("id", "secreto", "")).expect("guardar");

    save(&database, "mal", input("id-2", "", "")).expect("actualizar");

    let effective = effective(&database, "mal")
        .expect("efectivas")
        .expect("configuradas");

    assert_eq!(effective.client_id, "id-2");
    assert_eq!(effective.client_secret, "secreto");
}

#[test]
fn client_id_and_redirect_are_validated() {
    let database = Database::open_in_memory().expect("base de datos");

    assert!(matches!(
        save(&database, "anilist", input("  ", "secreto", "")),
        Err(CredentialsError::MissingClientId)
    ));
    assert!(matches!(
        save(
            &database,
            "anilist",
            input("id", "secreto", "ftp://ejemplo.com")
        ),
        Err(CredentialsError::InvalidRedirect(_))
    ));
    assert!(matches!(
        save(&database, "desconocido", input("id", "secreto", "")),
        Err(CredentialsError::UnknownProvider(_))
    ));
}

#[test]
fn missing_secret_is_reported() {
    let database = Database::open_in_memory().expect("base de datos");

    assert!(matches!(
        save(&database, "anilist", input("id", "", "")),
        Err(CredentialsError::MissingClientSecret)
    ));
}

#[test]
fn backups_never_include_oauth_secrets() {
    let directory = tempfile::tempdir().expect("carpeta temporal");
    let path = directory.path().join("copia.json");
    let database = Database::open_in_memory().expect("base de datos");

    save(&database, "anilist", input("id", "no-debe-salir", "")).expect("guardar");

    export_backup(&database, &path).expect("exportar");

    let contents = std::fs::read_to_string(&path).expect("leer");

    assert!(!contents.contains("no-debe-salir"));
    assert!(!contents.contains(ANILIST_CLIENT_SECRET_SETTING));
    assert!(is_secret_setting(ANILIST_CLIENT_SECRET_SETTING));
    assert!(!is_secret_setting("theme"));
}
