# RbitPort integration notes

RbitPort is a local integration of VIctory and selected compatibility fixes from
related projects. It does not include game executables, keys, or proprietary
title assets. See [the source audit](docs/source-arbitrage-2026-11-27.md) for
current upstream heads and merge decisions.

## Integrated changes

- Hyphenn's five GPU safety fixes are included in commit `13e22f7`: descriptor
  slot ownership, aliased texture lifetime during copies, pipeline worker
  recovery after a panic, stale shader-cache staging recovery, and
  split-submission descriptor-table cleanup.
- RbitPort also contains opt-in shader and GPU diagnostics, including BVH
  builder checks and ray-dispatch counters. These help locate missing work but
  do not themselves improve frame rate or prove that ray tracing is correct.
- A texture-queue fix from Vice-Tay clears a stale card-space hold whenever
  the same texture write is rescheduled for a retry. This keeps retry deadlines
  intact after card memory becomes available and avoids repeatedly promoting
  textures that already have their own backoff. A regression test covers the
  unmapped, partial-upload, and recheck paths.
- AnyXboxX's mouse-as-gamepad support is integrated into the fallback input:
  click the game window to capture, move the camera with the mouse, use the
  right button to aim and the left button to fire; F9 releases capture. Space
  and Left Shift provide accelerator and brake/reverse on the keyboard.
- The opt-in `AnyXboxShared` launcher profile sets only AnyXbox base variables
  that RbitPort implements. It does not apply AnyXbox's measured worker-pool
  sizes, because RbitPort uses a different GPU submission path.
- The NVIDIA Wave32 and heap-scan experiments remain opt-in. Earlier local
  measurements did not establish a repeatable FPS gain, so neither is a default
  recommendation.

## Automated verification

After the Hyphenn fixes and test-module refactor, this command completed
successfully on 2026-11-27:

```powershell
cargo test --workspace --locked -- --test-threads=1
```

The repository's source-size policy also passes. These results verify the
workspace tests; they do not verify a fresh game launch or guarantee correct
rendering on a particular GPU.

## Historical runtime observations

These observations are from separate runs on 2026-11-26 and are not a controlled
benchmark:

- A Victory run ended after a D3D12 invalid-call/device-removal error before a
  sustained world scene. Hyphenn reached the Americas scene, where measured
  frames were around 0.7?1.9 FPS in a heavy view.
- An earlier RbitPort run in a first-scene sample measured about 2.8?3.6 FPS
  (278?354 ms/frame). GPU work, copying results back to title memory, heap
  processing, and missing host pipelines all contributed to long frames.
- Enabling the copy-queue path reduced some copy-back time in one sample, but
  total frame time was essentially unchanged. The scene and draw count were not
  identical, so this did not establish a performance win.

No new game launch was performed for the 2026-11-27 source update. The local
candidate guest executable is unsigned and its provenance could not be
established, so it was not run through the emulator. Raw diagnostic logs are
kept out of the public snapshot because they contain an Xbox user identifier;
this file records the aggregate findings instead.
