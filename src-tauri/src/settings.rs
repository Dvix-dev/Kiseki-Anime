//! Preferencias visuales del usuario: tema y color de acento.
//!
//! Se guardan como ajustes de SQLite y viajan en las copias de seguridad. Los
//! valores desconocidos caen a los predeterminados para no romper la interfaz.

use serde::{Deserialize, Serialize};

use crate::db::{Database, DbResult};

/// Clave de SQLite donde se guarda el tema.
pub const THEME_SETTING: &str = "theme";

/// Clave de SQLite donde se guarda el color de acento.
pub const ACCENT_SETTING: &str = "accent_color";

/// Clave de SQLite donde se guarda el idioma de audio preferido.
pub const AUDIO_LANGUAGE_SETTING: &str = "audio_language";

/// Clave de SQLite donde se guardan los idiomas de subtítulos preferidos.
pub const SUBTITLE_LANGUAGES_SETTING: &str = "subtitle_languages";

/// Clave de SQLite donde se guarda la orientación preferida en móvil.
pub const ORIENTATION_SETTING: &str = "orientation_preference";

/// Modo de tema disponible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    /// Negro puro con el máximo contraste.
    #[default]
    Oled,
    /// Grises grafito con menos contraste.
    Dark,
    /// Sigue la preferencia del sistema operativo.
    System,
}

impl ThemeMode {
    /// Todos los modos, en el orden de la interfaz.
    pub const ALL: [Self; 3] = [Self::Oled, Self::Dark, Self::System];

    /// Valor persistido en SQLite.
    pub const fn setting_value(self) -> &'static str {
        match self {
            Self::Oled => "oled",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }

    /// Convierte el valor persistido en el modo correspondiente.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|mode| mode.setting_value() == value)
    }
}

/// Color de acento de la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AccentColor {
    /// Azul del sistema (predeterminado).
    #[default]
    Blue,
    /// Violeta Kiseki.
    Violet,
    /// Verde esmeralda.
    Emerald,
    /// Rosa.
    Rose,
    /// Ámbar.
    Amber,
}

impl AccentColor {
    /// Todos los colores, en el orden de la interfaz.
    pub const ALL: [Self; 5] = [
        Self::Blue,
        Self::Violet,
        Self::Emerald,
        Self::Rose,
        Self::Amber,
    ];

    /// Valor persistido en SQLite.
    pub const fn setting_value(self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::Violet => "violet",
            Self::Emerald => "emerald",
            Self::Rose => "rose",
            Self::Amber => "amber",
        }
    }

    /// Convierte el valor persistido en el color correspondiente.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|color| color.setting_value() == value)
    }
}

/// Preferencias visuales completas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemePreferences {
    /// Modo de tema.
    pub theme: ThemeMode,
    /// Color de acento.
    pub accent: AccentColor,
}

impl Default for ThemePreferences {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Oled,
            accent: AccentColor::Blue,
        }
    }
}

/// Idioma de audio preferido al resolver fuentes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AudioLanguage {
    /// Doblaje en español.
    #[default]
    Spanish,
    /// Audio original en japonés.
    Japanese,
    /// Inglés.
    English,
}

impl AudioLanguage {
    /// Todos los idiomas, en el orden de la interfaz.
    pub const ALL: [Self; 3] = [Self::Spanish, Self::Japanese, Self::English];

    /// Código ISO 639-1 persistido.
    pub const fn setting_value(self) -> &'static str {
        match self {
            Self::Spanish => "es",
            Self::Japanese => "ja",
            Self::English => "en",
        }
    }

    /// Convierte el código persistido en el idioma correspondiente.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|language| language.setting_value() == value)
    }
}

/// Idioma de subtítulos preferido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SubtitleLanguage {
    /// Español.
    Spanish,
    /// Inglés.
    English,
    /// Japonés.
    Japanese,
}

impl SubtitleLanguage {
    /// Todos los idiomas, en el orden de la interfaz.
    pub const ALL: [Self; 3] = [Self::Spanish, Self::English, Self::Japanese];

    /// Código ISO 639-1 persistido.
    pub const fn setting_value(self) -> &'static str {
        match self {
            Self::Spanish => "es",
            Self::English => "en",
            Self::Japanese => "ja",
        }
    }

    /// Convierte el código persistido en el idioma correspondiente.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|language| language.setting_value() == value)
    }
}

/// Orientación preferida de la pantalla en móvil.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum OrientationPreference {
    /// La que decida el sistema.
    #[default]
    Auto,
    /// Vertical.
    Portrait,
    /// Horizontal.
    Landscape,
}

impl OrientationPreference {
    /// Todas las opciones, en el orden de la interfaz.
    pub const ALL: [Self; 3] = [Self::Auto, Self::Portrait, Self::Landscape];

    /// Valor persistido.
    pub const fn setting_value(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Portrait => "portrait",
            Self::Landscape => "landscape",
        }
    }

    /// Convierte el valor persistido en la orientación correspondiente.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|orientation| orientation.setting_value() == value)
    }

    /// Lee la orientación guardada; si falta o no es válida, usa `Auto`.
    pub fn load(database: &Database) -> DbResult<Self> {
        Ok(database
            .get_setting(ORIENTATION_SETTING)?
            .as_deref()
            .and_then(Self::parse)
            .unwrap_or_default())
    }

    /// Persiste la orientación elegida y la devuelve.
    pub fn save(self, database: &Database) -> DbResult<Self> {
        database.set_setting(ORIENTATION_SETTING, self.setting_value())?;

        Ok(self)
    }
}

/// Preferencias de audio y subtítulos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguagePreferences {
    /// Idioma de audio solicitado a las extensiones.
    pub audio: AudioLanguage,
    /// Idiomas de subtítulos aceptados, en orden de preferencia.
    #[serde(default)]
    pub subtitles: Vec<SubtitleLanguage>,
}

impl Default for LanguagePreferences {
    fn default() -> Self {
        Self {
            audio: AudioLanguage::Spanish,
            subtitles: vec![SubtitleLanguage::Spanish],
        }
    }
}

impl LanguagePreferences {
    /// Lee las preferencias guardadas, aplicando los valores por defecto.
    pub fn load(database: &Database) -> DbResult<Self> {
        let audio = database
            .get_setting(AUDIO_LANGUAGE_SETTING)?
            .as_deref()
            .and_then(AudioLanguage::parse)
            .unwrap_or_default();

        let subtitles = match database.get_setting(SUBTITLE_LANGUAGES_SETTING)? {
            None => vec![SubtitleLanguage::Spanish],
            Some(raw) => {
                let mut languages: Vec<SubtitleLanguage> = Vec::new();

                for code in raw.split(',') {
                    if let Some(language) = SubtitleLanguage::parse(code.trim()) {
                        if !languages.contains(&language) {
                            languages.push(language);
                        }
                    }
                }

                languages
            }
        };

        Ok(Self { audio, subtitles })
    }

    /// Persiste las preferencias normalizadas y las devuelve.
    pub fn save(mut self, database: &Database) -> DbResult<Self> {
        let mut subtitles: Vec<SubtitleLanguage> = Vec::new();

        for language in self.subtitles {
            if !subtitles.contains(&language) {
                subtitles.push(language);
            }
        }

        self.subtitles = subtitles;

        let codes = self
            .subtitles
            .iter()
            .map(|language| language.setting_value())
            .collect::<Vec<_>>()
            .join(",");

        database.set_setting(AUDIO_LANGUAGE_SETTING, self.audio.setting_value())?;
        database.set_setting(SUBTITLE_LANGUAGES_SETTING, &codes)?;

        Ok(self)
    }
}

impl ThemePreferences {
    /// Lee las preferencias guardadas, aplicando los valores por defecto.
    pub fn load(database: &Database) -> DbResult<Self> {
        let theme = database
            .get_setting(THEME_SETTING)?
            .as_deref()
            .and_then(ThemeMode::parse)
            .unwrap_or_default();
        let accent = database
            .get_setting(ACCENT_SETTING)?
            .as_deref()
            .and_then(AccentColor::parse)
            .unwrap_or_default();

        Ok(Self { theme, accent })
    }

    /// Persiste las preferencias y las devuelve normalizadas.
    pub fn save(self, database: &Database) -> DbResult<Self> {
        database.set_setting(THEME_SETTING, self.theme.setting_value())?;
        database.set_setting(ACCENT_SETTING, self.accent.setting_value())?;

        Ok(self)
    }
}
