# Extensiones de fuentes

Kiseki Anime no incluye, aloja ni enlaza contenido: el núcleo solo conoce
manifiestos y delega la resolución de medios en extensiones que el usuario
instala por su cuenta. Este documento describe el formato del manifiesto y el
protocolo que debe implementar una extensión para ser compatible.

## Manifiesto

El manifiesto es un JSON con nombres en `camelCase`. Se puede instalar desde una
ruta local o desde una URL que lo sirva con `Content-Type: application/json`.

```json
{
  "id": "mi-extension",
  "name": "Mi Extensión",
  "version": "1.0.0",
  "description": "Fuente de ejemplo",
  "baseUrl": "https://extension.example.com/api",
  "languages": ["es", "en"],
  "capabilities": ["search", "anime-info", "episodes", "stream-sources"]
}
```

| Campo | Obligatorio | Descripción |
| --- | --- | --- |
| `id` | Sí | Slug en minúsculas separado por guiones (`mi-extension`). |
| `name` | Sí | Nombre visible; no puede estar vacío. |
| `version` | Sí | Versión semántica (`1.0.0`). |
| `baseUrl` | Sí | Origen HTTP(S) que atiende el protocolo. |
| `languages` | No | Idiomas soportados (ISO 639-1). |
| `capabilities` | Sí | Al menos una de `search`, `anime-info`, `episodes`, `stream-sources`. |

El cargador rechaza manifiestos con un `id` inválido, sin nombre, sin
capacidades o con una `baseUrl` que no sea `http(s)`, y limita el archivo a
256 KiB. La instalación se guarda completa en SQLite, de modo que la extensión
se puede reconstruir sin volver a descargar el manifiesto.

## Protocolo

Cada operación es un `POST` a `baseUrl` con este cuerpo:

```json
{ "method": "search", "params": { "query": "frieren", "language": "es" } }
```

La respuesta debe ser `200 OK` con un objeto que contenga `result` o `error`:

```json
{ "result": [ { "id": "21", "title": "Frieren", "year": 2023, "coverUrl": null } ] }
```

```json
{ "error": "sin resultados" }
```

Cualquier estado HTTP distinto de `2xx`, un JSON inválido o una respuesta sin
`result` ni `error` se reporta como error de la extensión.

### Métodos

| Método | `params` | `result` |
| --- | --- | --- |
| `search` | `{ query, language }` | `SearchResultItem[]` |
| `getAnimeInfo` | `{ animeId, language }` | `AnimeInfo` |
| `getEpisodes` | `{ animeId, language }` | `EpisodeSummary[]` |
| `getStreamSources` | `{ animeId, episode, audioLanguage, subtitleLanguages }` | `StreamSource[]` |

Los tipos de cada respuesta están definidos en `src-tauri/src/extensions/mod.rs`
y usan `camelCase` en JSON:

- `SearchResultItem`: `id`, `title`, `year?`, `coverUrl?`.
- `AnimeInfo`: `id`, `title`, `synopsis?`, `episodeCount?`, `languages`.
- `EpisodeSummary`: `id`, `number`, `title?`, `audioLanguages`, `subtitles`.
- `SubtitleTrack`: `url`, `language`, `format` (`ass` o `srt`).
- `StreamSource`: `url`, `quality`, `language`, `subtitles`.

## Proveedor de pruebas

`src-tauri/src/extensions/mock.rs` incluye `MockProvider`, una implementación en
memoria del contrato con un único título: *Big Buck Bunny* (Blender Foundation),
con su vídeo libre de derechos. Permite probar búsqueda, ficha, episodios y
fuentes sin instalar ninguna extensión externa ni depender de la red.

## Probar el flujo completo

`examples/mock-extension` incluye un manifiesto y un servidor mínimo que
implementan este protocolo con *Big Buck Bunny*:

```bash
node examples/mock-extension/server.mjs
```

Después, en la app, instala `http://127.0.0.1:8787/manifest.json` desde el
gestor de extensiones, activa la extensión y configura la ruta de un
reproductor externo (por ejemplo, `mpv`). El explorador de extensiones ya puede
buscar, listar el episodio y abrir la fuente.

El servidor solo usa el vídeo libre de derechos de Blender Foundation y no
depende de ninguna extensión ni servicio de terceros.

## Responsabilidad legal

La extensión es responsable del origen de sus datos y de las URLs que devuelva.
El repositorio de Kiseki Anime no incluye ninguna extensión con contenido y no
debe aceptar contribuciones con enlaces a sitios de streaming de terceros.
