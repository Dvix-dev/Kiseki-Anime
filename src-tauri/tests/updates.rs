//! Tests de las preferencias y la comparación de versiones de las actualizaciones.

use kiseki_anime_lib::db::Database;
use kiseki_anime_lib::updates::{
    is_newer_version, mark_release_seen, normalize_version, UpdatePreferences,
    CHECK_UPDATES_SETTING, RELEASE_NOTES_SETTING, SEEN_VERSION_SETTING,
};

#[test]
fn versions_are_compared_numerically() {
    assert!(is_newer_version("0.10.0", "0.9.0"));
    assert!(is_newer_version("v0.2.0", "0.1.9"));
    assert!(is_newer_version("1.0", "0.9.9"));

    assert!(!is_newer_version("0.1.0", "0.1.0"));
    assert!(!is_newer_version("0.1.0", "0.2.0"));
    assert!(!is_newer_version("v0.1.0", "0.1.0"));
}

#[test]
fn prerelease_suffixes_compare_by_core_version() {
    assert!(is_newer_version("1.0.0-beta", "0.9.9"));
    assert!(!is_newer_version("1.0.0-beta", "1.0.0"));
    assert!(!is_newer_version("1.0.0+build", "1.0.0"));
}

#[test]
fn invalid_versions_are_never_newer() {
    assert!(!is_newer_version("no-es-version", "0.1.0"));
    assert!(!is_newer_version("0.2.0", ""));
    assert_eq!(normalize_version("  V0.3.0 "), "0.3.0");
}

#[test]
fn preferences_default_to_enabled() {
    let database = Database::open_in_memory().expect("base de datos");

    let preferences = UpdatePreferences::load(&database).expect("preferencias");

    assert!(preferences.check_updates);
    assert!(preferences.show_release_notes);
    assert_eq!(preferences.seen_version, None);
}

#[test]
fn preferences_are_persisted_and_keep_the_seen_version() {
    let database = Database::open_in_memory().expect("base de datos");

    UpdatePreferences {
        check_updates: false,
        show_release_notes: false,
        seen_version: None,
    }
    .save(&database)
    .expect("guardar preferencias");

    mark_release_seen(&database, " 0.2.0 ").expect("marcar versión");

    assert_eq!(
        database.get_setting(CHECK_UPDATES_SETTING).expect("opción"),
        Some("false".to_string())
    );
    assert_eq!(
        database.get_setting(RELEASE_NOTES_SETTING).expect("opción"),
        Some("false".to_string())
    );

    let preferences = UpdatePreferences::load(&database).expect("preferencias");

    assert!(!preferences.check_updates);
    assert!(!preferences.show_release_notes);
    assert_eq!(preferences.seen_version, Some("0.2.0".to_string()));
    assert_eq!(
        database
            .get_setting(SEEN_VERSION_SETTING)
            .expect("versión vista"),
        Some("0.2.0".to_string())
    );
}

#[test]
fn blank_seen_version_is_ignored() {
    let database = Database::open_in_memory().expect("base de datos");

    mark_release_seen(&database, "   ").expect("marcar versión");

    assert_eq!(
        database.get_setting(SEEN_VERSION_SETTING).expect("versión"),
        None
    );
}
