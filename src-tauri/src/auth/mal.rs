//! Autenticación OAuth2 con MyAnimeList.
//!
//! La API v2 de MAL usa *Authorization Code* con PKCE en modo `plain` (el reto
//! es el propio verificador) y exige autenticación HTTP Basic con
//! `client_id:client_secret` al canjear el código y al renovar el token.

use std::time::Duration;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use url::Url;

use super::{await_authorization, random_token, require_env, AuthError, TokenResponse, TokenSet};

/// Identificador del proveedor en la tabla de tokens.
pub const PROVIDER_MAL: &str = "mal";

const DEFAULT_AUTHORIZE_URL: &str = "https://myanimelist.net/v1/oauth2/authorize";
const DEFAULT_TOKEN_URL: &str = "https://myanimelist.net/v1/oauth2/token";

/// Configuración del flujo OAuth2 de MyAnimeList.
#[derive(Debug, Clone)]
pub struct MalOAuth {
    client_id: String,
    client_secret: String,
    redirect_uri: String,
    authorize_url: String,
    token_url: String,
}

impl MalOAuth {
    /// Lee la configuración de las variables de entorno del backend.
    pub fn from_env() -> Result<Self, AuthError> {
        Self::new(
            require_env("MAL_CLIENT_ID")?,
            require_env("MAL_CLIENT_SECRET")?,
            require_env("MAL_REDIRECT_URI")?,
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

    /// Construye la configuración con endpoints explícitos (tests y proxies).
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
    pub fn authorize_url(&self, state: &str, verifier: &str) -> String {
        format!(
            "{}?response_type=code&client_id={}&state={}&redirect_uri={}&code_challenge={}&code_challenge_method=plain",
            self.authorize_url,
            encode(&self.client_id),
            encode(state),
            encode(&self.redirect_uri),
            encode(verifier),
        )
    }

    /// Canjea el código de autorización por un token.
    pub fn exchange_code(&self, code: &str, verifier: &str) -> Result<TokenSet, AuthError> {
        let form = [
            ("grant_type", "authorization_code"),
            ("client_id", self.client_id.as_str()),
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
            .header(
                "Authorization",
                format!("Basic {}", self.basic_credentials()),
            )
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

    fn basic_credentials(&self) -> String {
        STANDARD.encode(format!("{}:{}", self.client_id, self.client_secret))
    }
}

/// Ejecuta el flujo completo: escucha en loopback, abre el navegador y canjea el código.
pub fn connect(oauth: &MalOAuth, timeout: Duration) -> Result<TokenSet, AuthError> {
    let verifier = random_token(48);
    let state = random_token(24);

    let code = await_authorization(
        &oauth.redirect_uri,
        &state,
        &oauth.authorize_url(&state, &verifier),
        timeout,
    )?;

    oauth.exchange_code(&code, &verifier)
}

fn encode(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
}
