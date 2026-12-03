# 🎯 Guía de Optimización Visual

> Documentación de [Kiseki Anime](../README.md). Aquí están las configuraciones recomendadas para exprimir el hardware en **PC** y **Móvil**.

El motor integrado de Kiseki Anime reproduce con **mpv por IPC** y aplica **Anime4K v4.0.1** (incluido, licencia MIT) e interpolación según el perfil. Si quieres exprimir aún más tu hardware en **PC** o **Móvil**, estas son las mejores configuraciones recomendadas:

## 🖥️ En PC (4K + 60fps)

1. **Opción Integrada (recomendada):** **Kiseki 4K** carga el modo A *Fast* de **Anime4K**; **Kiseki Ultra** usa el modo A *HQ* (variantes VL) y añade la interpolación nativa de **mpv** (`tscale=oversample`) para 60 fps. Los shaders viajan con la app y se aplican al abrir una fuente en el reproductor interno.
2. **Alternativa Gratuita a Lossless Scaling:** Si prefieres escalar o aplicar filtros a nivel de ventana en Windows, recomendamos **[Magpie](https://github.com/Blinue/Magpie)** (100% gratuito y open-source, compatible con Anime4K, FSR y NIS). Activa **Ventana sin bordes** y elige un **tamaño de ventana** (720p–4K) en Ajustes → Reproducción: mpv abre con `--geometry` para que Magpie escale siempre desde la misma resolución.
3. **Generación de Fotogramas por IA (Gratis):** Si tienes **VapourSynth** y un script de **RIFE** (u otro filtro) para tu GPU, define su ruta en Ajustes → Reproducción y elige el perfil **Experimental (IA)**. Kiseki lo aplica con `--vf=vapoursynth` al abrir una fuente; no incluye modelos ni binarios de VapourSynth.
4. **Opción Comercial (Máxima Fluidez):** Kiseki soporta modo ventana sin bordes totalmente compatible con **Lossless Scaling** (Steam) para utilizar generación de fotogramas *LSFG* si ya dispones de la herramienta.

## 📱 En Móvil (Android / iOS)

El lanzador de reproductor externo en móvil (Intents/URL Schemes) todavía está en el roadmap. Mientras tanto, para lograr 60fps reales y escalado avanzado en teléfono puedes abrir tus fuentes directamente en:

* **[SVPlayer](https://www.svp-team.com/):** La mejor opción para interpolación de fotogramas (60fps/120fps) en tiempo real en dispositivos móviles.
* **[mpv-android](https://github.com/mpv-android/mpv-android):** Gratuito, open-source y compatible con shaders GLSL de Anime4K en móviles de gama media-alta.
