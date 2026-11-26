# RbitPort source audit — 2026-11-27

This note records a fresh fetch and compatibility review of the local source
projects. A fetched remote branch is not the same thing as a merged or tested
change. RbitPort contains no game files or title assets.

## RbitPort result

- Public snapshot commit: `0ad30d5` (`init: publish RbitPort source and audit results`).
- The snapshot contains the implementation from the local development commits
  `13e22f7` and `93b834c`; its history starts at this sanitized publication
  commit. The earlier local history remains on the unpushed
  `local/pre-publication-history` branch.
- `13e22f7` integrates five fixes from Hyphenn main `52ac4ec`: return dynamic
  descriptor slots to their owning heap, hold aliased textures during copies,
  recover pipeline workers after a panic, recover from stale shader-cache
  staging files, and release split-submission descriptor-table slots.
- The workspace suite passed after these changes:
  `cargo test --workspace --locked -- --test-threads=1`.
- Test modules were moved out of two oversized Rust files so the existing
  repository file-size policy passes. The policy itself was not relaxed.
- This verifies compilation and automated tests. It does not establish game
  boot, scene rendering, stable frame rate, or a performance gain.

## Fetched source heads and decisions

| Project | Fetched head | Review and action |
| --- | --- | --- |
| Hyphenn (`fxceless/victory-fork`) | `52ac4ec` | Its five compatible GPU safety fixes are in the RbitPort source tree. Before publication, the local development line was 17 commits ahead of this source head. |
| AnyXboxX | `37d4686` | The update carries a broad, independently evolved Victory tree plus AnyXbox runtime and Linux/Proton integration. It is not a focused patch set for RbitPort. No code was copied in this review. |
| VIctory upstream | `63bcca4` | The upstream tree has many changes across shader translation, GPU memory, and runtime architecture. Recent individual patches did not apply cleanly to RbitPort; bulk merging would risk breaking existing behavior. No upstream code was copied in this review. |
| XCL | `8b957bec` | Its D3D12.X recompiler and startup shader preparation are a separate runtime. The changes are useful as behavioral references, but are not directly mergeable into RbitPort. |
| Belobug AMD | `4f62c2a` | Its ambient-sky lighting is an approximation with different rendering assumptions; it was not ported without a scene-level comparison. |
| Zettrox (`ztrx`) | unavailable | Fetch failed because `https://github.com/Zettrox/ztrx.git` returned “repository not found.” Its current online state could not be verified. |

The latest AnyXboxX README describes 15–20 FPS on a Linux/Proton test system
with an RX 9070 XT. That is a project-reported result for its own build and
hardware, not a RbitPort benchmark. See the
[AnyXboxX README](https://github.com/LooperSalty/AnyXboxX/blob/main/README.md).

Several local clones contain uncommitted launcher or diagnostic files. Their
remote refs were fetched, but those working trees were left intact rather than
reset or overwritten. Clean main checkouts of AnyXboxX, Hyphenn's audit clone,
and Belobug AMD were fast-forwarded to their fetched main branches.

## Live launch status

No game launch was performed for this audit. The local guest executable is
unsigned and its provenance could not be established, so running it through the
emulator would not be a safe way to validate the new merge. A successful
workspace test is not a substitute for a launch test with a trusted, lawfully
obtained game executable.

Raw local frame logs are not part of the public results snapshot: they include
an Xbox user identifier. The aggregate test and compatibility findings above
are retained; the local diagnostic files remain in the private working copy.
