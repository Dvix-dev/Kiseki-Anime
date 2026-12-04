# ✨ Kiseki Anime

> **Anime al siguiente nivel.** Un cliente de código abierto, ultraligero y multiplataforma diseñado para disfrutar del anime en **4K reescalado y 60fps**, con sincronización total y arquitectura 100% agnóstica.

![Estado](https://img.shields.io/badge/Estado-v1.0.0-blueviolet?style=for-the-badge)
![Tauri](https://img.shields.io/badge/Tauri-v2-24C8DB?style=for-the-badge&logo=tauri&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Backend-000000?style=for-the-badge&logo=rust&logoColor=white)
![Plataformas](https://img.shields.io/badge/Plataformas-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android%20%7C%20iOS-success?style=for-the-badge)
![Licencia](https://img.shields.io/badge/Licencia-MIT-green?style=for-the-badge)

---

## 🚀 ¿Qué es Kiseki Anime?

**Kiseki Anime** nace para unificar en una sola aplicación rápida y moderna todo lo que un entusiasta del anime necesita: máxima fidelidad visual sin configuraciones imposibles, control absoluto de tu historial de visionado y libertad total para gestionar tus propias fuentes.

### Características Principales

* **🎨 Calidad Visual "Next-Level" (PC):** El motor es **mpv**, controlado por IPC desde la app, con perfiles en un clic para reescalado **4K (Anime4K v4.0.1)** e interpolación a **60fps**. La app lee posición, duración y pistas en vivo, y permite pausar, saltar, cambiar de pista y detener la sesión.
* **🔄 Sincronización Total:** Integración bidireccional con **AniList** y **MyAnimeList (MAL)**. Guarda el episodio y el segundo exacto en tu base de datos local SQLite, con soporte offline y sincronización automática al recuperar conexión.
* **📱 Experiencia Móvil Fluida — en desarrollo:** La interfaz ya se adapta a pantallas táctiles con barra inferior; la delegación de la reproducción a **reproductores externos** (SVPlayer, MPV-Android, VLC, MX Player, mpv∞) y la captura de retorno están en el roadmap.
* **🧩 Sistema de Extensiones Agnóstico:** El núcleo de Kiseki no aloja ni incluye contenido. Funciona mediante un contrato estándar de plugins externos que el usuario gestiona de forma independiente.
* **⚡ Ultraligero:** Construido con **Tauri v2** y **Rust**: el motor ocupa unos 9 MB en reposo y la interfaz usa el WebView del sistema en lugar de empaquetar un navegador propio.
* **⏭️ Comodidad Real:** Cliente de **AniSkip** con botón de saltar intro/outro, preferencias de audio (doblaje, original o inglés) y subtítulos persistidas, y elección de la pista durante la reproducción. Incluye modo oscuro OLED.

---

## 📌 Estado de implementación

**Ya funciona**

- Tracking bidireccional con AniList y MyAnimeList, cola offline persistente y reintentos automáticos.
- Biblioteca personal con filtros, buscador global, ficha de detalle y sección «En emisión».
- Marcado manual de episodios desde la ficha: guarda el avance, pasa a completado al llegar al final y encola el cambio para los proveedores conectados.
- Interfaz dividida en páginas independientes (Inicio, Biblioteca, Extensiones y Ajustes), con barra lateral de iconos en escritorio, barra inferior en móvil y gestos horizontales para cambiar de página.
- Inicio con tarjeta «Seguir viendo», resumen de la biblioteca y catálogo en emisión; rejilla de portadas común al buscador y ficha de anime en panel lateral.
- Gestor de extensiones (instalar, activar, actualizar y eliminar) y explorador que busca, lista episodios y abre la fuente en el reproductor externo de escritorio. `examples/mock-extension` permite probar el flujo completo.
- Temas OLED/Grafito/sistema con acentos, copias de seguridad JSON, perfil de calidad, preferencias de audio y subtítulos y orientación de pantalla guardados en SQLite.
- Comprobación de actualizaciones contra las releases públicas de GitHub al arrancar, con aviso de novedades una vez por versión; ambas opciones se desactivan en Ajustes.
- AniSkip: botón «Saltar intro/outro» en la barra de reproducción cuando el episodio está vinculado a una entrada con ID de MyAnimeList.
- Umbral de finalización del 85 % calculado en el backend.
- Motor mpv controlado por IPC: la app abre su propio canal, lee posición, duración, pausa y pistas en vivo, y ofrece una barra con pausa, salto de ±10 s, cambio de audio y subtítulos, y detener.
- Auto-tracking: cuando vinculas la reproducción con una entrada de tu biblioteca, el segundo actual se guarda cada pocos segundos y al 85 % se marca el episodio y se encola para AniList y MyAnimeList.
- Reanudación: al volver a abrir ese episodio, mpv arranca en el segundo guardado (con unos segundos de retroceso para recuperar el contexto).
- Modo ventana sin bordes de mpv (`--no-border`) y tamaños de ventana de 720p a 4K (`--geometry`), configurables en Ajustes → Reproducción para escalar la imagen con Lossless Scaling o Magpie.
- Perfiles Kiseki 4K y Ultra con shaders Anime4K v4.0.1 empaquetados (MIT): modo A *Fast* para 4K y modo A *HQ* para Ultra, más interpolación nativa a 60 fps.
- Perfil Experimental (IA): aplica un script `.vpy` propio (RIFE u otros filtros) mediante `--vf=vapoursynth=file=…`, configurable en Ajustes → Reproducción; sin script válido usa el escalado nativo. Necesita VapourSynth instalado: sin su librería el filtro no carga y ese perfil no reproduce.

**Pendiente**

- Reproductor nativo e Intents/URL Schemes en móvil, con captura de retorno.
- APK/AAB de Android firmado y prueba en un dispositivo real.
- Publicación de la release `v1.0.0` en GitHub; los instaladores de escritorio ya se compilan y prueban en local.

La aplicación compila y se ejecuta sin dependencias nativas de vídeo; para reproducir necesita `mpv` (o `mpv.net`) instalado, en el `PATH` o como copia portable junto al ejecutable.

---

## 🖥️ Requisitos del sistema

Kiseki Anime es ligero, pero el reescalado 4K y la interpolación a 60fps los hace la GPU. Las cifras son orientativas: el 4K se reescala desde la fuente (normalmente 1080p), así que la calidad final depende del archivo de origen y de que la GPU pueda con el perfil elegido.

| Componente | Mínimo (1080p) | Recomendado (1080p) | Recomendado (4K Anime4K + 60fps) |
| --- | --- | --- | --- |
| CPU | 4 núcleos · i3-8100 / Ryzen 3 2200G | 6 núcleos · i5-12400 / Ryzen 5 5600 | 8 núcleos · i7-12700 / Ryzen 7 5800X |
| GPU | Integrada con Vulkan/D3D11 · UHD 630 / Vega 8 | GTX 1650 / RX 6400 | RTX 3060 / RX 6600 XT o superior |
| VRAM | 2 GB (compartida) | 4 GB | 8 GB |
| RAM | 8 GB | 16 GB | 16 GB (32 GB con VapourSynth + RIFE) |
| Almacenamiento | 250 MB para la app | 1 GB libres para caché | 2 GB libres + espacio para shaders y fuentes |
| Sistema operativo | Windows 10 64-bit · macOS 12 · Linux glibc 2.31+ · Android 8 | Windows 11 · macOS 14 · Ubuntu 22.04+ | Igual que la columna anterior |
| Reproductor | mpv 0.37+ o mpv.net | mpv 0.38+ | mpv 0.38+ con GPU dedicada |
| Red | 8 Mbps por episodio 1080p | 15 Mbps | 40 Mbps (fuente 4K) |

Sin `mpv` la app sigue funcionando para biblioteca, búsqueda, extensiones y tracking; solo la reproducción necesita el reproductor. Se descarta de momento enlazar `libmpv` en tiempo de compilación: obligaría a tener cabeceras y librerías nativas en cada sistema y a distribuir el binario con la app. mpv ofrece los mismos shaders y la misma interpolación con una dependencia que el usuario instala o copia una sola vez.

---

## 🛠️ Stack Tecnológico

* **Core & Desktop/Mobile Shell:** [Tauri v2](https://v2.tauri.app/) (Rust)
* **Frontend:** React + TypeScript + TailwindCSS
* **Base de Datos Local:** SQLite
* **Motor de Reproducción (PC):** `mpv` (control por IPC) + shaders GLSL (Anime4K) + VapourSynth (opcional)
* **Tracking:** AniList GraphQL API & MyAnimeList API v2

---

## 🎯 Guía de Optimización Visual

El motor mpv aplica los shaders **Anime4K v4.0.1** incluidos en la app: **Kiseki 4K** usa el modo A *Fast* y **Kiseki Ultra** el modo A *HQ* con interpolación a 60 fps. Ambos se cargan automáticamente al reproducir desde el explorador de extensiones. La [guía de optimización visual](./docs/optimization.md) recoge además las alternativas externas (Magpie, VapourSynth + RIFE, Lossless Scaling, SVPlayer, mpv-android).

---

## 💻 Desarrollo y Compilación Local

### Prerrequisitos

* [Node.js](https://nodejs.org/) (v22 recomendado; mínimo v20)
* [`pnpm`](https://pnpm.io/) 10+ como gestor de paquetes
* [Rust](https://www.rust-lang.org/) (v1.94+) con los componentes `rustfmt` y `clippy` (`rustup component add rustfmt clippy`)
* Dependencias del sistema para [Tauri v2](https://v2.tauri.app/start/prerequisites/)
* [`mpv`](https://mpv.io/installation/) 0.37+ o `mpv.net` para reproducir (no hace falta para compilar; también vale una copia portable junto al ejecutable)

### Instalación rápida

```bash
# 1. Clonar el repositorio
git clone https://github.com/tu-usuario/kiseki-anime.git
cd kiseki-anime

# 2. Configurar variables de entorno
cp .env.example .env

# 3. Instalar dependencias
pnpm install

# 4. Ejecutar en modo desarrollo (PC)
pnpm tauri dev

# 5. Compilar el bundle de producción
pnpm tauri build
```

En Windows, `pnpm tauri build` deja el instalador `.msi` y el `.exe` (NSIS) en `src-tauri/target/release/bundle/`. El workflow `Desktop Bundles` (`.github/workflows/desktop-bundles.yml`) compila MSI/NSIS, AppImage/DEB y DMG bajo demanda y al publicar un tag `v*`, y los adjunta como artefactos. Los DMG se generan sin firmar ni notarizar, así que macOS pedirá confirmación al abrirlos. El workflow `Android Bundle` instala el SDK/NDK, genera el proyecto con `tauri android init` y compila un APK universal de depuración. También se puede compilar en local con el SDK 34 y el NDK 27: exporta `ANDROID_HOME` y `NDK_HOME`, ejecuta `pnpm tauri android init` una vez y después `pnpm tauri android build --apk --debug`; el APK queda en `src-tauri/gen/android/app/build/outputs/apk/universal/debug/` (unos 770 MB, porque incluye los símbolos de los cuatro ABIs). Los tests JVM del proyecto Android se ejecutan con `./gradlew :app:testUniversalDebugUnitTest` desde `src-tauri/gen/android` (Robolectric cubre la construcción del intent). Un APK/AAB de release firmado y la prueba en dispositivo siguen pendientes. La reproducción en Android delega en el reproductor instalado: el botón de reproducir de una fuente abre el selector del sistema (`ACTION_VIEW` con `video/*`) y envía la URL, el título, los subtítulos y la posición de reanudación como extras que MX Player y VLC aprovechan. Al volver del reproductor, un aviso ofrece marcar el episodio como visto y lo encola para AniList/MAL como cualquier otro progreso.

### Dónde está el ejecutable

Tras `pnpm tauri build`, o al descargar un artefacto del workflow `Desktop Bundles`:

| Archivo | Ruta | Uso |
| --- | --- | --- |
| Ejecutable portable | `src-tauri/target/release/kiseki-anime.exe` | Abrirlo directamente, sin instalar. Ya lleva la interfaz compilada. |
| Instalador MSI | `src-tauri/target/release/bundle/msi/Kiseki Anime_1.0.0_x64_en-US.msi` | Instalación con Windows Installer. |
| Instalador NSIS | `src-tauri/target/release/bundle/nsis/Kiseki Anime_1.0.0_x64-setup.exe` | Instalador `.exe` habitual. |

Si cambias el frontend o el backend, vuelve a ejecutar `pnpm tauri build`: los binarios no se actualizan solos. `pnpm tauri dev` no genera ningún `.exe`; abre la app desde el propio comando. Para compilar el ejecutable sin generar instaladores, usa `pnpm tauri build --no-bundle`. No uses `cargo build --release` a secas: sin la feature `custom-protocol` que añade el CLI, Tauri produce un binario en modo desarrollo que intenta cargar `http://127.0.0.1:1420` y la ventana muestra «conexión rechazada».

Para conectar tu cuenta de AniList, abre **Ajustes → AniList → Configurar credenciales** y pega el Client ID y el Client Secret de https://anilist.co/settings/developer. Registra allí la redirect URI que muestra el formulario (`http://127.0.0.1:1421/auth/anilist/callback` por defecto) y pulsa «Guardar credenciales». Las variables `ANILIST_CLIENT_ID`, `ANILIST_CLIENT_SECRET` y `ANILIST_REDIRECT_URI` de `.env` siguen funcionando como respaldo. El secreto y el token se guardan solo en la base SQLite local; el secreto nunca se envía al frontend ni se incluye en las copias de seguridad.

El progreso se guarda primero en local y se encola en SQLite. Un vigilante de la sesión de mpv revisa la posición cada segundo y, si el episodio alcanza el 85 %, lo marca como visto y lo encola sin intervención del usuario; el contexto viaja con la petición de reproducción solo si el usuario vincula el episodio con una entrada concreta de su biblioteca; el id que usa la extensión nunca se interpreta como id de tracking. La cola pendiente se reintenta al arrancar la app, cada cinco minutos y en cuanto la interfaz recupera la conexión, sin volver a encolar lo ya enviado. Desde la ficha de un anime puedes marcar hasta un episodio como visto; si hay una cuenta conectada, el cambio entra en la cola de sincronización.

Para MyAnimeList, abre **Ajustes → MyAnimeList → Configurar credenciales**, pega el Client ID y el Client Secret de https://myanimelist.net/apiconfig y registra allí la misma redirect URI que muestra el formulario (`http://127.0.0.1:1422/auth/mal/callback` por defecto). Las variables `MAL_CLIENT_ID`, `MAL_CLIENT_SECRET` y `MAL_REDIRECT_URI` de `.env` siguen valiendo como respaldo. MAL usa PKCE en modo `plain` y autenticación Basic al canjear el código; el token, igual que el de AniList, se guarda solo en SQLite.

Al importar la biblioteca, cada título se concilia por fecha de modificación: si el cambio local es más reciente se conserva y se encola para enviarlo, y si AniList se actualizó después se aplican su episodio, estado y puntuación. La fecha remota (`updatedAt`) se guarda junto al progreso para que la siguiente importación compare contra el estado real.

El gestor de extensiones instala manifiestos `manifest.json` desde una URL o una ruta local, los valida y los guarda en SQLite. Cada extensión declara sus idiomas y capacidades (`search`, `anime-info`, `episodes`, `stream-sources`) y resuelve el contrato por HTTP; el núcleo no incluye ninguna fuente de contenido. El formato del manifiesto y el protocolo están documentados en [docs/extensions.md](./docs/extensions.md); el backend incluye además un `MockProvider` con *Big Buck Bunny* para validar el contrato sin servicios externos. El explorador de extensiones busca dentro de una extensión activa, lista sus episodios y abre la fuente elegida en el reproductor externo configurado. Para probarlo sin servicios externos, `examples/mock-extension` incluye un manifiesto y un servidor local con *Big Buck Bunny* (consulta [docs/extensions.md](./docs/extensions.md)).

Las preferencias de audio (doblaje, original o inglés) y de subtítulos se guardan en SQLite y se envían a la extensión al resolver fuentes; dentro de cada fuente se elige la primera pista que coincida con los idiomas preferidos. Durante la reproducción, la barra lee las pistas reales del archivo y permite cambiar la de audio o activar y desactivar los subtítulos.

El backend consulta la API pública de AniSkip para obtener los tramos de intro y outro de cada episodio y aplica un umbral de finalización del 85 % al auto-tracking. El botón de salto aparece en la barra cuando la reproducción está vinculada a una entrada con id de MyAnimeList.

El perfil de calidad visual (Estándar, Kiseki 4K, Kiseki Ultra o Experimental) se elige en **Ajustes → Reproducción**, se guarda en SQLite y se aplica al lanzar mpv: los perfiles de reescalado usan escaladores de alta calidad y los de 60 fps activan la interpolación.

El reproductor se elige en Ajustes: la app detecta `mpv` y `mpv.net` en el `PATH`, en sus carpetas de instalación habituales y junto al ejecutable. «Reproducir» en el explorador de extensiones abre la fuente en el motor interno, que lanza mpv con `--input-ipc-server` y muestra la barra de reproducción con posición, duración, pausa, salto de ±10 segundos y detener; «Reproductor externo» mantiene el lanzamiento directo sin IPC. También se puede elegir cualquier otro binario con el diálogo del sistema o escribir la ruta a mano. Se lanza con `--start`, `--sub-file` y `--force-media-title`; la elección se guarda en SQLite. El botón «Probar con Big Buck Bunny» reproduce un vídeo de demostración público con el ejecutable configurado; con `mpv` 0.42 se ha verificado que decodifica esa fuente sin errores.

Al arrancar, si está activada la búsqueda de actualizaciones, la app consulta la última release pública de GitHub y compara las versiones de forma numérica (`0.10.0` es mayor que `0.9.0`). Si hay una versión nueva y el aviso está activo, muestra una sola vez las notas de esa versión; al cerrarlo se guarda cuál se ha visto y no vuelve a aparecer hasta la siguiente. El aviso enlaza a la release y, al final, incluye un acceso a Ajustes que resalta la tarjeta de actualizaciones durante un segundo y medio. No descarga ni ejecuta nada por su cuenta.

Las copias de seguridad se escriben como JSON versionado con ajustes, progreso y extensiones (manifiesto incluido). El archivo de destino o de origen se elige con el diálogo nativo del sistema. La importación fusiona por clave y nunca incluye tokens de AniList ni de MyAnimeList. Además, una copia automática diaria se guarda en la carpeta de datos de la app y se conservan las 7 últimas; se puede desactivar desde la tarjeta de copias.

La apariencia ofrece tema OLED (predeterminado), Grafito y seguimiento del sistema, además de cinco colores de acento. El tema y el acento se guardan en SQLite y se aplican al arrancar.

### Tests

```bash
# Tests del frontend (Vitest)
pnpm test

# Tests del backend en Rust
cd src-tauri && cargo test
```

El motor tiene además una prueba en vivo, fuera de CI, que reproduce con `mpv` real y `examples/mock-extension`: perfiles Kiseki 4K/Ultra con Anime4K, salto, pausa, reanudación, subtítulos, cambio de pista de audio, ventana sin bordes y perfil Experimental sin script, además de consultar la API pública de AniSkip:

```bash
KISEKI_MPV=src-tauri/target/release/mpv.exe cargo test --test playback_live -- --ignored --nocapture
```

### Lint y formato

```bash
# Frontend: ESLint + Prettier
pnpm lint
pnpm format:check

# Backend: Clippy + rustfmt (desde src-tauri)
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

La integración continua (`.github/workflows/ci.yml`) ejecuta formato, lint y tests de frontend y backend en cada `push` a `main` y en cada `pull_request`.

---

## 🧱 Estructura del Proyecto

```text
.
├── src/                      # Frontend React + TypeScript
│   ├── components/           # UI reutilizable
│   ├── pages/                # Vistas de la aplicación
│   ├── services/             # Tracking AniList/MAL y gestor de extensiones
│   └── types/                # Contratos estrictos de TypeScript
├── src-tauri/                # Backend Rust (Tauri v2)
│   ├── src/player/           # mpv, perfiles y shaders Anime4K
│   ├── src/db/               # Persistencia SQLite y migraciones
│   ├── src/extensions/       # Contrato de extensiones externas
│   └── tests/                # Tests de integración en Rust
└── docs/                     # Roadmap, directrices y guías del proyecto
```

---

## 🗺️ Roadmap

El progreso detallado y en tiempo real del proyecto se gestiona en [docs/ROADMAP.md](./docs/ROADMAP.md).

---

## ⚖️ Aviso Legal (Disclaimer)

**Kiseki Anime** es exclusivamente un cliente de gestión, seguimiento (tracking) y reproducción de medios de código abierto.

* Este repositorio **NO** aloja, distribuye, indexa ni enlaza a ningún archivo de vídeo, stream ni contenido protegido por derechos de autor.
* Los desarrolladores no proporcionan, mantienen ni respaldan extensiones o plugins de terceros.
* El usuario es el único responsable de las fuentes locales o extensiones externas que decida utilizar con la aplicación y del cumplimiento de las leyes aplicables en su país.

---

## 🤝 Contribuciones y Licencia

Las contribuciones son bienvenidas. Por favor, revisa las [directrices del proyecto](./docs/AGENT_GUIDELINES.md) antes de abrir una Pull Request y asegúrate de que todos los tests pasan correctamente.

Distribuido bajo licencia MIT. Consulta el archivo [LICENSE](./LICENSE) para más información.
