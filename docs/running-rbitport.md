# Running RbitPort on Windows

RbitPort runs a user-supplied Xbox Series executable through its VIctory
compatibility layer. This repository contains no game files, keys, or title
assets and does not provide instructions for obtaining them. Use a build you
are authorized to use.

## Folder layout

Keep the game folder beside the RbitPort checkout. For example:

```text
X:\GAMES\
  GTA6\
    game_scarlett_master.exe
  RbitPort\
    Cargo.toml
```

Do not copy the executable or any game data into the repository.

## Build and launch

Open PowerShell, change to the RbitPort folder, and build the release binary:

```powershell
Set-Location -LiteralPath 'X:\GAMES\RbitPort'
cargo build --locked --release -p victory
```

Launch the executable from the sibling `GTA6` folder:

```powershell
& '.\target\release\victory.exe' run '..\GTA6\game_scarlett_master.exe' --execute
```

To try the opt-in AnyXbox base settings that RbitPort supports, run its
launcher instead:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File '.\scripts\Launch-RbitPort.ps1' -Profile AnyXboxShared
```

That profile applies the 12 shared settings listed in the source audit. It
does not apply AnyXbox's CPU worker-pool sizes or change the output resolution.
The launcher checks the executable's SHA-256 and asks for confirmation before
building and starting RbitPort.

If your RbitPort checkout is elsewhere, keep the same sibling layout or
replace the relative executable path with the full path to your own build.
Run from a normal, non-administrator PowerShell window so Windows uses the
usual per-user graphics shader cache. The first run may spend time translating
shaders. Later runs reuse the configured cache.

## Configuration and diagnostics

Start from `victory.example.toml`, save the local copy as `victory.toml`, and
set paths for your game directory, user data, and cache. `victory.toml` is
local configuration and should not be committed. Set `VICTORY_DXIL` to the
DXIL runtime distributed with the DirectX Shader Compiler when the build or
runtime needs it. Keep logs and captures outside the repository; do not publish
screenshots, game output, title assets, or raw logs that contain account names,
machine paths, or title data.

The window accepts XInput controllers. When no controller is connected, the
keyboard mapping documented in the repository README is available while the
game window has focus. Automated workspace tests do not establish that a game
session boots or that a particular scene renders correctly.
