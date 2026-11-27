# RbitPort source audit — 2026-11-27

This audit compares the current local source heads and records which changes
were ported. A fetched commit is not the same as an integrated or tested fix.
RbitPort contains no game files or title assets.

## Source heads

| Project | Fetched head | Review |
| --- | --- | --- |
| RbitPort | `4f46181` | Sanitized public baseline. Existing working-tree launch and monitor scripts are local-only. |
| AnyXboxX | `b62053f` | Fast-forwarded local clone. Its embedded VIctory tree has substantial divergence from RbitPort, including launcher, input, profiling, and GPU overlay work. The recent worker-pool measurements and CPU telemetry are tied to AnyXbox's base and are not drop-in changes to RbitPort's different submission/landing code. No unreviewed AnyXbox runtime code was copied. |
| Vice-Tay | `cc9ed86` | Current fetched head. Its texture queue shares the retry/hold model used by RbitPort. Commit `8cbd5cb` fixes a stale card-space hold when a texture write is rescheduled and adds a regression test for all three retry paths. That focused change is ported here. |
| Hyphenn | `52ac4ec` | The five GPU safety fixes already recorded in `RBITPORT.md` remain integrated. |

## Ported behavior

When card memory is full, a texture slot is held until room returns. If the
same write is meanwhile rescheduled because its memory is unmapped, only
partially available, or needs a later content recheck, the old hold must be
removed. Otherwise the later room notification can promote that slot to due
immediately and erase its retry schedule. RbitPort now clears the matching
hold for each of those three reschedule paths. The regression test exercises
those paths and verifies the retry deadlines survive a card-room notification.

The change is about texture upload scheduling. It may reduce stale or missing
textures in affected cases; it does not change shader translation, lighting,
ray tracing, or frame-rate defaults. A controlled game comparison is needed to
measure any visual or performance effect.

## Deliberately not bulk-merged

The AnyXboxX, Vice-Tay, and RbitPort trees differ across many GPU, HLE, and
runtime files. AnyXboxX's per-core overlay and measured worker-pool defaults
are useful diagnostics and tuning in its own launcher/runtime; RbitPort's
landing path is implemented differently, so those settings cannot be copied
as though they controlled the same workers. Other rendering and input changes
require a focused source review and a regression case before porting. Whole-tree
replacement would discard RbitPort-specific GPU fixes and diagnostics.

## Validation limits

The focused texture-queue regression and the full RbitPort workspace suite
passed for this change, with `VICTORY_DXIL` and the DXC runtime directory set.
The initial run without that runtime configuration failed in unrelated shader
tests; those tests passed after the environment was corrected. The checks
validate queue behavior and compilation, not a fresh game launch, image
quality, ray-traced lighting, or FPS. The user's report that AnyXboxX and
Vice-Tay produced better graphics is recorded as an observation; without
matching scenes, settings, and captures it is not a controlled benchmark.

## Sources

- Vice-Tay, GPL-3.0-or-later: [commit `8cbd5cb`](https://github.com/TaynanGT/Vice-Tay/commit/8cbd5cb2a15dc9f7e3edf630239c224bb9263f6c), adapting the texture retry change from [DoubleGhosty/cool_fox commit `ebf9299d`](https://github.com/DoubleGhosty/cool_fox/commit/ebf9299d).
- AnyXboxX, GPL-3.0-or-later: [commit `f9b8d43`](https://github.com/LooperSalty/AnyXboxX/commit/f9b8d43) documents its large-CPU worker-pool tuning; that independent setting was reviewed and not copied into RbitPort.
