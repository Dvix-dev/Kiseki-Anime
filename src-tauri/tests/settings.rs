//! Tests de las preferencias visuales (tema y acento).

use kiseki_anime_lib::db::Database;
use kiseki_anime_lib::settings::{
    AccentColor, AudioLanguage, LanguagePreferences, OrientationPreference, SubtitleLanguage,
    ThemeMode, ThemePreferences,
};

#[test]
fn defaults_to_oled_and_violet() {
    let database = Database::open_in_memory().expect("base de datos");
    let preferences = ThemePreferences::load(&database).expect("preferencias");

    assert_eq!(preferences.theme, ThemeMode::Oled);
    assert_eq!(preferences.accent, AccentColor::Violet);
    assert_eq!(preferences, ThemePreferences::default());
}

#[test]
fn saves_and_loads_every_mode_and_accent() {
    let database = Database::open_in_memory().expect("base de datos");

    for theme in ThemeMode::ALL {
        for accent in AccentColor::ALL {
            let preferences = ThemePreferences { theme, accent };
            preferences.save(&database).expect("guardado");
            assert_eq!(
                ThemePreferences::load(&database).expect("lectura"),
                preferences
            );
        }
    }
}

#[test]
fn unknown_stored_values_fall_back_to_defaults() {
    let database = Database::open_in_memory().expect("base de datos");
    database
        .set_setting("theme", "neon")
        .expect("valor desconocido");
    database
        .set_setting("accent_color", "turquesa")
        .expect("valor desconocido");

    let preferences = ThemePreferences::load(&database).expect("preferencias");

    assert_eq!(preferences.theme, ThemeMode::Oled);
    assert_eq!(preferences.accent, AccentColor::Violet);
}

#[test]
fn orientation_defaults_to_auto_and_round_trips() {
    let database = Database::open_in_memory().expect("base de datos");

    assert_eq!(
        OrientationPreference::load(&database).expect("orientación"),
        OrientationPreference::Auto
    );

    for preference in [
        OrientationPreference::Landscape,
        OrientationPreference::Portrait,
        OrientationPreference::Auto,
    ] {
        assert_eq!(preference.save(&database).expect("guardado"), preference);
        assert_eq!(
            OrientationPreference::load(&database).expect("lectura"),
            preference
        );
    }
}

#[test]
fn unknown_orientation_falls_back_to_auto() {
    let database = Database::open_in_memory().expect("base de datos");
    database
        .set_setting("orientation_preference", "diagonal")
        .expect("valor inválido");

    assert_eq!(
        OrientationPreference::load(&database).expect("orientación"),
        OrientationPreference::Auto
    );
}

#[test]
fn language_defaults_to_spanish_audio_and_subtitles() {
    let database = Database::open_in_memory().expect("base de datos");

    assert_eq!(
        LanguagePreferences::load(&database).expect("preferencias"),
        LanguagePreferences::default()
    );
}

#[test]
fn language_preferences_round_trip_and_deduplicate() {
    let database = Database::open_in_memory().expect("base de datos");
    let preferences = LanguagePreferences {
        audio: AudioLanguage::Japanese,
        subtitles: vec![
            SubtitleLanguage::Spanish,
            SubtitleLanguage::English,
            SubtitleLanguage::Spanish,
        ],
    };

    let saved = preferences.save(&database).expect("guardado");

    assert_eq!(
        saved.subtitles,
        vec![SubtitleLanguage::Spanish, SubtitleLanguage::English]
    );
    assert_eq!(
        LanguagePreferences::load(&database).expect("lectura"),
        saved
    );
}

#[test]
fn empty_or_unknown_subtitles_are_handled() {
    let database = Database::open_in_memory().expect("base de datos");

    LanguagePreferences {
        audio: AudioLanguage::English,
        subtitles: Vec::new(),
    }
    .save(&database)
    .expect("sin subtítulos");
    assert!(LanguagePreferences::load(&database)
        .expect("lectura")
        .subtitles
        .is_empty());

    database
        .set_setting("subtitle_languages", "es,xx,en,es")
        .expect("valores mezclados");
    database
        .set_setting("audio_language", "fr")
        .expect("audio desconocido");

    let preferences = LanguagePreferences::load(&database).expect("lectura");

    assert_eq!(preferences.audio, AudioLanguage::Spanish);
    assert_eq!(
        preferences.subtitles,
        vec![SubtitleLanguage::Spanish, SubtitleLanguage::English]
    );
}

#[test]
fn setting_values_round_trip() {
    for theme in ThemeMode::ALL {
        assert_eq!(ThemeMode::parse(theme.setting_value()), Some(theme));
    }

    for accent in AccentColor::ALL {
        assert_eq!(AccentColor::parse(accent.setting_value()), Some(accent));
    }

    assert_eq!(ThemeMode::parse("claro"), None);
    assert_eq!(AccentColor::parse("magenta"), None);
}
