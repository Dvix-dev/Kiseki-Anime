//! Tests del marcado manual de episodios.

use kiseki_anime_lib::db::{AnimeProgress, Database, DbError, MediaStatus};

#[test]
fn marks_episodes_and_preserves_score() {
    let database = Database::open_in_memory().expect("base de datos");
    let mut existing = AnimeProgress::new(21, "Frieren");
    existing.episode = 5;
    existing.total_episodes = Some(28);
    existing.score = Some(90);
    database.upsert_progress(&existing).expect("progreso");

    let updated = database
        .record_watched_episode(21, "Frieren", 8, Some(28))
        .expect("marcar episodio");

    assert_eq!(updated.episode, 8);
    assert_eq!(updated.status, MediaStatus::Watching);
    assert_eq!(updated.score, Some(90));
    assert_eq!(updated.total_episodes, Some(28));
    assert!(!updated.updated_at.is_empty());
}

#[test]
fn reaching_the_total_marks_completed_and_clamps_the_episode() {
    let database = Database::open_in_memory().expect("base de datos");

    let updated = database
        .record_watched_episode(21, "Frieren", 99, Some(12))
        .expect("marcar final");

    assert_eq!(updated.episode, 12);
    assert_eq!(updated.status, MediaStatus::Completed);
}

#[test]
fn keeps_the_known_total_when_the_request_omits_it() {
    let database = Database::open_in_memory().expect("base de datos");
    let mut existing = AnimeProgress::new(7, "Cowboy Bebop");
    existing.total_episodes = Some(26);
    database.upsert_progress(&existing).expect("progreso");

    let updated = database
        .record_watched_episode(7, "Cowboy Bebop", 4, None)
        .expect("marcar episodio");

    assert_eq!(updated.episode, 4);
    assert_eq!(updated.total_episodes, Some(26));
    assert_eq!(updated.status, MediaStatus::Watching);
}

#[test]
fn rejects_invalid_input() {
    let database = Database::open_in_memory().expect("base de datos");

    assert!(matches!(
        database.record_watched_episode(1, "   ", 1, None),
        Err(DbError::InvalidInput(_))
    ));
    assert!(matches!(
        database.record_watched_episode(1, "Título", -1, None),
        Err(DbError::InvalidInput(_))
    ));
    assert!(matches!(
        database.record_watched_episode(1, "Título", 1, Some(-2)),
        Err(DbError::InvalidInput(_))
    ));
}
