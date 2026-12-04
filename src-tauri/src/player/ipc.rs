//! Control de mpv a través de su servidor IPC.
//!
//! mpv expone un canal JSON por líneas cuando se lanza con
//! `--input-ipc-server`. La app se conecta, observa `time-pos`, `duration`,
//! `pause` y `media-title`, y envía comandos de pausa, salto y cierre.
//! En Windows el canal es una named pipe y en Unix un socket local.

#[cfg(windows)]
use std::io::Read;
use std::io::Write;
#[cfg(unix)]
use std::io::{BufRead, BufReader};
#[cfg(windows)]
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{
    media_arguments, mpv_options_for, scaling_geometry, vapoursynth_filter, PlayerError,
    QualityProfile,
};

/// Tiempo máximo para que mpv cree su canal al arrancar.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// Espera entre intentos de conexión con el canal.
const CONNECT_RETRY: Duration = Duration::from_millis(50);

#[cfg(windows)]
type Pipe = std::fs::File;
#[cfg(unix)]
type Pipe = std::os::unix::net::UnixStream;

/// Datos del título en reproducción para el auto-tracking.
///
/// Solo viaja cuando la interfaz dispone de un id de tracking explícito; nunca
/// se deduce del identificador que usa la extensión.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackContext {
    /// Identificador del anime en el proveedor de tracking.
    pub anime_id: i64,
    /// Título que se guarda en la biblioteca local.
    pub title: String,
    /// Episodio que se está viendo.
    pub episode: i64,
    /// Total de episodios, si se conoce.
    #[serde(default)]
    pub total_episodes: Option<i64>,
    /// ID de MyAnimeList con el que AniSkip busca intro y outro.
    #[serde(default)]
    pub mal_id: Option<i64>,
}

/// Petición de reproducción del motor interno.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackStart {
    /// URL del medio resuelta por una extensión externa.
    pub url: String,
    /// Subtítulo opcional.
    #[serde(default)]
    pub subtitle_url: Option<String>,
    /// Título mostrado por el reproductor y por la barra de la app.
    #[serde(default)]
    pub title: Option<String>,
    /// Segundo desde el que empezar.
    #[serde(default)]
    pub start_seconds: u64,
    /// Perfil de calidad visual aplicado al motor.
    pub profile: QualityProfile,
    /// Abre la ventana de mpv sin decoración (Lossless Scaling, Magpie).
    #[serde(default)]
    pub borderless: bool,
    /// Tamaño de ventana para escaladores externos: `native`, `720p`, `1080p`…
    #[serde(default)]
    pub window_size: String,
    /// Contexto opcional para guardar el progreso al alcanzar el 85 %.
    #[serde(default)]
    pub context: Option<PlaybackContext>,
}

/// Estado en vivo de la reproducción.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackStatus {
    /// Hay una sesión de mpv en marcha.
    pub active: bool,
    /// El reproductor está en pausa.
    pub paused: bool,
    /// Posición actual en segundos.
    pub position: f64,
    /// Duración total en segundos (0 si aún se desconoce).
    pub duration: f64,
    /// Título del medio según mpv.
    pub title: Option<String>,
    /// Pistas de audio, vídeo y subtítulos del medio.
    pub tracks: Vec<PlaybackTrack>,
    /// Contexto con el que se abrió la sesión (título y episodio).
    #[serde(default)]
    pub context: Option<PlaybackContext>,
}

/// Pista del medio según la lista de mpv.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackTrack {
    /// Identificador interno de mpv (`aid`, `sid` o `vid`).
    pub id: i64,
    /// Tipo de pista: `audio`, `video` o `sub`.
    #[serde(rename = "type")]
    pub kind: String,
    /// Idioma declarado por el archivo.
    pub language: Option<String>,
    /// Título de la pista.
    pub title: Option<String>,
    /// Códec de la pista.
    pub codec: Option<String>,
    /// La pista está activa.
    pub selected: bool,
    /// La pista viene de un archivo externo.
    pub external: bool,
}

static NEXT_SESSION: AtomicU32 = AtomicU32::new(1);

/// Ruta única del canal IPC de una sesión.
pub fn next_ipc_path() -> PathBuf {
    let id = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);

    #[cfg(windows)]
    {
        PathBuf::from(format!(r"\\.\pipe\kiseki-mpv-{}-{id}", std::process::id()))
    }

    #[cfg(unix)]
    {
        std::env::temp_dir().join(format!("kiseki-mpv-{}-{id}.sock", std::process::id()))
    }
}

/// Shaders de Anime4K que carga cada perfil, en su orden de ejecución.
///
/// Se usan los modos A de Anime4K v4.0.1: `Fast` para 4K y `HQ` para Ultra.
pub fn anime4k_shader_names(profile: QualityProfile) -> &'static [&'static str] {
    const FAST: [&str; 6] = [
        "Anime4K_Clamp_Highlights.glsl",
        "Anime4K_Restore_CNN_M.glsl",
        "Anime4K_Upscale_CNN_x2_M.glsl",
        "Anime4K_AutoDownscalePre_x2.glsl",
        "Anime4K_AutoDownscalePre_x4.glsl",
        "Anime4K_Upscale_CNN_x2_S.glsl",
    ];
    const HQ: [&str; 6] = [
        "Anime4K_Clamp_Highlights.glsl",
        "Anime4K_Restore_CNN_VL.glsl",
        "Anime4K_Upscale_CNN_x2_VL.glsl",
        "Anime4K_AutoDownscalePre_x2.glsl",
        "Anime4K_AutoDownscalePre_x4.glsl",
        "Anime4K_Upscale_CNN_x2_M.glsl",
    ];

    match profile {
        QualityProfile::Kiseki4K => &FAST,
        QualityProfile::KisekiUltra => &HQ,
        QualityProfile::Standard | QualityProfile::ExperimentalAi => &[],
    }
}

/// Rutas de los shaders de un perfil dentro de `directory`.
///
/// Devuelve una lista vacía si el perfil no usa Anime4K o si falta algún
/// archivo: una cadena incompleta de shaders daría una imagen incorrecta, así
/// que se prefiere el escalado nativo de mpv.
pub fn anime4k_shader_paths(directory: &Path, profile: QualityProfile) -> Vec<PathBuf> {
    let names = anime4k_shader_names(profile);

    if names.is_empty() {
        return Vec::new();
    }

    let paths: Vec<PathBuf> = names.iter().map(|name| directory.join(name)).collect();

    if paths.iter().all(|path| path.is_file()) {
        paths
    } else {
        Vec::new()
    }
}

/// Argumentos con los que se lanza mpv para el motor controlado por IPC.
pub fn playback_args(
    request: &PlaybackStart,
    ipc_path: &Path,
    shaders: &[PathBuf],
    vapoursynth: Option<&Path>,
) -> Vec<String> {
    let mut args = vec![
        format!("--input-ipc-server={}", ipc_path.display()),
        "--force-window=yes".to_string(),
        "--no-terminal".to_string(),
    ];

    if request.borderless {
        args.push("--no-border".to_string());
    }

    if let Some(geometry) = scaling_geometry(&request.window_size) {
        args.push(geometry);
    }

    args.extend(mpv_options_for(request.profile));

    for shader in shaders {
        args.push(format!("--glsl-shaders-append={}", shader.display()));
    }

    if let Some(filter) = vapoursynth_filter(vapoursynth) {
        args.push(filter);
    }
    args.extend(media_arguments(
        &request.url,
        request.subtitle_url.as_deref(),
        request.title.as_deref(),
        request.start_seconds,
    ));

    args
}

fn open_pipe(path: &Path) -> std::io::Result<Pipe> {
    #[cfg(windows)]
    {
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
    }

    #[cfg(unix)]
    {
        std::os::unix::net::UnixStream::connect(path)
    }
}

fn connect(path: &Path) -> Result<Pipe, PlayerError> {
    let deadline = Instant::now() + CONNECT_TIMEOUT;

    loop {
        match open_pipe(path) {
            Ok(pipe) => return Ok(pipe),
            Err(error) => {
                if Instant::now() >= deadline {
                    return Err(PlayerError::Launch(format!(
                        "mpv no abrió el canal IPC: {error}"
                    )));
                }
            }
        }

        thread::sleep(CONNECT_RETRY);
    }
}

/// Sesión de mpv controlada por IPC.
pub struct PlayerSession {
    child: Child,
    writer: Pipe,
    status: Arc<Mutex<PlaybackStatus>>,
    reader: Option<thread::JoinHandle<()>>,
}

impl PlayerSession {
    /// Lanza mpv con el perfil y los shaders indicados y conecta con su canal IPC.
    pub fn start(
        player: &str,
        request: &PlaybackStart,
        shaders: &[PathBuf],
        vapoursynth: Option<&Path>,
    ) -> Result<Self, PlayerError> {
        if request.url.trim().is_empty() {
            return Err(PlayerError::Launch(
                "la URL del medio está vacía".to_string(),
            ));
        }

        if !Path::new(player).is_file() {
            return Err(PlayerError::Launch(format!(
                "el reproductor no existe: {player}"
            )));
        }

        let ipc_path = next_ipc_path();
        let args = playback_args(request, &ipc_path, shaders, vapoursynth);

        let mut child = Command::new(player)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| PlayerError::Launch(error.to_string()))?;

        let pipe = match connect(&ipc_path) {
            Ok(pipe) => pipe,
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        };

        let writer = pipe
            .try_clone()
            .map_err(|error| PlayerError::Launch(error.to_string()))?;

        let status = Arc::new(Mutex::new(PlaybackStatus {
            active: true,
            context: request.context.clone(),
            ..PlaybackStatus::default()
        }));

        let reader_status = Arc::clone(&status);

        #[cfg(windows)]
        let reader = thread::spawn(move || read_loop(pipe, reader_status));

        #[cfg(unix)]
        let reader = thread::spawn(move || read_loop(BufReader::new(pipe), reader_status));

        let session = Self {
            child,
            writer,
            status,
            reader: Some(reader),
        };

        for property in ["time-pos", "duration", "pause", "media-title", "track-list"] {
            session.send(&json!({ "command": ["observe_property", 1, property] }))?;
        }

        Ok(session)
    }

    /// Referencia compartida al estado, para observarlo desde fuera.
    pub fn status_handle(&self) -> Arc<Mutex<PlaybackStatus>> {
        Arc::clone(&self.status)
    }

    /// Copia del estado actual de la reproducción.
    pub fn status(&self) -> PlaybackStatus {
        self.status
            .lock()
            .map(|status| status.clone())
            .unwrap_or_default()
    }

    /// Pausa o reanuda la reproducción.
    pub fn set_paused(&self, paused: bool) -> Result<(), PlayerError> {
        self.send(&json!({ "command": ["set_property", "pause", paused] }))
    }

    /// Salta a un segundo concreto del medio.
    pub fn seek(&self, seconds: f64) -> Result<(), PlayerError> {
        self.send(&json!({ "command": ["seek", seconds, "absolute"] }))
    }

    /// Selecciona una pista por su identificador; `None` la desactiva.
    pub fn set_track(&self, kind: &str, id: Option<i64>) -> Result<(), PlayerError> {
        let Some(property) = track_property(kind) else {
            return Err(PlayerError::Launch(format!(
                "tipo de pista desconocido: {kind}"
            )));
        };

        let value = id.map_or_else(|| json!("no"), |id| json!(id));

        self.send(&json!({ "command": ["set_property", property, value] }))
    }

    fn send(&self, command: &Value) -> Result<(), PlayerError> {
        let mut line = command.to_string();
        line.push('\n');

        let mut writer = &self.writer;

        writer
            .write_all(line.as_bytes())
            .and_then(|_| writer.flush())
            .map_err(|error| PlayerError::Launch(format!("no se pudo hablar con mpv: {error}")))
    }
}

impl Drop for PlayerSession {
    fn drop(&mut self) {
        let _ = self.send(&json!({ "command": ["quit"] }));
        let _ = self.child.kill();
        let _ = self.child.wait();

        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}

/// Límite de seguridad para una línea sin salto: mpv siempre termina en `\n`.
#[cfg(windows)]
const MAX_PENDING_BYTES: usize = 1024 * 1024;

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    /// Consulta los bytes disponibles en un named pipe sin consumirlos.
    fn PeekNamedPipe(
        pipe: *mut std::ffi::c_void,
        buffer: *mut std::ffi::c_void,
        size: u32,
        read: *mut u32,
        available: *mut u32,
        left: *mut u32,
    ) -> i32;
}

/// Aplica las líneas completas recibidas de mpv al estado compartido.
#[cfg(windows)]
fn drain_lines(pending: &mut Vec<u8>, status: &Arc<Mutex<PlaybackStatus>>) {
    while let Some(index) = pending.iter().position(|byte| *byte == b'\n') {
        let line: Vec<u8> = pending.drain(..=index).collect();
        let text = String::from_utf8_lossy(&line);
        let text = text.trim();

        if text.is_empty() {
            continue;
        }

        if let Ok(mut status) = status.lock() {
            apply_event(text, &mut status);
        }
    }

    if pending.len() > MAX_PENDING_BYTES {
        pending.clear();
    }
}

/// Lee el canal de Windows sin dejar una lectura pendiente.
///
/// Un handle de named pipe abierto en modo sincrónico serializa sus
/// operaciones: con un `read` bloqueado esperando eventos, la siguiente
/// escritura de la sesión (pausa, salto, `observe_property`) se queda esperando
/// para siempre. Por eso se consulta primero cuántos bytes hay disponibles y
/// solo entonces se lee, de modo que el canal nunca esté ocupado por una
/// lectura pendiente.
#[cfg(windows)]
fn read_loop(mut pipe: Pipe, status: Arc<Mutex<PlaybackStatus>>) {
    let handle = pipe.as_raw_handle();
    let mut buffer = [0u8; 8192];
    let mut pending: Vec<u8> = Vec::new();

    loop {
        let mut available = 0u32;
        let peeked = unsafe {
            PeekNamedPipe(
                handle,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                &mut available,
                std::ptr::null_mut(),
            )
        };

        if peeked == 0 {
            break;
        }

        if available == 0 {
            thread::sleep(Duration::from_millis(20));
            continue;
        }

        let read = match pipe.read(&mut buffer) {
            Ok(read) => read,
            Err(_) => break,
        };

        if read == 0 {
            break;
        }

        pending.extend_from_slice(&buffer[..read]);
        drain_lines(&mut pending, &status);
    }

    if let Ok(mut status) = status.lock() {
        status.active = false;
    }
}

/// Lee el canal de Unix, donde el socket es full-duplex y no se serializa.
#[cfg(unix)]
fn read_loop(reader: impl BufRead, status: Arc<Mutex<PlaybackStatus>>) {
    for line in reader.lines() {
        let Ok(line) = line else {
            break;
        };

        if let Ok(mut status) = status.lock() {
            apply_event(&line, &mut status);
        }
    }

    if let Ok(mut status) = status.lock() {
        status.active = false;
    }
}

/// Propiedad de mpv que selecciona cada tipo de pista.
pub fn track_property(kind: &str) -> Option<&'static str> {
    match kind {
        "audio" => Some("aid"),
        "subtitle" => Some("sid"),
        "video" => Some("vid"),
        _ => None,
    }
}

fn parse_tracks(data: Option<&Value>) -> Vec<PlaybackTrack> {
    data.and_then(Value::as_array)
        .map(|tracks| {
            tracks
                .iter()
                .filter_map(|track| {
                    let id = track.get("id")?.as_i64()?;

                    Some(PlaybackTrack {
                        id,
                        kind: track
                            .get("type")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                        language: track
                            .get("lang")
                            .and_then(Value::as_str)
                            .map(str::to_string),
                        title: track
                            .get("title")
                            .and_then(Value::as_str)
                            .map(str::to_string),
                        codec: track
                            .get("codec")
                            .and_then(Value::as_str)
                            .map(str::to_string),
                        selected: track
                            .get("selected")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                        external: track
                            .get("external")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Aplica una línea del canal IPC al estado de reproducción.
///
/// Devuelve `true` si la línea era un evento relevante.
pub fn apply_event(line: &str, status: &mut PlaybackStatus) -> bool {
    let Ok(value) = serde_json::from_str::<Value>(line) else {
        return false;
    };

    match value.get("event").and_then(Value::as_str) {
        Some("property-change") => {
            let Some(name) = value.get("name").and_then(Value::as_str) else {
                return false;
            };

            match name {
                "time-pos" => {
                    if let Some(position) = value.get("data").and_then(Value::as_f64) {
                        status.position = position;
                    }
                }
                "duration" => {
                    if let Some(duration) = value.get("data").and_then(Value::as_f64) {
                        status.duration = duration;
                    }
                }
                "pause" => {
                    status.paused = value.get("data").and_then(Value::as_bool).unwrap_or(false);
                }
                "media-title" => {
                    if let Some(title) = value.get("data").and_then(Value::as_str) {
                        status.title = Some(title.to_string());
                    }
                }
                "track-list" => {
                    status.tracks = parse_tracks(value.get("data"));
                }
                _ => return false,
            }

            true
        }
        Some("file-loaded") => {
            status.active = true;
            true
        }
        Some("end-file") => {
            status.active = false;
            true
        }
        _ => false,
    }
}
