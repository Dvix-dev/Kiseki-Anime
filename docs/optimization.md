# 🎯 Guía de Optimización Visual

> Documentación de [Kiseki Anime](../README.md). Aquí están las configuraciones recomendadas para exprimir el hardware en **PC** y **Móvil**.

El motor integrado de Kiseki Anime reproduce con **mpv por IPC** y aplica **Anime4K v4.0.1** (incluido, licencia MIT) e interpolación según el perfil. Si quieres exprimir aún más tu hardware en **PC** o **Móvil**, estas son las mejores configuraciones recomendadas:

## 🖥️ En PC (4K + 60fps)

1. **Opción Integrada (recomendada):** **Kiseki 4K** carga el modo A *Fast* de **Anime4K**; **Kiseki Ultra** usa el modo A *HQ* (variantes VL) y añade la interpolación nativa de **mpv** (`tscale=oversample`) para 60 fps. Los shaders viajan con la app y se aplican al abrir una fuente en el reproductor interno.
2. **Alternativa Gratuita a Lossless Scaling:** Si prefieres escalar o aplicar filtros a nivel de ventana en Windows, recomendamos **[Magpie](https://github.com/Blinue/Magpie)** (100% gratuito y open-source, compatible con Anime4K, FSR y NIS). Activa **Ventana sin bordes** y elige un **tamaño de ventana** (720p–4K) en Ajustes → Reproducción: mpv abre con `--geometry` para que Magpie escale siempre desde la misma resolución.
3. **Generación de Fotogramas por IA (Gratis):** Si tienes **VapourSynth** y un script de **RIFE** (u otro filtro) para tu GPU, define su ruta en Ajustes → Reproducción y elige el perfil **Experimental (IA)**. Kiseki lo aplica con `--vf=vapoursynth=file=…` al abrir una fuente; no incluye modelos ni binarios de VapourSynth. Si VapourSynth no está instalado, mpv no puede cargar el filtro y ese perfil no reproduce: usa Estándar o Kiseki 4K/Ultra mientras tanto.
4. **Opción Comercial (Máxima Fluidez):** Kiseki soporta modo ventana sin bordes totalmente compatible con **Lossless Scaling** (Steam) para utilizar generación de fotogramas *LSFG* si ya dispones de la herramienta.

## 📊 Rendimiento medido en escritorio

Medición del build 1.0.0 en Windows 11 con el ejecutable de release, ventana de 1280×800 y sin reproducción. Se suma el proceso de Rust y todos los procesos de WebView2 que lanza la app:

| Métrica | Valor |
| --- | --- |
| Ventana creada al arrancar | 0,06–0,11 s (arranque en caliente) |
| Proceso Rust (motor, SQLite, IPC) | 9 MB privados · 59 MB working set |
| WebView2 (6 procesos) | ~225 MB privados |
| Total en reposo | ~234 MB privados · ~425 MB working set |

El coste dominante es el WebView2 del sistema, no el backend: el motor se mantiene en 9 MB y el arranque solo lee tema y orientación de SQLite; el catálogo y las portadas llegan después. El working set cuenta las páginas compartidas una vez por proceso, así que la cifra privada es la comparable entre aplicaciones.

## 📱 En Móvil (Android / iOS)

El lanzador de reproductor externo en móvil (Intents/URL Schemes) todavía está en el roadmap. Mientras tanto, para lograr 60fps reales y escalado avanzado en teléfono puedes abrir tus fuentes directamente en:

* **[SVPlayer](https://www.svp-team.com/):** La mejor opción para interpolación de fotogramas (60fps/120fps) en tiempo real en dispositivos móviles.
* **[mpv-android](https://github.com/mpv-android/mpv-android):** Gratuito, open-source y compatible con shaders GLSL de Anime4K en móviles de gama media-alta.
