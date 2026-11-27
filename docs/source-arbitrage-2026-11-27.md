# RbitPort source audit — 2026-11-27

This audit compares the current local source heads and records which changes
were ported. A fetched commit is not the same as an integrated or tested fix.
RbitPort contains no game files or title assets.

## Source heads

| Project | Fetched head | Review |
| --- | --- | --- |
| RbitPort | `4f46181` public baseline; this branch adds `18478c5` and the current integration | The texture retry fix, mouse input, vehicle trigger keys, and compatible AnyXbox base profile are ported. |
| AnyXboxX | `b62053f` | Its embedded VIctory tree differs substantially from RbitPort. Mouse aiming and vehicle keyboard triggers are ported. Twelve of the 26 Windows NVIDIA base variables are recognized by RbitPort and exposed through `AnyXboxShared`. |
| Vice-Tay | `cc9ed86` | Its texture queue shares RbitPort's retry/hold model. Commit `8cbd5cb` fixes stale card-space holds and tests all three retry paths; that fix is ported. |
| Hyphenn | `52ac4ec` | The five GPU safety fixes already recorded in `RBITPORT.md` remain integrated. |

## AnyXbox features and tuning

The tracked launcher `scripts/Launch-RbitPort.ps1 -Profile AnyXboxShared`
sets the 12 AnyXbox base variables that RbitPort actually reads:

`VICTORY_TEXTURE_NO_WAIT`, `VICTORY_RELAY`, `VICTORY_WIDE_BACK`,
`VICTORY_CARD_REHASH_RUNS`, `VICTORY_JOIN_COPIES`,
`VICTORY_INDIRECT_WINDOW`, `VICTORY_D3D12_DRED`,
`VICTORY_WAVE_WIDE_ONLY`, `VICTORY_CARD_BUFFERS_MIN_KB`,
`VICTORY_CARD_BUFFERS_MB`, `VICTORY_CARD_WINDOWS_MB`, and
`VICTORY_JOIN_PARTS`.

The profile is opt-in. AnyXbox measured its complete base on an RTX 4070
SUPER and i7-13700KF at 1080p; RbitPort has not been benchmarked with this
subset, and the profile does not change output resolution. The user's 4K
preference is therefore preserved. AnyXbox's 16/24-logical-CPU worker counts
are not applied: RbitPort's submission and landing pools are different and do
not consume those variables.

The other 14 Windows base variables have no matching RbitPort implementation
and are not set: `VICTORY_AMBIENT`, `VICTORY_CARD_RESERVE_BUDGETS`,
`VICTORY_CARD_STEPS`, `VICTORY_INDIRECT_BATCH`, `VICTORY_LAND_THREADS`,
`VICTORY_MAP_THREADS`, `VICTORY_PIPELINE_WORKERS`, `VICTORY_RELAY_COPY`,
`VICTORY_SHOW_AFTER`, `VICTORY_THIN`, `VICTORY_THIN_THREADS`,
`VICTORY_TITLE_PRIORITIES`, `VICTORY_UNDER_THREADS`, and
`VICTORY_UPLOAD_AHEAD`. Passing these names through would silently do
nothing, so the profile does not claim to support them.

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

## Validation limits

The focused input and texture-queue regressions, full workspace suite, release
build, launcher script parse, and repository asset-policy check are run for
this change with `VICTORY_DXIL` and the DXC runtime directory configured.
Automated checks validate code paths
and compilation, not a fresh game launch, image quality, ray-traced lighting,
or FPS. The report that AnyXboxX and Vice-Tay produced better graphics is an
anecdotal observation; matching scenes, settings, and captures are needed for
a controlled comparison.

## Sources

- Vice-Tay, GPL-3.0-or-later: [commit `8cbd5cb`](https://github.com/TaynanGT/Vice-Tay/commit/8cbd5cb2a15dc9f7e3edf630239c224bb9263f6c), adapting the texture retry change from [DoubleGhosty/cool_fox commit `ebf9299d`](https://github.com/DoubleGhosty/cool_fox/commit/ebf9299d).
- AnyXboxX, GPL-3.0-or-later: [mouse support commit `401953e`](https://github.com/LooperSalty/AnyXboxX/commit/401953e) and [base tuning commit `f9b8d43`](https://github.com/LooperSalty/AnyXboxX/commit/f9b8d43).
