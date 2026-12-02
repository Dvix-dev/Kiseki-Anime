//! Autenticación OAuth2 con los proveedores de tracking.
//!
//! Todos los proveedores usan el flujo *Authorization Code* con PKCE: se genera
//! un verificador aleatorio, se abre el navegador del sistema, se recibe el
//! `code` en un listener local de loopback y se canjea por un token en el
//! endpoint oficial. El token nunca se escribe en logs ni en el repositorio: se
//! persiste en la base SQLite local.
//!
//! AniList vive en este módulo y MyAnimeList en [`mal`], que reutiliza el mismo
//! receptor de callback.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use url::Url;

use crate::db::StoredToken;

pub mod mal;

/// Identificador del proveedor en la tabla de tokens.
pub const PROVIDER_ANILIST: &str = "anilist";

const DEFAULT_AUTHORIZE_URL: &str = "https://anilist.co/api/v2/oauth/authorize";
const DEFAULT_TOKEN_URL: &str = "https://anilist.co/api/v2/oauth/token";

/// Errores del flujo de autenticación.
#[derive(Debug, Error)]
pub enum AuthError {
    /// Falta una variable de entorno obligatoria.
    #[error("falta la variable de entorno {0}")]
    MissingConfig(&'static str),
    /// La redirect URI configurada no permite levantar el listener local.
    #[error("redirect URI no válida: {0}")]
    InvalidRedirectUri(String),
    /// No se pudo abrir el navegador del sistema.
    #[error("no se pudo abrir el navegador: {0}")]
    Browser(String),
    /// El usuario no completó la autorización a tiempo.
    #[error("la autorización expiró sin recibir respuesta del navegador")]
    Timeout,
    /// La petición recibida en el callback no es válida.
    #[error("respuesta de autorización inválida: {0}")]
    InvalidCallback(String),
    /// El parámetro `state` no coincide (posible CSRF).
    #[error("el estado OAuth no coincide; se descarta la respuesta")]
    StateMismatch,
    /// Fallo de red al contactar con el proveedor.
    #[error("error de red al contactar con el proveedor: {0}")]
    Network(String),
    /// El proveedor rechazó la petición.
    #[error("el proveedor devolvió un error: {0}")]
    Provider(String),
}

/// Token obtenido del proveedor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenSet {
    /// Token de acceso.
    pub access_token: String,
    /// Token de refresco, si el proveedor lo concede.
    pub refresh_token: Option<String>,
    /// Tipo de token (`Bearer`).
    pub token_type: String,
    /// Instante de expiración en segundos UNIX.
    pub expires_at: i64,
}

impl TokenSet {
    /// Convierte el token en el registro persistible en SQLite.
    pub fn to_stored(&self, provider: &str) -> StoredToken {
        StoredToken {
            provider: provider.to_string(),
            access_token: self.access_token.clone(),
            refresh_token: self.refresh_token.clone(),
            token_type: self.token_type.clone(),
            expires_at: self.expires_at,
        }
    }
}

/// Verificador PKCE y su reto S256.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PkcePair {
    /// Verificador enviado en el canje del código.
    pub verifier: String,
    /// Reto enviado en la URL de autorización.
    pub challenge: String,
}

impl PkcePair {
    /// Genera un par nuevo con 48 bytes de entropía.
    pub fn generate() -> Self {
        Self::from_verifier(&random_token(48))
    }

    /// Deriva el reto S256 del verificador indicado.
    pub fn from_verifier(verifier: &str) -> Self {
        let digest = Sha256::digest(verifier.as_bytes());

        Self {
            verifier: verifier.to_string(),
            challenge: URL_SAFE_NO_PAD.encode(digest),
        }
    }
}

/// Parámetros recibidos en la URL de callback.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CallbackParams {
    /// Código de autorización.
    pub code: Option<String>,
    /// Estado anti-CSRF.
    pub state: Option<String>,
    /// Error devuelto por el proveedor.
    pub error: Option<String>,
}

/// Configuración del flujo OAuth2 de AniList.
#[derive(Debug, Clone)]
pub struct AniListOAuth {
    client_id: String,
    client_secret: String,
    redirect_uri: String,
    authorize_url: String,
    token_url: String,
}

impl AniListOAuth {
    /// Lee la configuración de las variables de entorno del backend.
    pub fn from_env() -> Result<Self, AuthError> {
        Self::new(
            require_env("ANILIST_CLIENT_ID")?,
            require_env("ANILIST_CLIENT_SECRET")?,
            require_env("ANILIST_REDIRECT_URI")?,
        )
    }

    /// Construye la configuración con los endpoints oficiales.
    pub fn new(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        redirect_uri: impl Into<String>,
    ) -> Result<Self, AuthError> {
        Self::with_endpoints(
            client_id,
            client_secret,
            redirect_uri,
            DEFAULT_AUTHORIZE_URL,
            DEFAULT_TOKEN_URL,
        )
    }

    /// Construye la configuración con endpoints explícitos (tests y entornos locales).
    pub fn with_endpoints(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        redirect_uri: impl Into<String>,
        authorize_url: impl Into<String>,
        token_url: impl Into<String>,
    ) -> Result<Self, AuthError> {
        let redirect_uri = redirect_uri.into();
        Url::parse(&redirect_uri)
            .map_err(|error| AuthError::InvalidRedirectUri(error.to_string()))?;

        Ok(Self {
            client_id: client_id.into(),
            client_secret: client_secret.into(),
            redirect_uri,
            authorize_url: authorize_url.into(),
            token_url: token_url.into(),
        })
    }

    /// URL de autorización que debe abrir el navegador.
    pub fn authorize_url(&self, state: &str, challenge: &str) -> String {
        format!(
            "{}?client_id={}&response_type=code&redirect_uri={}&state={}&code_challenge={}&code_challenge_method=S256",
            self.authorize_url,
            encode(&self.client_id),
            encode(&self.redirect_uri),
            encode(state),
            encode(challenge),
        )
    }

    /// Canjea el código de autorización por un token.
    pub fn exchange_code(&self, code: &str, verifier: &str) -> Result<TokenSet, AuthError> {
        let form = [
            ("grant_type", "authorization_code"),
            ("client_id", self.client_id.as_str()),
            ("client_secret", self.client_secret.as_str()),
            ("redirect_uri", self.redirect_uri.as_str()),
            ("code", code),
            ("code_verifier", verifier),
        ];

        self.request_token(&form)
    }

    /// Renueva un token caducado a partir de su `refresh_token`.
    pub fn refresh(&self, refresh_token: &str) -> Result<TokenSet, AuthError> {
        let form = [
            ("grant_type", "refresh_token"),
            ("client_id", self.client_id.as_str()),
            ("client_secret", self.client_secret.as_str()),
            ("refresh_token", refresh_token),
        ];

        self.request_token(&form)
    }

    fn request_token(&self, form: &[(&str, &str)]) -> Result<TokenSet, AuthError> {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .map_err(|error| AuthError::Network(error.to_string()))?;

        let mut encoder = url::form_urlencoded::Serializer::new(String::new());
        encoder.extend_pairs(form.iter().copied());

        let response = client
            .post(&self.token_url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(encoder.finish())
            .send()
            .map_err(|error| AuthError::Network(error.to_string()))?;

        let status = response.status();

        if !status.is_success() {
            let body = response.text().unwrap_or_default();
            return Err(AuthError::Provider(format!("{status}: {body}")));
        }

        let payload: TokenResponse = response
            .json()
            .map_err(|error| AuthError::Provider(error.to_string()))?;

        Ok(payload.into_token_set())
    }
}

/// Ejecuta el flujo completo: escucha en loopback, abre el navegador y canjea el código.
pub fn connect(oauth: &AniListOAuth, timeout: Duration) -> Result<TokenSet, AuthError> {
    let pkce = PkcePair::generate();
    let state = random_token(24);

    let code = await_authorization(
        &oauth.redirect_uri,
        &state,
        &oauth.authorize_url(&state, &pkce.challenge),
        timeout,
    )?;

    oauth.exchange_code(&code, &pkce.verifier)
}

/// Abre el navegador, espera el callback de loopback y devuelve el `code`.
///
/// El `state` ya debe venir embebido en `authorize_url`; aquí solo se valida
/// para descartar respuestas ajenas al flujo iniciado.
pub(crate) fn await_authorization(
    redirect_uri: &str,
    state: &str,
    authorize_url: &str,
    timeout: Duration,
) -> Result<String, AuthError> {
    let redirect = Url::parse(redirect_uri)
        .map_err(|error| AuthError::InvalidRedirectUri(error.to_string()))?;

    let host = redirect
        .host_str()
        .ok_or_else(|| AuthError::InvalidRedirectUri("la URL no tiene host".to_string()))?;

    let port = redirect.port_or_known_default().ok_or_else(|| {
        AuthError::InvalidRedirectUri("la URL no tiene puerto utilizable".to_string())
    })?;

    // Se escucha explícitamente en loopback para evitar desajustes IPv4/IPv6.
    let bind_host = if host == "localhost" {
        "127.0.0.1"
    } else {
        host
    };

    let listener = TcpListener::bind((bind_host, port)).map_err(|error| {
        AuthError::InvalidRedirectUri(format!(
            "no se pudo escuchar en {bind_host}:{port}: {error}"
        ))
    })?;
    listener
        .set_nonblocking(true)
        .map_err(|error| AuthError::InvalidRedirectUri(error.to_string()))?;

    open::that(authorize_url).map_err(|error| AuthError::Browser(error.to_string()))?;

    let mut stream = accept_with_timeout(&listener, timeout)?;
    let request = read_request(&mut stream)?;
    let params = parse_callback(&request)?;

    respond(&mut stream, CALLBACK_PAGE);

    if let Some(error) = params.error {
        return Err(AuthError::Provider(error));
    }

    if params.state.as_deref() != Some(state) {
        return Err(AuthError::StateMismatch);
    }

    params
        .code
        .ok_or_else(|| AuthError::InvalidCallback("falta el parámetro code".to_string()))
}

/// Extrae `code`, `state` y `error` de la primera línea de una petición HTTP.
pub fn parse_callback(request: &str) -> Result<CallbackParams, AuthError> {
    let request_line = request
        .lines()
        .next()
        .ok_or_else(|| AuthError::InvalidCallback("petición vacía".to_string()))?;

    let target = request_line
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| AuthError::InvalidCallback("petición sin ruta".to_string()))?;

    let url = Url::parse(&format!("http://127.0.0.1{target}"))
        .map_err(|error| AuthError::InvalidCallback(error.to_string()))?;

    let mut params = CallbackParams::default();

    for (key, value) in url.query_pairs() {
        match key.as_ref() {
            "code" => params.code = Some(value.into_owned()),
            "state" => params.state = Some(value.into_owned()),
            "error" => params.error = Some(value.into_owned()),
            _ => {}
        }
    }

    Ok(params)
}

fn accept_with_timeout(listener: &TcpListener, timeout: Duration) -> Result<TcpStream, AuthError> {
    let deadline = Instant::now() + timeout;

    loop {
        match listener.accept() {
            Ok((stream, _)) => return Ok(stream),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    return Err(AuthError::Timeout);
                }

                thread::sleep(Duration::from_millis(100));
            }
            Err(error) => return Err(AuthError::InvalidCallback(error.to_string())),
        }
    }
}

fn read_request(stream: &mut TcpStream) -> Result<String, AuthError> {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|error| AuthError::InvalidCallback(error.to_string()))?;

    let mut buffer = [0u8; 8192];
    let read = stream
        .read(&mut buffer)
        .map_err(|error| AuthError::InvalidCallback(error.to_string()))?;

    Ok(String::from_utf8_lossy(&buffer[..read]).to_string())
}

fn respond(stream: &mut TcpStream, body: &str) {
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );

    // El navegador ya ha recibido lo que necesitaba; un fallo aquí no invalida el login.
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

fn encode(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
}

pub(crate) fn random_token(bytes: usize) -> String {
    let mut buffer = vec![0u8; bytes];
    rand::rng().fill_bytes(&mut buffer);
    URL_SAFE_NO_PAD.encode(buffer)
}

pub(crate) fn require_env(name: &'static str) -> Result<String, AuthError> {
    match std::env::var(name) {
        Ok(value) if !value.trim().is_empty() => Ok(value),
        _ => Err(AuthError::MissingConfig(name)),
    }
}

fn now_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or_default()
}

#[derive(Debug, Deserialize)]
pub(crate) struct TokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default = "default_token_type")]
    token_type: String,
    #[serde(default)]
    expires_in: Option<i64>,
}

impl TokenResponse {
    pub(crate) fn into_token_set(self) -> TokenSet {
        // Se renueva 60 s antes de la caducidad real para evitar carreras.
        let lifetime = self.expires_in.unwrap_or(3600).saturating_sub(60).max(0);

        TokenSet {
            access_token: self.access_token,
            refresh_token: self.refresh_token,
            token_type: self.token_type,
            expires_at: now_seconds() + lifetime,
        }
    }
}

fn default_token_type() -> String {
    "Bearer".to_string()
}

const CALLBACK_PAGE: &str = "<!doctype html><html lang=\"es\"><head><meta charset=\"utf-8\"><title>Kiseki Anime</title></head><body style=\"background:#000;color:#e2e8f0;font-family:system-ui,sans-serif;display:flex;align-items:center;justify-content:center;height:100vh;margin:0\"><p>Autorización recibida. Puedes cerrar esta pestaña y volver a Kiseki Anime.</p></body></html>";
