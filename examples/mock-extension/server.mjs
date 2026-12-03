// Servidor mínimo de ejemplo para probar el flujo completo de extensiones.
//
// Implementa el protocolo de docs/extensions.md con un único título libre de
// derechos: Big Buck Bunny (Blender Foundation). No incluye ni enlaza contenido
// de terceros. Uso:
//
//   node examples/mock-extension/server.mjs
//
// Después, instala `http://127.0.0.1:8787/manifest.json` desde la app.

import { readFileSync } from "node:fs";
import { createServer } from "node:http";

const requestedPort = Number(process.env.PORT);
const PORT = Number.isInteger(requestedPort) && requestedPort > 0 ? requestedPort : 8787;
const VIDEO_URL =
  "https://test-videos.co.uk/vids/bigbuckbunny/mp4/h264/360/Big_Buck_Bunny_360_10s_1MB.mp4";
const manifest = JSON.parse(readFileSync(new URL("./manifest.json", import.meta.url), "utf8"));

const ANIME = {
  id: "big-buck-bunny",
  title: "Big Buck Bunny",
  synopsis: "Un conejo bonachón se enfrenta a tres roedores que abusan de los demás animales.",
  episodeCount: 1,
  languages: ["en"],
};

const EPISODE = {
  id: "big-buck-bunny-1",
  number: 1,
  title: "Big Buck Bunny",
  audioLanguages: ["en"],
  subtitles: [],
};

function send(response, status, payload) {
  const body = JSON.stringify(payload);
  response.writeHead(status, {
    "Content-Type": "application/json",
    "Content-Length": Buffer.byteLength(body),
  });
  response.end(body);
}

function requireAnime(params) {
  if (!params || params.animeId !== ANIME.id) {
    throw new Error(`título desconocido: ${params?.animeId ?? "?"}`);
  }
}

function handleMethod(method, params) {
  switch (method) {
    case "search": {
      const needle = String(params?.query ?? "")
        .trim()
        .toLowerCase();
      const matches = needle === "" || "big buck bunny".includes(needle);

      return matches ? [{ id: ANIME.id, title: ANIME.title, year: 2008 }] : [];
    }
    case "getAnimeInfo":
      requireAnime(params);
      return ANIME;
    case "getEpisodes":
      requireAnime(params);
      return [EPISODE];
    case "getStreamSources":
      requireAnime(params);
      if (params.episode !== 1) {
        throw new Error(`episodio inexistente: ${params.episode}`);
      }
      return [{ url: VIDEO_URL, quality: "320x180", language: "en", subtitles: [] }];
    default:
      throw new Error(`método desconocido: ${method}`);
  }
}

async function readJson(request) {
  let raw = "";

  for await (const chunk of request) {
    raw += chunk;
    if (raw.length > 64 * 1024) {
      throw new Error("cuerpo demasiado grande");
    }
  }

  return raw === "" ? {} : JSON.parse(raw);
}

const server = createServer(async (request, response) => {
  if (request.method === "GET" && request.url === "/manifest.json") {
    send(response, 200, manifest);
    return;
  }

  if (request.method === "POST" && request.url === "/") {
    try {
      const { method, params } = await readJson(request);
      send(response, 200, { result: handleMethod(method, params) });
    } catch (error) {
      send(response, 200, { error: error instanceof Error ? error.message : String(error) });
    }
    return;
  }

  send(response, 404, { error: "ruta no encontrada" });
});

server.listen(PORT, "127.0.0.1", () => {
  console.log(`Extensión de ejemplo en http://127.0.0.1:${PORT}/manifest.json`);
});
