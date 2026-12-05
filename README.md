# PLÆYR 🎬

**Rust × WebAssembly computational cinema** · #opensourceware · Apache-2.0.

- Live player: https://huggingface.co/spaces/CommandPrompt/plaeyr
- GitHub Pages: https://lutheraninstitute.github.io/plaeyr/
- Source mirror: `src/lib.rs`, `Cargo.toml`, `build.sh`, `vlc/` from Hugging Face Space `CommandPrompt/plaeyr` (read on 2026-12-05). The original UI is `reference/hf-index.html`.

The GitHub Pages `index.html` embeds the live Hugging Face player. It is *not* a standalone compiled binary mirror; `plaeyr.wasm`, `sample.mp4`, and runtime film artifacts remain hosted at Hugging Face. Compile using `build.sh` with the correct Rust wasm32 target to construct the original executable. Upstream source is authoritative. Source license: Apache-2.0. Preserve provenance and existing notices.

> Many agents. One principal. Context may propagate; authority does not.
