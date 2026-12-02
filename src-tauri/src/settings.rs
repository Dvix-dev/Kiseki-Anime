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
    /// Violeta Kiseki (predeterminado).
    #[default]
    Violet,
    /// Azul.
    Blue,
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
        Self::Violet,
        Self::Blue,
        Self::Emerald,
        Self::Rose,
        Self::Amber,
    ];

    /// Valor persistido en SQLite.
    pub const fn setting_value(self) -> &'static str {
        match self {
            Self::Violet => "violet",
            Self::Blue => "blue",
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
            accent: AccentColor::Violet,
        }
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
