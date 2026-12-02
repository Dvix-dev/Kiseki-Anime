# 🎯 Guía de Optimización Visual

> Documentación de [Kiseki Anime](../README.md). Aquí están las configuraciones recomendadas para exprimir el hardware en **PC** y **Móvil**.

Kiseki Anime incluye mejoras visuales integradas de serie, pero si quieres exprimir aún más tu hardware en **PC** o **Móvil**, estas son las mejores configuraciones recomendadas:

## 🖥️ En PC (4K + 60fps)

1. **Opción Integrada y Gratuita (Recomendada):** Activa el perfil **Kiseki Ultra** en los ajustes del reproductor. Combina shaders de **Anime4K** (escalado limpio diseñado específicamente para trazos de animación) con la interpolación nativa de **MPV** (`tscale=oversample`).
2. **Alternativa Gratuita a Lossless Scaling:** Si prefieres escalar o aplicar filtros a nivel de ventana en Windows, recomendamos **[Magpie](https://github.com/Blinue/Magpie)** (100% gratuito y open-source, compatible con Anime4K, FSR y NIS).
3. **Generación de Fotogramas por IA (Gratis):** Para gráficas modernas (RTX / RX), puedes habilitar el modo experimental con **VapourSynth + RIFE** directamente desde los ajustes avanzados de MPV.
4. **Opción Comercial (Máxima Fluidez):** Kiseki soporta modo ventana sin bordes totalmente compatible con **Lossless Scaling** (Steam) para utilizar generación de fotogramas *LSFG* si ya dispones de la herramienta.

## 📱 En Móvil (Android / iOS)

Para lograr 60fps reales y escalado avanzado en teléfono, activa la opción **"Usar reproductor externo"** en los ajustes de Kiseki y selecciona:

* **[SVPlayer](https://www.svp-team.com/):** La mejor opción para interpolación de fotogramas (60fps/120fps) en tiempo real en dispositivos móviles.
* **[mpv-android](https://github.com/mpv-android/mpv-android):** Gratuito, open-source y compatible con shaders GLSL de Anime4K en móviles de gama media-alta.
