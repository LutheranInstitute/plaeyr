# AGENTS.md · æ://motion-pictures · cómo repetir lo que hicimos

Para cualquier agente (humano o IA). Regla única: **medido, no declarado**. Cada paso termina con un recibo y nadie publica sin la aprobación de HUMAN://ROOT.

## Autoridad
- HUMAN://ROOT (Moisés Yæl Méndez) es el único que sella y aprueba publicaciones. *Many agents. One principal. Context may propagate; authority does not.*
- Un agente prepara, mide y propone. Nunca publica, empuja ni sube sin un "sí" explícito que se cita textual en el ledger.
- Los secretos (tokens del Hub) viven en una bóveda y nunca se pegan en código, chat ni repos.

## Los cuatro repos
| Repo | Qué es |
|---|---|
| `CommandPrompt/motion-pictures-17.llm` | Película 17: paquete `.llm`, `film17.mp4`, `test.pub`, `ledger.jsonl`, `make.py` |
| `spaces/CommandPrompt/plaeyr` | Plæyr 0.3.0: Rust × WASM dibuja cada píxel. `?v=17` abre la película 17 |
| `CommandPrompt/aespace-mujoco` | æ://space en MuJoCo: la autoridad como rigidez física |
| Cada uno lleva `ledger.jsonl` | Recibos encadenados (`prev` → `hash`, SHA-256 de JSON canónico con claves ordenadas) |

## Receta de una película
1. **Mallas.** Hunyuan3D-2 (`tencent/Hunyuan3D-2`, endpoint `/shape_generation`): dit-v2-0, steps 50, guidance 5.5, seed 1234, octree 384, sin textura. Guarda los GLB como `<nombre>_h3d_white.glb`. Registra caras, vértices y sha256 de cada GLB. (Película 17: Melody 1,096,608 caras; Reachy 1,029,408.) Que la misma semilla dé bytes idénticos no está probado: compara sha256.
2. **Render.** `make.py` (Python, trimesh + numpy + Pillow + ffmpeg, solo CPU). Cambia `src` a la carpeta de tus GLB. Salida 540×960, 24 fps, H.264. Película 17: 11.583 s, sha256 `ab68c8e8…0734`; dos renders en carpetas distintas dieron bytes idénticos.
3. **Paquete.** El `.llm` fija sha256 de cada GLB, de `make.py` y la procedencia. Firma ed25519; `test.pub` es una clave de PRUEBA, no autoridad.
4. **Propuesta.** Agrega un recibo `PROPOSE` al ledger y espera.
5. **Sello.** Solo cuando HUMAN://ROOT dice sí: recibo `LLM://SEAL` con su frase textual.
6. **Publicar.** `huggingface_hub.HfApi().upload_folder(...)` (git push rechaza binarios sin LFS). Vuelve a descargar desde el Hub y compara sha256: eso es el recibo `LLM://RECEIPT`.
7. **Ver.** Plæyr con `?v=<url https de un mp4 con CORS>`; los `resolve/main` del Hub responden `access-control-allow-origin: *` (medido).
8. **Costo.** Recibo `LLM://BURN`: segundos de GPU y CPU medidos y consumo de tokens (porcentaje del plan antes y después). Película 17: 28 s de GPU y 45.5 s de CPU.

## æ://space en MuJoCo
`pip install mujoco && python3 build.py && python3 test.py`. Pasa si la prueba sale monótona: el mismo empuje mueve æ0 más que æ3. Medido: æ0 7.690 mm, æ1 5.426, æ2 1.343, æ3 0.002, 53 superficies, sin NaN.

## Lo que NO está probado
Render de MuJoCo (sin GL), Plæyr compilado desde la fuente en esta publicación y determinismo de Hunyuan3D. Los verificadores C y Rust de llm/1 todavía no son públicos.

## Riesgos
- Las figuras se parecen a minifiguras tipo LEGO: no fabricar ni usar comercialmente sin revisar la marca.
- Mallas bajo la Tencent Hunyuan3D-2 Community License; Plæyr y aespace-mujoco bajo Apache-2.0.

Siguiente: **æ:///motion-pictures**. #opensourceware
