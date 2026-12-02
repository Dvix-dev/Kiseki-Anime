//! Tests de la lógica de auto-tracking del reproductor.

use kiseki_anime_lib::player::{is_watched, COMPLETION_THRESHOLD};

#[test]
fn completion_threshold_is_eighty_five_percent() {
    assert!((COMPLETION_THRESHOLD - 0.85).abs() < f64::EPSILON);
    assert!(is_watched(1224, 1440));
    assert!(!is_watched(1223, 1440));
}

#[test]
fn zero_duration_never_marks_the_episode() {
    assert!(!is_watched(0, 0));
    assert!(!is_watched(1000, 0));
}

#[test]
fn positions_beyond_the_duration_still_count() {
    assert!(is_watched(1500, 1440));
}
