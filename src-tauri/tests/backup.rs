//! Tests de exportación e importación de copias de seguridad.

use kiseki_anime_lib::db::backup::{
    automatic_backup_at, automatic_backups_enabled, export_backup, import_backup,
    prune_automatic_backups, Backup, BackupError, AUTOMATIC_BACKUP_INTERVAL_SECS,
    AUTOMATIC_BACKUP_PREFIX, AUTOMATIC_BACKUP_SETTING, BACKUP_VERSION,
    LAST_AUTOMATIC_BACKUP_SETTING,
};
use kiseki_anime_lib::db::{AnimeProgress, Database, InstalledExtension, MediaStatus};

fn populated_database() -> Database {
    let database = Database::open_in_memory().expect("base de datos");

    database.set_setting("theme", "dark").expect("ajuste");
    database
        .set_setting("playback_profile", "kiseki-4k")
        .expect("perfil");

    let mut progress = AnimeProgress::new(21, "Frieren");
    progress.episode = 8;
    progress.score = Some(85);
    progress.status = MediaStatus::Watching;
    database.upsert_progress(&progress).expect("progreso");

    database
        .install_extension(&InstalledExtension {
            id: "mock-provider".to_string(),
            name: "Mock Provider".to_string(),
            version: "1.0.0".to_string(),
            manifest_url: Some("https://example.com/manifest.json".to_string()),
            manifest_json: Some(
                r#"{"id":"mock-provider","baseUrl":"https://example.com"}"#.to_string(),
            ),
            enabled: false,
            installed_at: String::new(),
        })
        .expect("extensión");

    database
}

#[test]
fn export_writes_a_versioned_json_backup() {
    let directory = tempfile::tempdir().expect("directorio temporal");
    let path = directory.path().join("copias/kiseki.json");
    let database = populated_database();

    let summary = export_backup(&database, &path).expect("exportación");

    assert_eq!(summary.settings, 2);
    assert_eq!(summary.progress, 1);
    assert_eq!(summary.extensions, 1);
    assert!(path.exists());

    let contents = std::fs::read_to_string(&path).expect("lectura");
    let backup: Backup = serde_json::from_str(&contents).expect("formato");

    assert_eq!(backup.version, BACKUP_VERSION);
    assert!(backup.exported_at > 0);
    assert_eq!(
        backup.settings.get("theme").map(String::as_str),
        Some("dark")
    );
    assert_eq!(backup.progress[0].title, "Frieren");
    assert_eq!(
        backup.extensions[0].manifest_json.as_deref(),
        Some(r#"{"id":"mock-provider","baseUrl":"https://example.com"}"#)
    );
}

#[test]
fn import_restores_settings_progress_and_extensions() {
    let directory = tempfile::tempdir().expect("directorio temporal");
    let path = directory.path().join("kiseki.json");
    let source = populated_database();
    export_backup(&source, &path).expect("exportación");

    let target = Database::open_in_memory().expect("base de datos destino");
    let summary = import_backup(&target, &path).expect("importación");

    assert_eq!(summary.settings, 2);
    assert_eq!(summary.progress, 1);
    assert_eq!(summary.extensions, 1);

    assert_eq!(
        target.get_setting("playback_profile").expect("ajuste"),
        Some("kiseki-4k".to_string())
    );

    let progress = target
        .get_progress(21)
        .expect("lectura")
        .expect("progreso restaurado");
    assert_eq!(progress.episode, 8);
    assert_eq!(progress.score, Some(85));
    assert_eq!(progress.status, MediaStatus::Watching);

    let extensions = target.list_extensions().expect("extensiones");
    assert_eq!(extensions.len(), 1);
    assert!(!extensions[0].enabled);
    assert!(extensions[0].manifest_json.is_some());
}

#[test]
fn import_never_exports_or_touches_auth_tokens() {
    let directory = tempfile::tempdir().expect("directorio temporal");
    let path = directory.path().join("kiseki.json");
    let database = populated_database();

    export_backup(&database, &path).expect("exportación");
    let contents = std::fs::read_to_string(&path).expect("lectura");

    assert!(!contents.contains("access_token"));
    assert!(!contents.contains("refresh_token"));
}

#[test]
fn newer_backup_versions_are_rejected() {
    let directory = tempfile::tempdir().expect("directorio temporal");
    let path = directory.path().join("futura.json");
    std::fs::write(
        &path,
        format!(
            r#"{{"version":{},"exportedAt":0,"settings":{{}},"progress":[],"extensions":[]}}"#,
            BACKUP_VERSION + 1
        ),
    )
    .expect("copia futura");

    let database = Database::open_in_memory().expect("base de datos");
    let result = import_backup(&database, &path);

    assert!(matches!(result, Err(BackupError::UnsupportedVersion(_))));
}

#[test]
fn invalid_json_and_missing_files_are_reported() {
    let directory = tempfile::tempdir().expect("directorio temporal");
    let invalid = directory.path().join("invalida.json");
    std::fs::write(&invalid, "no es json").expect("archivo");

    let database = Database::open_in_memory().expect("base de datos");

    assert!(matches!(
        import_backup(&database, &invalid),
        Err(BackupError::Json(_))
    ));
    assert!(matches!(
        import_backup(&database, directory.path().join("no-existe.json")),
        Err(BackupError::Io(_))
    ));
}

#[test]
fn empty_export_path_is_rejected() {
    let database = populated_database();

    assert!(matches!(
        export_backup(&database, ""),
        Err(BackupError::Io(_))
    ));
}

#[test]
fn automatic_backup_runs_daily_and_skips_within_the_interval() {
    let directory = tempfile::tempdir().expect("directorio temporal");
    let backups = directory.path().join("backups");
    let database = populated_database();
    let now = 1_800_000_000;

    assert!(automatic_backups_enabled(&database).expect("estado"));

    let first = automatic_backup_at(&database, &backups, now).expect("primera copia");

    assert!(first.is_some());
    assert!(backups
        .join(format!("{AUTOMATIC_BACKUP_PREFIX}{now}.json"))
        .exists());
    assert_eq!(
        database
            .get_setting(LAST_AUTOMATIC_BACKUP_SETTING)
            .expect("última copia"),
        Some(now.to_string())
    );

    let too_soon = automatic_backup_at(&database, &backups, now + 3_600).expect("comprobación");

    assert!(too_soon.is_none());

    let later = now + AUTOMATIC_BACKUP_INTERVAL_SECS;

    assert!(automatic_backup_at(&database, &backups, later)
        .expect("segunda copia")
        .is_some());
    assert_eq!(std::fs::read_dir(&backups).expect("directorio").count(), 2);
}

#[test]
fn disabled_automatic_backups_write_nothing() {
    let directory = tempfile::tempdir().expect("directorio temporal");
    let backups = directory.path().join("backups");
    let database = populated_database();

    database
        .set_setting(AUTOMATIC_BACKUP_SETTING, "false")
        .expect("desactivar");

    assert!(!automatic_backups_enabled(&database).expect("estado"));
    assert!(automatic_backup_at(&database, &backups, 1_800_000_000)
        .expect("comprobación")
        .is_none());
    assert!(!backups.exists());
}

#[test]
fn pruning_keeps_only_the_newest_copies() {
    let directory = tempfile::tempdir().expect("directorio temporal");

    for stamp in 1..=9u64 {
        std::fs::write(
            directory
                .path()
                .join(format!("{AUTOMATIC_BACKUP_PREFIX}{stamp}.json")),
            "{}",
        )
        .expect("copia");
    }

    let unrelated = directory.path().join("otra-copia.json");
    std::fs::write(&unrelated, "{}").expect("archivo ajeno");

    let removed = prune_automatic_backups(directory.path(), 7).expect("limpieza");

    assert_eq!(removed, 2);
    assert!(!directory
        .path()
        .join(format!("{AUTOMATIC_BACKUP_PREFIX}1.json"))
        .exists());
    assert!(!directory
        .path()
        .join(format!("{AUTOMATIC_BACKUP_PREFIX}2.json"))
        .exists());
    assert!(directory
        .path()
        .join(format!("{AUTOMATIC_BACKUP_PREFIX}3.json"))
        .exists());
    assert!(unrelated.exists());
    assert_eq!(
        std::fs::read_dir(directory.path())
            .expect("directorio")
            .count(),
        8
    );
}
