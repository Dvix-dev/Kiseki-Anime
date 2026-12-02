//! Tests de las preferencias visuales (tema y acento).

use kiseki_anime_lib::db::Database;
use kiseki_anime_lib::settings::{AccentColor, ThemeMode, ThemePreferences};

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
