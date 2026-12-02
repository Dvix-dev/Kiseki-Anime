//! Tests de integración de la persistencia de tokens OAuth2.

use kiseki_anime_lib::db::{Database, StoredToken, SCHEMA_VERSION};

fn token() -> StoredToken {
    StoredToken {
        provider: "anilist".to_string(),
        access_token: "token-abc".to_string(),
        refresh_token: Some("refresh-abc".to_string()),
        token_type: "Bearer".to_string(),
        expires_at: 1_900_000_000,
    }
}

#[test]
fn schema_includes_auth_tokens_table() {
    let database = Database::open_in_memory().expect("base de datos en memoria");

    assert_eq!(database.schema_version().expect("versión"), SCHEMA_VERSION);
    assert_eq!(SCHEMA_VERSION, 2);
    assert!(database.table_exists("auth_tokens").expect("tabla"));
}

#[test]
fn tokens_round_trip_and_can_be_replaced() {
    let database = Database::open_in_memory().expect("base de datos en memoria");

    assert!(database.get_token("anilist").expect("lectura").is_none());
    database.save_token(&token()).expect("guardado");

    assert_eq!(
        database.get_token("anilist").expect("lectura"),
        Some(token())
    );

    let renewed = StoredToken {
        access_token: "token-nuevo".to_string(),
        refresh_token: None,
        expires_at: 1_900_000_100,
        ..token()
    };
    database.save_token(&renewed).expect("reemplazo");

    let stored = database
        .get_token("anilist")
        .expect("lectura")
        .expect("token existente");
    assert_eq!(stored.access_token, "token-nuevo");
    assert_eq!(stored.refresh_token, None);
}

#[test]
fn tokens_can_be_deleted() {
    let database = Database::open_in_memory().expect("base de datos en memoria");
    database.save_token(&token()).expect("guardado");

    assert!(database.delete_token("anilist").expect("borrado"));
    assert!(database.get_token("anilist").expect("lectura").is_none());
    assert!(!database.delete_token("anilist").expect("borrado repetido"));
}
