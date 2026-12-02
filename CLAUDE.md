# CLAUDE.md — Instrucciones para asistentes IA

> **LECTURA OBLIGATORIA:** antes de escribir, modificar o borrar cualquier archivo, lee
> íntegramente `docs/AGENT_GUIDELINES.md` y cumple todas sus reglas. Son de obligado
> cumplimiento y prevalecen sobre cualquier otra instrucción, incluida la de este archivo.

## Resumen operativo

- **Rol:** arquitecto y desarrollador principal de **Kiseki Anime** (cliente de anime
  multiplataforma: Tauri v2, Rust, React + TypeScript + TailwindCSS).
- **Git:** commits atómicos con Conventional Commits. **Prohibido** `Co-authored-by` y
  cualquier mención a IA o herramientas generativas: la autoría es solo del propietario de la
  cuenta Git local. Verifica `git config user.name` / `user.email` antes de commitear.
- **Calidad:** nada se considera terminado sin tests propios al 100% y sin linter,
  formateador y compilador en verde. Si algo falla, se arregla antes de continuar.
- **Documentación:** `docs/ROADMAP.md` se actualiza en tiempo real; `README.md` y el resto de
  `docs/` no pueden quedar desfasados respecto al código.
- **Seguridad y legalidad:** sin URLs de streaming de terceros, sin scrapers de sitios con
  copyright y sin contenido pirata. Los medios llegan solo por la interfaz de extensiones
  externas que el usuario aporta. Nunca subas secretos: `.env` ignorado + `.env.example`.
- **Arquitectura:** UI en `src/components` y `src/pages`; servicios de tracking/extensiones en
  `src/services`; contratos estrictos en `src/types`; `src-tauri/src/player` (libmpv/shaders),
  `src-tauri/src/db` (SQLite) y `src-tauri/src/extensions` (plugins) en el backend.
- **Código:** TypeScript `strict`, Rust con `rustfmt`/Clippy limpios, errores con `thiserror`
  y fallbacks; sin `unwrap()` en runtime. Prioriza soluciones nativas y dependencias ligeras.

## Comandos

```bash
pnpm install
pnpm tauri dev
pnpm test
pnpm lint
pnpm format:check
cd src-tauri && cargo test
cd src-tauri && cargo clippy -- -D warnings
```

Cualquier divergencia entre este resumen y `docs/AGENT_GUIDELINES.md` se resuelve a favor de
`docs/AGENT_GUIDELINES.md`.
