# plaeyr-vlc · Plæyr × libVLC (escritorio)
libVLC decodifica cualquier formato, archivo o stream (rtsp, http, hls…) y entrega cada cuadro en el búfer de video del núcleo Rust de Plæyr (`../src/lib.rs`, el mismo código del WASM). Plæyr dibuja cada píxel del viewport.

Requisitos: VLC 3.x instalado (libvlc), Rust estable.

    cargo run --release -- ../sample.mp4
    cargo run --release -- https://huggingface.co/CommandPrompt/motion-pictures-17.llm/resolve/main/film17.mp4 flat

Teclas: Espacio pausa · M cambia 3D/plano · Esc salir. libVLC es LGPL-2.1 y se enlaza dinámicamente; plaeyr-vlc es Apache-2.0.

Estado: el código tipa con rustc 1.100.1 contra el núcleo real (medido, con minifb simulado). No compilado ni ejecutado con libVLC: el entorno donde se escribió no tiene enlazador C, libVLC ni pantalla.
