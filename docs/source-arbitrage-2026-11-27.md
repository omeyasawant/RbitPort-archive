# RbitPort source audit — 2026-11-27

This audit compares the current local source heads and records which changes
were ported. A fetched commit is not the same as an integrated or tested fix.
RbitPort contains no game files or title assets.

## Source heads

| Project | Fetched head | Review |
| --- | --- | --- |
| RbitPort | `4f46181` public baseline; branch contains `18478c5`, `abeacc8`, and this integration | Texture retry, mouse input, vehicle trigger keys, AnyXbox settings, and optimized CPU texture conversion are integrated. |
| AnyXboxX | `b62053f` | Mouse aiming and vehicle keys were previously ported. Thirteen of its 26 Windows NVIDIA base variables are recognized by RbitPort and exposed through `AnyXboxShared`. The two water shaders Hyphenn identified as broken under wave-wide lowering are excluded from that profile. |
| Vice-Tay | `41cfc5e` | Texture retry fix `8cbd5cb` and AVX2/SSE2 micro-tile detiler `447dbb1` are ported. Other changes include broad GPU, frame-generation, loader, and platform work that does not transfer as a safe isolated patch. |
| VIctory | `63bcca4` | Recent shader, memory, pipeline, and shadow changes were reviewed. Their code paths have diverged in RbitPort; no small patch was verified as both applicable and safe to transplant in this pass. |
| Hyphenn | `9a9091d` | The five previously recorded GPU safety fixes remain integrated. Its latest ray-structure builder makes traced shadows visible, but its report measures 0.2–3 FPS and notes stability failures, so it was not ported into the performance profile. |

## AnyXbox features and tuning

The tracked launcher defaults to its `AnyXboxShared` profile and sets the 13
AnyXbox base variables that RbitPort actually reads:

`VICTORY_TEXTURE_NO_WAIT`, `VICTORY_RELAY`, `VICTORY_WIDE_BACK`,
`VICTORY_CARD_REHASH_RUNS`, `VICTORY_JOIN_COPIES`,
`VICTORY_INDIRECT_WINDOW`, `VICTORY_D3D12_DRED`,
`VICTORY_WAVE_WIDE_ONLY`, `VICTORY_CARD_BUFFERS_MIN_KB`,
`VICTORY_CARD_BUFFERS_MB`, `VICTORY_CARD_WINDOWS_MB`,
`VICTORY_JOIN_PARTS`, and `VICTORY_PIPELINE_WORKERS`. Pass
`-Profile RbitPort` to retain the former RbitPort defaults.

AnyXbox measured its complete base on an RTX 4070
SUPER and i7-13700KF at 1080p; RbitPort has not been benchmarked with this
subset, and the profile does not change output resolution. The user's 4K
preference is therefore preserved. RbitPort now accepts AnyXbox's pipeline
worker override and its shared profile selects three workers. RbitPort's
submission and landing pools remain distinct and do not consume AnyXbox's
other worker-count variables.

The other 14 Windows base variables have no matching RbitPort implementation
and are not set: `VICTORY_AMBIENT`, `VICTORY_CARD_RESERVE_BUDGETS`,
`VICTORY_CARD_STEPS`, `VICTORY_INDIRECT_BATCH`, `VICTORY_LAND_THREADS`,
`VICTORY_MAP_THREADS`, `VICTORY_PIPELINE_WORKERS`, `VICTORY_RELAY_COPY`,
`VICTORY_SHOW_AFTER`, `VICTORY_THIN`, `VICTORY_THIN_THREADS`,
`VICTORY_TITLE_PRIORITIES`, `VICTORY_UNDER_THREADS`, and
`VICTORY_UPLOAD_AHEAD`. Passing these names through would silently do
nothing, so the profile does not claim to support them.

The profile also narrows `VICTORY_WAVE_WIDE_ONLY` to two shaders. Hyphenn's
latest water tests identify `6f225b641c5b0708` and `5dc3b25986622949` as shaders
that should not be forced through the wave-wide form; leaving them out avoids
the known black/grey water regression present in AnyXbox's copied value.

Other AnyXbox-only work—its GUI launcher, per-core and per-pool overlay,
frametime CSV, NVIDIA Smooth Motion driver-profile integration, and 8/12 GB
quality presets—has not been merged. Those pieces depend on AnyXbox's launcher,
GPU overlay or worker architecture. RbitPort keeps its own diagnostics and
configuration rather than shipping controls that appear to work but have no
effect. Its HLE/runtime and GPU backend already serve the same role as
AnyXbox's corresponding components, so a second parallel runtime is not
integrated.

Mouse input is ported as an additive feature: click inside the game window to
capture, move the camera with the mouse, use right button to aim and left
button to fire, and press F9 to release capture. Space accelerates and Left
Shift brakes/reverses in the keyboard stand-in pad.
`VICTORY_MOUSE` scales camera movement (default `1`; `0` keeps the buttons but
disables mouse movement).

## Vice-Tay texture retry fix

When card memory is full, a texture slot is held until room returns. If the
same write is meanwhile rescheduled because its memory is unmapped, only
partially available, or needs a later content recheck, the old hold must be
removed. Otherwise a later room notification can promote the slot to due and
erase its retry schedule. RbitPort clears the matching hold for all three
reschedule paths; a regression test verifies the retry deadlines survive a
card-room notification.

This change is about texture upload scheduling. It may reduce stale or missing
textures in affected cases; it does not change shader translation, lighting,
ray tracing, or frame-rate defaults. A controlled game comparison is needed to
measure any visual or performance effect.

## Vice-Tay CPU texture detiler

Vice-Tay commit `447dbb1` replaces per-element CPU swizzle work with
micro-tile strip copies, runtime AVX2/SSE2 permutations on x86-64, a portable
fallback, and a persistent pool capped at six total threads for large texture
copies. RbitPort's layout and texture APIs remain in place; their tile and
detile calls now delegate to the new module. The full-allocation input-buffer
contract is retained.

The regression compares optimized and portable tile/detile results for a
large partial-edge texture that crosses the worker-pool threshold. Existing
offset-based cases also cover swizzle modes, mip tails, array slices, depth
slices, and padded rows. This can reduce CPU work while textures stream and
may shorten initial world rendering; a game FPS or image-quality gain has not
been measured.

## Validation limits

The texture-format suite, including optimized-versus-portable parity and the
existing offset-based layout checks, passed. The targeted worker-count test,
full workspace suite (242 passed, 0 failed, 4 ignored), 9 xtask tests, and
release build passed. Windows' automatically selected SDK DXIL validator
crashed `victory-shader::emit::atomic_tests::heap_texture_atomic_widths`; setting
`VICTORY_DXIL` to the pinned local validator resolved the crash.
Automated checks validate code paths
and compilation, not a fresh game launch, image quality, ray-traced lighting,
or FPS. The report that AnyXboxX and Vice-Tay produced better graphics is an
anecdotal observation; matching scenes, settings, and captures are needed for
a controlled comparison.

## Sources

- Vice-Tay, GPL-3.0-or-later: [commit `8cbd5cb`](https://github.com/TaynanGT/Vice-Tay/commit/8cbd5cb2a15dc9f7e3edf630239c224bb9263f6c), adapting the texture retry change from [DoubleGhosty/cool_fox commit `ebf9299d`](https://github.com/DoubleGhosty/cool_fox/commit/ebf9299d).
- Vice-Tay, GPL-3.0-or-later: [AVX2/SSE2 texture detiler commit `447dbb1`](https://github.com/TaynanGT/Vice-Tay/commit/447dbb1).
- AnyXboxX, GPL-3.0-or-later: [mouse support commit `401953e`](https://github.com/LooperSalty/AnyXboxX/commit/401953e) and [base tuning commit `f9b8d43`](https://github.com/LooperSalty/AnyXboxX/commit/f9b8d43).
