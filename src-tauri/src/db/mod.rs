//! Capa de persistencia local sobre SQLite.
//!
//! La conexión, las migraciones y las operaciones CRUD de esta fase se
//! implementan en el paso de base de datos del roadmap.

/// Versión de esquema que la aplicación espera tras aplicar las migraciones.
pub const SCHEMA_VERSION: i64 = 1;
