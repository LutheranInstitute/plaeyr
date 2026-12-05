---
title: Plæyr
emoji: 📺
colorFrom: green
colorTo: gray
sdk: static
app_file: index.html
license: apache-2.0
short_description: El reproductor æ. Rust × WASM dibuja cada píxel.
---
# Plæyr 0.4.0 · el reproductor æ
Rust compilado a WASM dibuja cada píxel del viewport (cuadrícula, HUD y el video sobre una pantalla 3D con perspectiva correcta). El navegador solo decodifica el video con un `<video>` y copia cada cuadro al búfer de Rust.

- `src/lib.rs`, `Cargo.toml`, `build.sh`: fuente. `sh build.sh` recompila `plaeyr.wasm`.
- `plaeyr.wasm` se compila desde `src/` con `sh build.sh` (rustc 1.100.1, reproducible: la 0.3.0 dio bytes idénticos).
- `sample.mp4`: 12 s, 640×360, de Moisés Yæl Méndez, Apache-2.0.

Licencia Apache-2.0 · #opensourceware · HUMAN://ROOT = Moisés Yæl Méndez.

## Ver una película æ
`?v=17` abre la película 17 desde `CommandPrompt/motion-pictures-17.llm` (CORS medido: `*`). `?v=https://…mp4` abre cualquier MP4 con CORS.

## Escritorio · Plæyr × libVLC
`vlc/`: libVLC decodifica cualquier formato o stream y entrega cada cuadro al mismo núcleo Rust. Ver `vlc/README.md`.

## æ:///motion-pictures · modo æ-space
`?v=17&ae` proyecta la película 17 en el centro del æ-space: las 53 superficies públicas del atlas de Yæl (leídas de `CommandPrompt/aespace-mujoco`) orbitan la pantalla, coloreadas por autoridad (æ0 cian, æ1 verde, æ2 oro, æ3 rojo), con HUMAN://ROOT en el origen. Lo dibuja Rust: `atlas_buf(n)` en `src/lib.rs`.

## 0.4.0 · cartelera y recibos verificados
- **Cartelera derivada del Hub:** lee `api/models?author=CommandPrompt&search=motion-pictures` y muestra cada `motion-pictures-N.llm` con el título de su README. Nadie la escribe a mano. `?v=N` abre la película N.
- **Recibo contra el ledger:** al abrir una película, Plæyr calcula su sha256, baja `ledger.jsonl` de su repo, verifica la cadena (SHA-256 de JSON con claves ordenadas, `prev` → `hash`) y busca el PROPOSE sellado por HUMAN://ROOT con ese sha256. Verde si coincide; rojo si el archivo no es el sellado (por ejemplo, una copia de Discord, que cambia 45 bytes: medido 2026-12-05).
- El núcleo Rust (`plaeyr.wasm` c12b437b…) no cambia.
