//! Capa de sincronización con los proveedores de tracking.
//!
//! Cada proveedor vive en su propio submódulo y consume el token que la capa de
//! autenticación guarda en SQLite. El frontend nunca ve credenciales: solo los
//! datos ya normalizados.

pub mod anilist;
