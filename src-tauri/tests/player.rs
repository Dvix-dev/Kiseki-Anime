//! Tests de la lógica de auto-tracking del reproductor.

use kiseki_anime_lib::player::{is_mostly_watched, QualityProfile, COMPLETION_THRESHOLD};

#[test]
fn completion_threshold_is_eighty_five_percent() {
    assert!((COMPLETION_THRESHOLD - 0.85).abs() < f64::EPSILON);
    assert!(is_mostly_watched(1224.0, 1440.0));
    assert!(!is_mostly_watched(1223.9, 1440.0));
}

#[test]
fn quality_profiles_round_trip_their_setting_value() {
    for profile in QualityProfile::ALL {
        assert_eq!(
            QualityProfile::parse(profile.setting_value()),
            Some(profile)
        );
        assert!(!profile.setting_value().is_empty());
    }

    assert_eq!(QualityProfile::default(), QualityProfile::KisekiUltra);
    assert_eq!(QualityProfile::parse("otro"), None);
    assert!(QualityProfile::Kiseki4K.uses_anime4k());
    assert!(QualityProfile::KisekiUltra.targets_60fps());
}

#[test]
fn decimal_positions_use_the_same_threshold() {
    assert!(is_mostly_watched(1224.0, 1440.0));
    assert!(!is_mostly_watched(1223.9, 1440.0));
    assert!(is_mostly_watched(1500.5, 1440.0));
    assert!(!is_mostly_watched(10.0, 0.0));
}

#[test]
fn zero_duration_never_marks_the_episode() {
    assert!(!is_mostly_watched(0.0, 0.0));
    assert!(!is_mostly_watched(1000.0, 0.0));
}

#[test]
fn positions_beyond_the_duration_still_count() {
    assert!(is_mostly_watched(1500.0, 1440.0));
}
