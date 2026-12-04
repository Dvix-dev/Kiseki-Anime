//! Cliente de la API pública de AniSkip para tiempos de intro y outro.
//!
//! AniSkip relaciona los tiempos con el ID de MyAnimeList y el número de
//! episodio. La consulta no requiere cuenta y un `404` significa simplemente
//! que ese episodio no tiene tiempos registrados.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::PlayerError;

/// Endpoint oficial de AniSkip v2.
pub const ANISKIP_API_URL: &str = "https://api.aniskip.com/v2/skip-times";

/// Tipo de tramo que el usuario puede saltar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkipKind {
    /// Cabecera de apertura.
    Opening,
    /// Cabecera de cierre.
    Ending,
    /// Apertura mezclada con contenido.
    MixedOpening,
    /// Cierre mezclado con contenido.
    MixedEnding,
}

impl SkipKind {
    fn from_api(value: &str) -> Option<Self> {
        match value {
            "op" => Some(Self::Opening),
            "ed" => Some(Self::Ending),
            "mixed-op" => Some(Self::MixedOpening),
            "mixed-ed" => Some(Self::MixedEnding),
            _ => None,
        }
    }
}

/// Tramo de tiempo que se puede saltar.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkipTime {
    /// Tipo de tramo (intro, outro o versión mezclada).
    pub kind: SkipKind,
    /// Segundo en el que empieza el tramo.
    pub start_seconds: f64,
    /// Segundo en el que termina el tramo.
    pub end_seconds: f64,
}

/// Cliente mínimo de AniSkip.
#[derive(Debug, Clone)]
pub struct AniSkipClient {
    endpoint: String,
    http: reqwest::blocking::Client,
}

impl Default for AniSkipClient {
    fn default() -> Self {
        Self::new()
    }
}

impl AniSkipClient {
    /// Cliente apuntando al endpoint oficial.
    pub fn new() -> Self {
        Self::with_endpoint(ANISKIP_API_URL)
    }

    /// Cliente con un endpoint explícito (tests y proxies).
    pub fn with_endpoint(endpoint: impl Into<String>) -> Self {
        let http = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .unwrap_or_default();

        Self {
            endpoint: endpoint.into(),
            http,
        }
    }

    /// Recupera los tramos de intro y outro de un episodio.
    ///
    /// AniSkip exige `episodeLength` en segundos y filtra por él; `0` consulta
    /// todas las releases del episodio. Sin duración conocida se envía `0`
    /// porque omitir el parámetro hace que la API responda `400`. Un episodio
    /// sin datos devuelve una lista vacía, no un error.
    pub fn skip_times(
        &self,
        mal_id: u64,
        episode: u32,
        episode_length: Option<u32>,
    ) -> Result<Vec<SkipTime>, PlayerError> {
        let mut query = url::form_urlencoded::Serializer::new(String::new());
        query.append_pair("types[]", "op");
        query.append_pair("types[]", "ed");

        query.append_pair(
            "episodeLength",
            &episode_length.unwrap_or_default().to_string(),
        );

        let url = format!(
            "{}/{}/{}?{}",
            self.endpoint,
            mal_id,
            episode,
            query.finish()
        );

        let response = self
            .http
            .get(&url)
            .send()
            .map_err(|error| PlayerError::Network(error.to_string()))?;

        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(Vec::new());
        }

        let status = response.status();
        let body = response
            .text()
            .map_err(|error| PlayerError::InvalidResponse(error.to_string()))?;

        if !status.is_success() {
            return Err(PlayerError::Http(format!("{status}: {body}")));
        }

        let payload: SkipTimesPayload = serde_json::from_str(&body)
            .map_err(|error| PlayerError::InvalidResponse(error.to_string()))?;

        if !payload.found {
            return Ok(Vec::new());
        }

        let mut times: Vec<SkipTime> = payload
            .results
            .into_iter()
            .filter_map(|result| {
                let kind = SkipKind::from_api(&result.skip_type)?;

                Some(SkipTime {
                    kind,
                    start_seconds: result.interval.start_time,
                    end_seconds: result.interval.end_time,
                })
            })
            .collect();

        times.sort_by(|left, right| left.start_seconds.total_cmp(&right.start_seconds));

        Ok(times)
    }
}

#[derive(Debug, Deserialize)]
struct SkipTimesPayload {
    #[serde(default)]
    found: bool,
    #[serde(default)]
    results: Vec<SkipResult>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SkipResult {
    interval: SkipInterval,
    #[serde(default)]
    skip_type: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SkipInterval {
    start_time: f64,
    end_time: f64,
}
