//! Tests de integración de la capa SQLite: migraciones y CRUD básico.

use kiseki_anime_lib::db::{
    AnimeProgress, Database, InstalledExtension, MediaStatus, SCHEMA_VERSION,
};

fn extension() -> InstalledExtension {
    InstalledExtension {
        id: "mock-provider".to_string(),
        name: "Mock Provider".to_string(),
        version: "1.0.0".to_string(),
        manifest_url: Some("https://example.com/manifest.json".to_string()),
        manifest_json: Some("{\"id\":\"mock-provider\"}".to_string()),
        enabled: true,
        installed_at: String::new(),
    }
}

#[test]
fn migrations_create_initial_schema() {
    let database = Database::open_in_memory().expect("base de datos en memoria");

    assert_eq!(database.schema_version().expect("versión"), SCHEMA_VERSION);
    assert_eq!(
        database.table_names().expect("tablas"),
        vec![
            "anime_progress".to_string(),
            "auth_tokens".to_string(),
            "installed_extensions".to_string(),
            "sync_queue".to_string(),
            "user_settings".to_string(),
        ]
    );

    for table in [
        "user_settings",
        "anime_progress",
        "installed_extensions",
        "auth_tokens",
        "sync_queue",
    ] {
        assert!(database.table_exists(table).expect("comprobación de tabla"));
    }

    assert!(!database
        .table_exists("tabla_inexistente")
        .expect("comprobación"));
}

#[test]
fn migrations_are_idempotent() {
    let mut database = Database::open_in_memory().expect("base de datos en memoria");

    database.run_migrations().expect("segunda migración");
    database.run_migrations().expect("tercera migración");

    assert_eq!(database.schema_version().expect("versión"), SCHEMA_VERSION);
}

#[test]
fn user_settings_crud() {
    let database = Database::open_in_memory().expect("base de datos en memoria");

    assert_eq!(database.get_setting("theme").expect("lectura"), None);

    database.set_setting("theme", "oled").expect("alta");
    assert_eq!(
        database.get_setting("theme").expect("lectura"),
        Some("oled".to_string())
    );

    database
        .set_setting("theme", "dark")
        .expect("actualización");
    assert_eq!(
        database.get_setting("theme").expect("lectura"),
        Some("dark".to_string())
    );

    assert!(database.delete_setting("theme").expect("borrado"));
    assert!(!database.delete_setting("theme").expect("borrado repetido"));
    assert_eq!(database.get_setting("theme").expect("lectura"), None);
}

#[test]
fn anime_progress_crud() {
    let database = Database::open_in_memory().expect("base de datos en memoria");

    let mut progress = AnimeProgress::new(21, "Frieren");
    progress.episode = 3;
    progress.position_seconds = 754;
    progress.total_episodes = Some(28);
    database.upsert_progress(&progress).expect("alta");

    let stored = database
        .get_progress(21)
        .expect("lectura")
        .expect("progreso existente");
    assert_eq!(stored.title, "Frieren");
    assert_eq!(stored.episode, 3);
    assert_eq!(stored.position_seconds, 754);
    assert_eq!(stored.total_episodes, Some(28));
    assert_eq!(stored.status, MediaStatus::Watching);
    assert_eq!(stored.score, None);
    assert!(!stored.updated_at.is_empty());

    progress.episode = 4;
    progress.position_seconds = 12;
    progress.status = MediaStatus::Completed;
    database.upsert_progress(&progress).expect("actualización");

    let updated = database
        .get_progress(21)
        .expect("lectura")
        .expect("existente");
    assert_eq!(updated.episode, 4);
    assert_eq!(updated.status, MediaStatus::Completed);

    database
        .upsert_progress(&AnimeProgress::new(1535, "Death Note"))
        .expect("segundo anime");
    assert_eq!(database.list_progress().expect("listado").len(), 2);

    assert!(database.delete_progress(21).expect("borrado"));
    assert!(database.get_progress(21).expect("lectura").is_none());
    assert!(!database.delete_progress(21).expect("borrado repetido"));
}

#[test]
fn playback_position_only_updates_the_matching_episode() {
    let database = Database::open_in_memory().expect("base de datos en memoria");

    let mut progress = AnimeProgress::new(21, "Frieren");
    progress.episode = 3;
    database.upsert_progress(&progress).expect("alta");

    let before = database
        .get_progress(21)
        .expect("lectura")
        .expect("progreso existente");

    assert!(database
        .save_playback_position(21, 3, 612)
        .expect("posición guardada"));
    assert!(!database
        .save_playback_position(21, 4, 30)
        .expect("otro episodio"));
    assert!(!database
        .save_playback_position(99, 3, 30)
        .expect("otro anime"));
    assert!(database.save_playback_position(21, 3, -1).is_err());

    let stored = database
        .get_progress(21)
        .expect("lectura")
        .expect("progreso existente");

    assert_eq!(stored.episode, 3);
    assert_eq!(stored.position_seconds, 612);
    assert_eq!(stored.updated_at, before.updated_at);
}

#[test]
fn progress_can_keep_a_remote_timestamp_and_score() {
    let database = Database::open_in_memory().expect("base de datos en memoria");

    let mut progress = AnimeProgress::new(21, "Frieren");
    progress.episode = 8;
    progress.score = Some(85);
    database
        .upsert_progress_at(&progress, Some(1_700_000_000))
        .expect("alta conciliada");

    let stored = database
        .get_progress(21)
        .expect("lectura")
        .expect("progreso existente");
    assert_eq!(stored.score, Some(85));
    assert_eq!(
        database.progress_updated_at(21).expect("marca temporal"),
        Some(1_700_000_000)
    );

    progress.score = None;
    database.upsert_progress(&progress).expect("actualización");

    let updated = database
        .get_progress(21)
        .expect("lectura")
        .expect("existente");
    assert_eq!(updated.score, None);
    assert!(
        database
            .progress_updated_at(21)
            .expect("marca temporal")
            .expect("actualizada")
            > 1_700_000_000
    );
    assert_eq!(database.progress_updated_at(1535).expect("vacío"), None);
}

#[test]
fn installed_extensions_crud() {
    let database = Database::open_in_memory().expect("base de datos en memoria");

    database
        .install_extension(&extension())
        .expect("instalación");

    let installed = database.list_extensions().expect("listado");
    assert_eq!(installed.len(), 1);
    assert_eq!(installed[0].id, "mock-provider");
    assert_eq!(
        installed[0].manifest_json.as_deref(),
        Some("{\"id\":\"mock-provider\"}")
    );
    assert!(installed[0].enabled);
    assert!(!installed[0].installed_at.is_empty());

    assert!(database
        .set_extension_enabled("mock-provider", false)
        .expect("desactivación"));
    let disabled = database.list_extensions().expect("listado");
    assert!(!disabled[0].enabled);

    assert!(database.remove_extension("mock-provider").expect("borrado"));
    assert!(database.list_extensions().expect("listado").is_empty());
    assert!(!database
        .remove_extension("mock-provider")
        .expect("borrado repetido"));
}

#[test]
fn file_database_persists_across_reopen() {
    let directory = tempfile::tempdir().expect("directorio temporal");
    let path = directory.path().join("data/kiseki.db");

    {
        let database = Database::open(&path).expect("apertura");
        database.set_setting("theme", "oled").expect("ajuste");
        database
            .upsert_progress(&AnimeProgress::new(21, "Frieren"))
            .expect("progreso");
        database.install_extension(&extension()).expect("extensión");
        assert!(path.exists());
    }

    let reopened = Database::open(&path).expect("reapertura");
    assert_eq!(
        reopened.get_setting("theme").expect("ajuste"),
        Some("oled".to_string())
    );
    assert_eq!(reopened.list_progress().expect("progreso").len(), 1);
    assert_eq!(reopened.list_extensions().expect("extensiones").len(), 1);
}
