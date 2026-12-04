# Roadmap — Kiseki Anime

> **Estado actual:** Fase 3 completada · Fase 4 — Experiencia Móvil (en curso) · Fase 5 en curso.
> **Leyenda:** `[ ]` Pendiente · `[~]` En progreso · `[x]` Completado

---

## Fase 0: Cimientos y Arquitectura Base
Objetivo: Dejar el repositorio blindado, testeable y listo para escalar en PC y móvil.

- [x] Inicializar proyecto base con **Tauri v2** (Backend en Rust + Frontend en React/TypeScript + TailwindCSS).
- [x] Configurar entorno de desarrollo: linter (ESLint / Clippy), formateador (Prettier / rustfmt) y `.gitignore`.
- [x] Configurar suite de testing automatizado (Vitest para frontend + `cargo test` para Rust).
- [x] Crear base de datos local **SQLite** para caché de metadatos, progreso offline y ajustes de usuario.
- [x] Configurar CI básico en GitHub Actions (ejecución automática de tests y compilación en cada push).

---

## Fase 1: Tracking, Catálogo y Sincronización Total
Objetivo: No perder nunca la cuenta de qué ves ni en qué segundo te quedaste.

- [x] Implementar autenticación OAuth2 con **AniList** (API principal por velocidad y flexibilidad).
  - [x] Flujo Authorization Code + PKCE con callback en loopback y token guardado en SQLite.
  - [x] Client ID y Client Secret configurables desde Ajustes (con `.env` como respaldo); el secreto no sale del backend ni entra en las copias.
  - [x] Cliente GraphQL del backend con `Viewer` y renovación automática de la sesión.
- [x] Implementar soporte secundario de sincronización con **MyAnimeList (MAL)**.
  - [x] Flujo OAuth2 con PKCE en modo `plain` y autenticación HTTP Basic en el canje y la renovación del token.
  - [x] Cliente REST de la API v2: cuenta (`/users/@me`), biblioteca y `my_list_status`.
  - [x] Envío del progreso con la misma cola offline y sus reintentos automáticos.
  - [x] Importación con conciliación por `updated_at` (fechas ISO-8601) y herencia de la nota cuando el progreso local manda.
  - [x] Mostrar MyAnimeList en la interfaz: tarjeta de conexión genérica por proveedor, sincronización e importación de la biblioteca.
  - [x] Credenciales de MyAnimeList configurables desde Ajustes, con `.env` como respaldo.
- [x] Crear capa de sincronización bidireccional (estado del anime, episodio actual, puntuación y timestamp local).
  - [x] Envío del progreso local a AniList con `SaveMediaListEntry` y traducción de estados.
  - [x] Sincronización inversa: importar la biblioteca de AniList respetando los cambios locales pendientes.
  - [x] Conciliar puntuación y timestamp de AniList con el progreso local: gana la copia modificada más recientemente, la remota aporta la nota (`score`) y su `updatedAt` se guarda para futuras comparaciones.
- [x] Implementar modo offline con cola de sincronización automática al recuperar conexión.
  - [x] Cola persistente en SQLite con deduplicación por anime, reintentos y último error.
  - [x] Reintento automático al arrancar, cada cinco minutos y al recuperar conexión.
- [x] Interfaz organizada en páginas independientes (Inicio, Biblioteca, Extensiones y Ajustes) con navegación por hash, barra lateral de iconos, barra inferior y gestos.
- [x] Rediseño visual: sistema común de tarjetas y botones, tarjeta «Seguir viendo» con estadísticas en Inicio, rejilla de portadas compartida y ficha de anime en panel lateral.
- [x] Construir vistas principales de UI:
  - [x] Home: "Seguir viendo" con el progreso local e importación de la biblioteca de AniList.
  - [x] Home: sección "En emisión" con el catálogo público de AniList, ordenado por popularidad.
  - [x] Home: biblioteca personal con filtros por estado.
  - [x] Buscador global con filtros (género, año, formato, estado).
  - [x] Ficha de detalle del anime (sinopsis, lista de episodios, progreso).
  - [x] Marcado manual de episodios desde la ficha, con estado automático y cola de sincronización para los proveedores conectados.
- [x] Tests de integración con mocks de las APIs de AniList y MAL.

---

## Fase 2: Sistema Agnóstico de Extensiones (Blindaje Legal)
Objetivo: Desacoplar al 100% el origen de los vídeos del núcleo de la app.

- [x] Diseñar la interfaz/contrato estándar para plugins de fuentes (`search`, `getAnimeInfo`, `getEpisodes`, `getStreamSources` con soporte multi-idioma/doblaje y subtítulos).
- [x] Implementar cargador dinámico de extensiones externas (importación local o mediante URL de manifiesto).
  - [x] Leer, validar y persistir manifiestos locales o remotos como extensiones instaladas.
  - [x] Cliente HTTP que ejecute el contrato `SourceExtension` de una extensión instalada, con el protocolo documentado en `docs/extensions.md`.
- [x] Crear gestor de extensiones en la UI (instalar, activar/desactivar, actualizar y eliminar).
- [x] Explorador de extensiones: buscar dentro de una extensión activa, elegir episodio y abrir la fuente en el reproductor externo.
- [x] Extensión de ejemplo servida localmente (`examples/mock-extension`) para probar el protocolo sin servicios externos.
- [x] Crear un **Mock Provider** de pruebas (usando vídeos libres de derechos como *Big Buck Bunny*) para validar reproducción y tests sin dependencias externas.

---

## Fase 3: Motor de Reproducción "Next-Level" (PC)
Objetivo: Conseguir 4K reescalado y 60fps reales sin depender de software de pago.

> **Decisión de motor:** la reproducción se hará con **mpv** como proceso controlado por IPC (`--input-ipc-server`), no enlazando `libmpv`. Así funciona en Windows, Linux y macOS sin dependencias nativas de compilación, con los mismos shaders Anime4K y la interpolación de mpv, y permite leer posición y duración para AniSkip y el auto-tracking. `libmpv` queda como alternativa futura si se necesita el vídeo dentro de la ventana.

- [x] Integrar **mpv** como motor de reproducción controlado por IPC.
  - [x] Decisión: `mpv` por IPC en lugar de enlazar `libmpv` (sin dependencias nativas de compilación).
  - [x] Binario `mpv` 0.42 verificado: decodifica sin errores una fuente pública de demostración (`--vo=null --ao=null`), y el motor completo se probó en vivo con la extensión de ejemplo: perfiles 4K/Ultra con Anime4K, salto, pausa, reanudación y ventana sin bordes.
  - [x] Lanzar mpv con `--input-ipc-server`, observar `time-pos`, `duration` y `pause`, y controlarlo desde la barra de reproducción (pausa, salto de ±10 s y detener).
  - [x] Aplicar el perfil de calidad al lanzar: escaladores de alta calidad e interpolación nativa de mpv.
- [x] Implementar selector de perfiles de calidad visual en 1 clic:
  - [x] Selector en la UI con el perfil guardado en SQLite y aplicado al lanzar mpv.
  - [x] **Estándar:** Reproducción nativa ligera.
  - [x] **Kiseki 4K (Anime4K):** Carga automática de shaders GLSL de Anime4K v4.0.1, modo A *Fast*, empaquetados como recursos de Tauri.
  - [x] **Kiseki Ultra (4K + 60fps):** Anime4K v4.0.1 modo A *HQ* (variantes VL) + interpolación nativa de MPV (`interpolation=yes`, `tscale=oversample`).
  - [x] **Experimental (IA):** Aplica un script `.vpy` propio (RIFE u otros) con `--vf=vapoursynth`, configurable en Ajustes y validado antes de usarlo; sin script el perfil usa el escalado nativo.
- [x] Añadir soporte avanzado de reproducción:
  - [x] Selector de pistas de audio (doblaje español, VOSE, original) y subtítulos (ASS/SRT).
    - [x] Preferencias de audio y subtítulos en SQLite, enviadas a la extensión al resolver fuentes.
    - [x] Selección de la pista concreta durante la reproducción: la barra lee las pistas reales de mpv por IPC y cambia audio o subtítulos.
  - [x] Integración con **AniSkip API** para botón de "Saltar Intro / Outro".
    - [x] Cliente del backend con los tiempos de intro/outro y comando al frontend.
    - [x] Botón «Saltar intro/outro» en la barra cuando la reproducción está vinculada a una entrada con ID de MyAnimeList.
    - [x] El `idMal` viaja en el contexto de reproducción y se expone en el estado de la sesión.
  - [x] Auto-tracking: guardar segundo exacto y marcar capítulo como visto al alcanzar el 85%.
    - [x] Umbral de finalización (85%) y guardado del segundo exacto en SQLite.
    - [x] Marcar el episodio y avanzar el progreso desde el motor de reproducción: un vigilante de la sesión guarda el episodio y lo encola al llegar al 85 % cuando la reproducción se ha vinculado explícitamente con una entrada de la biblioteca.
    - [x] Guardar el segundo actual cada cinco segundos, sin tocar la marca de sincronización, y reanudar el episodio vinculado desde esa posición.
- [x] Añadir opción para lanzar reproductor externo o modo ventana sin bordes compatible con **Lossless Scaling** / **Magpie**.
  - [x] Lanzador de reproductor externo con URL, subtítulos, título y segundo de inicio, con la ruta guardada en SQLite.
  - [x] Detección de `mpv`/`mpv.net` en el sistema y selector con opción de reproductor personalizado.
  - [x] Botón de prueba con un vídeo de demostración público accesible, tras corregir la URL de Blender que devolvía 404.
  - [x] Modo ventana sin bordes (`--no-border`), con el ajuste guardado en SQLite y aplicado en la siguiente reproducción.
  - [x] Perfiles de escalado: tamaños de ventana nativo, 720p, 1080p, 1440p y 4K aplicados a mpv con `--geometry`, guardados en SQLite y elegibles junto al modo sin bordes.

---

## Fase 4: Experiencia Móvil (Android / iOS)
Objetivo: Fluidez táctil y delegación limpia a reproductores externos de alto rendimiento.

- [x] Adaptar el diseño de la UI a navegación móvil (barra inferior, gestos táctiles, modo vertical/horizontal).
  - [x] Layout responsive con barra lateral en escritorio, barra inferior en móvil y anclas a las secciones.
  - [x] Preferencia de orientación (automática, vertical u horizontal) guardada en SQLite y aplicada al arrancar si el webview lo permite.
  - [x] Gestos táctiles de navegación: deslizar horizontalmente cambia a la sección anterior o siguiente.
- [ ] Integrar reproductor nativo ligero como opción por defecto en móvil.
- [x] Implementar lanzador de **reproductor externo** (Intents en Android / URL Schemes en iOS) pasando URL del stream, subtítulos y título del capítulo hacia **SVPlayer**, **MPV-Android**, VLC o MX Player.
  - [x] Android: plugin Kotlin `ExternalPlayerPlugin` registrado desde Rust y comando `external_player_play_android`; `ACTION_VIEW` con `video/*`, selector del sistema y extras `title`, `subs`/`subs.enable` y `position` (ms).
  - [x] Los botones de reproducir y de reproductor externo usan el selector nativo cuando la app corre en Android, con la posición de reanudación incluida.
  - [x] El intent está cubierto por tests JVM con Robolectric (`ExternalPlayerIntentTest`): acción, MIME, permiso de lectura, extras y omisión de valores vacíos.
  - [ ] iOS: URL Schemes / `UIDocumentInteractionController`.
  - [ ] Probar el selector en un dispositivo real: no hay ninguno conectado y el intent no se puede ejercitar sin él.
- [~] Implementar captura de retorno desde reproductor externo (actualización automática o diálogo rápido en 1 toque para sincronizar el capítulo visto).
  - [x] Android: el episodio entregado queda pendiente y, al volver del reproductor, un aviso ofrece marcarlo como visto; entra en la misma cola de sincronización que el resto de progreso.
  - [ ] Probar el ciclo completo (selector, reproducción y regreso) en un dispositivo real.
  - [x] Escritorio: el explorador escucha el foco de la ventana de Tauri y reutiliza la misma máquina de estados que el móvil.

---

## Fase 5: Pulido, Rendimiento y Lanzamiento v1.0
Objetivo: Preparar Kiseki Anime para el público general.

- [x] Sistema de temas (Modo Oscuro OLED por defecto + colores de acento personalizables).
- [~] Exportación e importación de copias de seguridad (ajustes, historial local y lista de repos de extensiones).
  - [x] Copia JSON versionada con ajustes, progreso y extensiones (incluido su manifiesto), con importación fusionada y sin tokens.
  - [x] Diálogo nativo del sistema para elegir el archivo de exportación o importación (`tauri-plugin-dialog`).
  - [x] Copia automática diaria en la carpeta de datos, con retención de las 7 últimas y comprobación al arrancar y cada hora.
- [x] Comprobación de actualizaciones al arrancar contra las releases públicas de GitHub (`Dvix-dev/Kiseki-Anime`), desactivable en Ajustes.
  - [x] Aviso con las novedades de cada versión nueva, una sola vez por versión y desactivable por separado.
  - [x] Enlace del aviso a Ajustes con resaltado temporal de la tarjeta de actualizaciones.
- [x] Optimización de consumo de RAM y tiempos de arranque en frío: medidos en el build 1.0.0 (ventana en 0,06–0,11 s, 9 MB privados del motor y ~234 MB del árbol completo con WebView2 en reposo).
- [~] Generar builds e instaladores oficiales (Windows `.exe`/`.msi`, Linux `.AppImage`, macOS `.dmg`, Android `.apk`). Escritorio cerrado en `v1.0.0`; Android sigue pendiente.
  - [x] Instaladores de Windows `.msi` y `.exe` (NSIS) de la release `v1.0.0` recompilados y comprobados en el equipo actual.
  - [x] Workflow `Desktop Bundles` para compilar y adjuntar los instaladores en cada tag `v*` o bajo demanda.
  - [x] Instaladores de Linux (AppImage y DEB) y macOS (DMG) generados en CI y verificados.
  - [x] Android: proyecto generado con `tauri android init` (SDK 34, NDK 27) y APK universal de depuración compilado en CI y en local; queda probarlo en un dispositivo real.
  - [ ] APK/AAB de release firmado y prueba en un dispositivo real.
- [~] Revisión final de documentación, guía de optimización visual (Anime4K / Magpie / Lossless Scaling / SVPlayer) y publicación de la release `v1.0.0`.
  - [x] README y guía de optimización con el estado real: el motor mpv aún no está conectado por IPC y la app compila sin él.
  - [ ] Publicar la release `v1.0.0` en GitHub con el tag `v*`; los instaladores de escritorio ya están compilados y probados en local.

## EXTRAS A FUTURO:
- Añadir Discord Rich Presence