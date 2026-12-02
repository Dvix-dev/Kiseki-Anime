//! Capa de sincronización con los proveedores de tracking.
//!
//! Cada proveedor vive en su propio submódulo y consume el token que la capa de
//! autenticación guarda en SQLite. El frontend nunca ve credenciales: solo los
//! datos ya normalizados.

use std::time::{SystemTime, UNIX_EPOCH};

use thiserror::Error;

use crate::db::{Database, DbError, StoredToken};

pub mod anilist;
pub mod mal;

/// Errores de la capa de sincronización, comunes a todos los proveedores.
#[derive(Debug, Error)]
pub enum TrackingError {
    /// No hay token guardado para el proveedor.
    #[error("no hay una cuenta conectada al proveedor")]
    NotConnected,
    /// No se pudo renovar la sesión.
    #[error("la sesión ha caducado; vuelve a conectar la cuenta")]
    SessionExpired,
    /// Error al leer o escribir el token.
    #[error("error de persistencia del token: {0}")]
    Database(#[from] DbError),
    /// Fallo de red.
    #[error("error de red al contactar con el proveedor: {0}")]
    Network(String),
    /// El proveedor rechazó el token.
    #[error("el proveedor rechazó las credenciales de la sesión")]
    Unauthorized,
    /// El proveedor devolvió errores de su API.
    #[error("el proveedor devolvió un error: {0}")]
    Provider(String),
    /// AniList devolvió errores GraphQL.
    #[error("AniList devolvió un error: {0}")]
    GraphQl(String),
    /// La respuesta no tiene la forma esperada.
    #[error("respuesta inesperada del proveedor: {0}")]
    InvalidResponse(String),
}

/// Token guardado de un proveedor.
pub(crate) fn stored_token(
    database: &Database,
    provider: &str,
) -> Result<StoredToken, TrackingError> {
    database
        .get_token(provider)?
        .ok_or(TrackingError::NotConnected)
}

/// Indica si el token necesita renovarse.
pub(crate) fn is_expired(token: &StoredToken) -> bool {
    token.expires_at <= now_seconds()
}

/// Instante actual en segundos UNIX.
pub(crate) fn now_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or_default()
}

/// Convierte una marca ISO-8601 en segundos UNIX.
///
/// Acepta el formato que devuelve MyAnimeList (`2024-01-02T03:04:05+00:00`),
/// con `Z` o con desfase horario, y fracciones de segundo opcionales.
pub fn seconds_from_iso8601(value: &str) -> Option<i64> {
    let (date, rest) = value.trim().split_once('T')?;

    let mut date_parts = date.split('-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: i64 = date_parts.next()?.parse().ok()?;
    let day: i64 = date_parts.next()?.parse().ok()?;

    if date_parts.next().is_some() {
        return None;
    }

    let offset_start = rest.find(['+', '-', 'Z']);
    let (time, offset) = match offset_start {
        Some(index) if rest[index..].starts_with('Z') => (&rest[..index], 0),
        Some(index) => {
            let sign = if rest[index..].starts_with('+') {
                1
            } else {
                -1
            };
            (&rest[..index], sign * parse_offset(&rest[index + 1..])?)
        }
        None => (rest, 0),
    };

    let mut time_parts = time.split(':');
    let hour: i64 = time_parts.next()?.parse().ok()?;
    let minute: i64 = time_parts.next()?.parse().ok()?;
    let seconds_field = time_parts.next().unwrap_or("0");
    let second: i64 = seconds_field.split('.').next()?.parse().ok()?;

    if time_parts.next().is_some()
        || !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }

    let days = days_from_civil(year, month, day);
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second - offset)
}

fn parse_offset(value: &str) -> Option<i64> {
    let (hours, minutes) = value.split_once(':')?;
    let hours: i64 = hours.parse().ok()?;
    let minutes: i64 = minutes.parse().ok()?;

    if hours > 23 || minutes > 59 {
        return None;
    }

    Some(hours * 3_600 + minutes * 60)
}

/// Días transcurridos desde el epoch para una fecha del calendario gregoriano.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;

    era * 146_097 + day_of_era - 719_468
}
