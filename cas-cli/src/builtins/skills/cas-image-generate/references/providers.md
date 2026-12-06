# Provider reference and boundaries

Research basis: a provider survey compiled 2026-08-29. Verify live provider
documentation before adding an integration; model names, limits, and pricing
change without notice.

## Wired: Google Nano Banana

The helper wires only Google AI Studio's Gemini image endpoint, with the key
read from `GEMINI_API_KEY`. Nano Banana does not expose a
first-class transparent-background flag; request isolation positively and
verify alpha after decoding. All generated images carry Google's SynthID
watermark. Imagen is retired as of 2026-08-17 and is not a valid fallback.

## Explicitly unwired providers

| Provider | Key it would use | Strength | Why unwired |
|---|---|---|---|
| Recraft V4 / V4.1 | `RECRAFT_API_TOKEN` | production SVG/vector, saved styles, vectorization | no new paid services in scope |
| OpenAI `gpt-image-2` | `OPENAI_API_KEY` | transparency, OG sizes | needs organization verification; no new paid services |
| Ideogram 3.0 | `IDEOGRAM_API_KEY` | exact typography in logos | no new paid services |
| Black Forest Labs FLUX.2 | `BFL_API_KEY` | hex-color control, multi-reference edits | async polling API; no new paid services |
| FLUX.2 klein (local weights) | none | free local path | needs ~13GB VRAM and local setup |

Midjourney has no official public API and Stability has pivoted away from a
competitive image API; neither is a valid integration target.
