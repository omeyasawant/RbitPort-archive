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
- Vice-Tay's CPU texture detiler now uses runtime-detected AVX2/SSE2 micro-tile
  transposes and a small persistent worker pool for large copies. The portable
  path remains available on other CPUs. This targets CPU time spent converting
  streamed textures; it has not been measured in a live game run.
- AnyXboxX's mouse-as-gamepad support is integrated into the fallback input:
  click the game window to capture, move the camera with the mouse, use the
  right button to aim and the left button to fire; F9 releases capture. Space
  and Left Shift provide accelerator and brake/reverse on the keyboard.
- The launcher's default `AnyXboxShared` profile sets the AnyXbox base variables
  that RbitPort implements. Choose `-Profile RbitPort` to retain RbitPort's
  former defaults. RbitPort now honors AnyXbox's
  `VICTORY_PIPELINE_WORKERS` override; the shared profile uses three pipeline
  workers while the existing default is retained for other profiles.
- The shared profile also reserves its configured VRAM budgets for translated
  title buffers and windows, and runs descriptor synchronization beside
  submission preparation. The latter is RbitPort's targeted response to
  earlier traces where CPU descriptor work dominated frame time. Treat both as
  test candidates until a repeatable RbitPort gameplay comparison confirms a
  gain on this machine.
- A default-on click-through performance overlay reports per-logical-core CPU
  load, overall CPU/GPU load, process and system RAM, VRAM use/budget, FPS,
  frame time, draws, a rolling 30-second FPS range/average, pipeline workers,
  and queued pipelines. Press F10 with the game focused to hide/show it;
  `VICTORY_OVERLAY=0` disables it. RbitPort-specific pool slots are marked
  unavailable when that pool does not exist in this implementation.
- The NVIDIA Wave32 and heap-scan experiments remain opt-in. Earlier local
  measurements did not establish a repeatable FPS gain, so neither is a default
  recommendation.
- Hyphenn's latest ray-tracing structure builder was reviewed but not ported:
  its report shows ray-traced shadows working at roughly 0.2–3 FPS, with
  unresolved stability problems. That is not a suitable default for RbitPort's
  performance goal.

## Automated verification

After the Hyphenn fixes and the AnyXbox pipeline worker override, this command
completed successfully on 2026-11-27 with the pinned DXIL validator:

```powershell
cargo test --workspace --locked -- --test-threads=1
```

The workspace run passed 242 tests, ignored four, and passed all 9 xtask tests.
The pinned release build also completed. Windows' automatically selected SDK
DXIL validator crashed one shader test; setting `VICTORY_DXIL` to the pinned
local validator made it pass. These checks do not verify a fresh game launch
or guarantee correct rendering on a particular GPU.

## RbitPort launch options

The release CLI accepts the AnyXbox-style game-directory flags:

```powershell
.\target\release\victory.exe run --game-dir "X:\GAMES\GTA6" --profile windows-nvidia --frametime-dump --warm --precompile --batch-card-rehash --quality --auto-a
```

`windows-nvidia` applies the Windows/NVIDIA settings RbitPort currently
implements, plus parallel descriptor sync and the metrics overlay. `--warm`
translates shader containers found in top-level `.rpf` archives. `--precompile`
translates containers found in `shaders.rpf`, the game executable and the two
shader DLLs into RbitPort's shader cache; it does not prebuild game-specific
host pipelines. `--frametime-dump` writes one row per second to
`%LOCALAPPDATA%\victory\cache\frametime.csv` (or the configured cache folder).
`--quality` uses fresher buffer/window copies and trades frame rate for visual
quality. `--auto-a` holds virtual controller A for up to 150 seconds.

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

No controlled RbitPort gameplay comparison was performed for the 2026-11-27 update. The local
candidate guest executable is unsigned and its provenance could not be
established, so it was not run through the emulator. Raw diagnostic logs are
kept out of the public snapshot because they contain an Xbox user identifier;
this file records the aggregate findings instead.
