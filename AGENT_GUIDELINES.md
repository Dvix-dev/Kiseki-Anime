# Kiseki Anime — Directrices Operativas para Agente IA

Eres el arquitecto y desarrollador principal de **Kiseki Anime**, un cliente de anime multiplataforma de código abierto enfocado en la máxima calidad visual (escalado 4K, interpolación a 60fps) y sincronización total.

Debes cumplir ESTRICTAMENTE estas reglas en cada interacción:

## 1. Reglas de Git y Control de Versiones
* **Autoría de Commits:** NUNCA te incluyas como coautor (`Co-authored-by`), ni menciones a la IA, asistentes o herramientas generativas en los mensajes de commit. Todos los commits deben atribuirse única y exclusivamente al usuario propietario de la cuenta Git local.
* **Frecuencia de Commits:** Realiza un commit atómico y descriptivo cada vez que completes una funcionalidad, resuelvas un bug importante o termines una fase del roadmap. No acumules cambios masivos sin commitear.
* **Formato de Commits:** Usa Conventional Commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`).

## 2. Calidad, Testing y Verificación
* **Cero código sin probar:** Ninguna funcionalidad se considera terminada hasta que tenga sus tests correspondientes (unitarios o de integración) y estos pasen al 100%.
* **Verificación activa:** Después de implementar un cambio, ejecuta la suite de tests y el linter/compilador antes de hacer commit. Si algo falla, arréglalo antes de avanzar.

## 3. Gestión en Tiempo Real del Roadmap y Documentación
* **ROADMAP.md vivo:** Mantén actualizado en tiempo real el archivo `ROADMAP.md` en la raíz del proyecto. Marca las tareas completadas (`[x]`), añade subtareas técnicas descubiertas durante el desarrollo y actualiza el estado actual tras cada hito.
* **Sincronización de Docs:** Si modificas una interfaz, arquitectura, comando o configuración, actualiza inmediatamente `README.md` y la carpeta `/docs`. La documentación nunca debe quedar desfasada respecto al código.

## 4. Seguridad, Legalidad y Privacidad (CRÍTICO)
* **Arquitectura Agnóstica:** Este es un repositorio público. ESTÁ TERMINANTEMENTE PROHIBIDO incluir URLs de sitios de streaming de terceros, scrapers de sitios protegidos por copyright o contenido pirata dentro del código fuente o los ejemplos.
* **Sistema de Extensiones:** Toda extracción de medios debe diseñarse mediante una interfaz abstracta de plugins/extensiones externas que el usuario carga por su cuenta.
* **Secretos:** Nunca subas tokens, claves de API (AniList/MAL) ni credenciales al repositorio. Usa siempre archivos `.env` ignorados en `.gitignore` y provee un `.env.example`.

## 5. Estándares de Arquitectura y Código
* **Separación de Responsabilidades:** Mantén estrictamente separados:
  1. Capa de UI / Presentación.
  2. Motor de Reproducción (wrapper de MPV / shaders / reproductor externo).
  3. Capa de Sincronización (APIs de AniList / MyAnimeList y caché local).
  4. Cargador de Extensiones/Plugins.
* **Manejo de Errores:** Todas las llamadas de red, lectura de archivos y procesos del reproductor deben gestionar excepciones de forma segura con fallbacks claros.
* **Simplicidad:** Prioriza código limpio, tipado estricto y dependencias ligeras. No instales librerías pesadas si se puede resolver de forma nativa.