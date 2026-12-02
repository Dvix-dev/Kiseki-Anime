# ✨ Kiseki Anime

> **Anime al siguiente nivel.** Un cliente de código abierto, ultraligero y multiplataforma diseñado para disfrutar del anime en **4K reescalado y 60fps**, con sincronización total y arquitectura 100% agnóstica.

![Estado](https://img.shields.io/badge/Estado-En%20Desarrollo-blueviolet?style=for-the-badge)
![Tauri](https://img.shields.io/badge/Tauri-v2-24C8DB?style=for-the-badge&logo=tauri&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-Backend-000000?style=for-the-badge&logo=rust&logoColor=white)
![Plataformas](https://img.shields.io/badge/Plataformas-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android%20%7C%20iOS-success?style=for-the-badge)
![Licencia](https://img.shields.io/badge/Licencia-MIT-green?style=for-the-badge)

---

## 🚀 ¿Qué es Kiseki Anime?

**Kiseki Anime** nace para unificar en una sola aplicación rápida y moderna todo lo que un entusiasta del anime necesita: máxima fidelidad visual sin configuraciones imposibles, control absoluto de tu historial de visionado y libertad total para gestionar tus propias fuentes.

### Características Principales

* **🎨 Calidad Visual "Next-Level" (PC):** Motor nativo basado en `libmpv` con perfiles en un clic para reescalado **4K (Anime4K)** e interpolación a **60fps** en tiempo real, totalmente gratis y sin depender de software externo.
* **🔄 Sincronización Total:** Integración bidireccional con **AniList** y **MyAnimeList (MAL)**. Guarda el episodio y el segundo exacto en tu base de datos local SQLite, con soporte offline y sincronización automática al recuperar conexión.
* **📱 Experiencia Móvil Fluida:** Interfaz adaptada a pantallas táctiles con soporte nativo para delegar la reproducción a **reproductores externos** (SVPlayer, MPV-Android, VLC, MX Player, mpv∞) manteniendo el tracking sincronizado.
* **🧩 Sistema de Extensiones Agnóstico:** El núcleo de Kiseki no aloja ni incluye contenido. Funciona mediante un contrato estándar de plugins externos que el usuario gestiona de forma independiente.
* **⚡ Ultraligero:** Construido con **Tauri v2** y **Rust**, consumiendo una fracción de la memoria RAM que requieren los clientes basados en Electron.
* **⏭️ Comodidad Real:** Detección automática de intros/outros vía **AniSkip**, soporte para múltiples pistas de audio/subtítulos (ASS/SRT) y modo oscuro OLED.

---

## 🛠️ Stack Tecnológico

* **Core & Desktop/Mobile Shell:** [Tauri v2](https://v2.tauri.app/) (Rust)
* **Frontend:** React + TypeScript + TailwindCSS
* **Base de Datos Local:** SQLite
* **Motor de Reproducción (PC):** `libmpv` + Shaders GLSL (Anime4K) + VapourSynth (opcional)
* **Tracking:** AniList GraphQL API & MyAnimeList API v2

---

## 🎯 Guía de Optimización Visual

Kiseki Anime incluye mejoras visuales integradas de serie: el perfil **Kiseki Ultra** combina Anime4K con la interpolación de MPV para lograr 4K y 60fps sin software de pago. Para el resto de configuraciones recomendadas (Magpie, VapourSynth + RIFE, Lossless Scaling, SVPlayer, mpv-android), consulta la [guía de optimización visual](./docs/optimization.md).

---

## 💻 Desarrollo y Compilación Local

### Prerrequisitos

* [Node.js](https://nodejs.org/) (v22 recomendado; mínimo v20)
* [`pnpm`](https://pnpm.io/) 10+ como gestor de paquetes
* [Rust](https://www.rust-lang.org/) (v1.77+) con los componentes `rustfmt` y `clippy` (`rustup component add rustfmt clippy`)
* Dependencias del sistema para [Tauri v2](https://v2.tauri.app/start/prerequisites/)
* `libmpv` instalado en tu sistema (para compilar el reproductor de escritorio)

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

Para conectar tu cuenta de AniList, rellena `ANILIST_CLIENT_ID` y `ANILIST_CLIENT_SECRET` en `.env` y registra en AniList la redirect URI exacta de `ANILIST_REDIRECT_URI` (`http://127.0.0.1:1421/auth/anilist/callback` por defecto). El token se guarda solo en la base SQLite local.

El progreso se guarda primero en local y se encola en SQLite. La cola pendiente se reintenta al arrancar la app, cada cinco minutos y en cuanto la interfaz recupera la conexión, sin volver a encolar lo ya enviado.

Para MyAnimeList rellena `MAL_CLIENT_ID`, `MAL_CLIENT_SECRET` y `MAL_REDIRECT_URI` en `.env` y registra esa misma URL (`http://127.0.0.1:1422/auth/mal/callback` por defecto) en https://myanimelist.net/apiconfig. MAL usa PKCE en modo `plain` y autenticación Basic al canjear el código; el token, igual que el de AniList, se guarda solo en SQLite.

Al importar la biblioteca, cada título se concilia por fecha de modificación: si el cambio local es más reciente se conserva y se encola para enviarlo, y si AniList se actualizó después se aplican su episodio, estado y puntuación. La fecha remota (`updatedAt`) se guarda junto al progreso para que la siguiente importación compare contra el estado real.

El gestor de extensiones instala manifiestos `manifest.json` desde una URL o una ruta local, los valida y los guarda en SQLite. Cada extensión declara sus idiomas y capacidades (`search`, `anime-info`, `episodes`, `stream-sources`) y resuelve el contrato por HTTP; el núcleo no incluye ninguna fuente de contenido. El formato del manifiesto y el protocolo están documentados en [docs/extensions.md](./docs/extensions.md); el backend incluye además un `MockProvider` con *Big Buck Bunny* para validar el contrato sin servicios externos. El explorador de extensiones busca dentro de una extensión activa, lista sus episodios y abre la fuente elegida en el reproductor externo configurado. Para probarlo sin servicios externos, `examples/mock-extension` incluye un manifiesto y un servidor local con *Big Buck Bunny* (consulta [docs/extensions.md](./docs/extensions.md)).

Las preferencias de audio (doblaje, original o inglés) y de subtítulos se guardan en SQLite y se envían a la extensión al resolver fuentes; dentro de cada fuente se elige la primera pista que coincida con los idiomas preferidos.

El backend consulta la API pública de AniSkip para obtener los tramos de intro y outro de cada episodio y expone un umbral de finalización del 85% para el auto-tracking. El botón de salto y el marcado automático se conectarán al motor de reproducción cuando se integre libmpv.

El perfil de calidad visual (Estándar, Kiseki 4K, Kiseki Ultra o Experimental) se elige en la pantalla de inicio y se guarda en SQLite; el motor libmpv lo aplicará al reproducir.

El reproductor externo se configura con la ruta de su ejecutable (por ejemplo, `mpv`) y se lanza con `--start`, `--sub-file` y `--force-media-title`; la ruta también se guarda en SQLite.

Las copias de seguridad se escriben como JSON versionado con ajustes, progreso y extensiones (manifiesto incluido). La importación fusiona por clave y nunca incluye tokens de AniList ni de MyAnimeList.

La apariencia ofrece tema OLED (predeterminado), Grafito y seguimiento del sistema, además de cinco colores de acento. El tema y el acento se guardan en SQLite y se aplican al arrancar.

### Tests

```bash
# Tests del frontend (Vitest)
pnpm test

# Tests del backend en Rust
cd src-tauri && cargo test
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
│   ├── src/player/           # libmpv y shaders Anime4K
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
