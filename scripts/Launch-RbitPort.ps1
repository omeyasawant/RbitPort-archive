[CmdletBinding()]
param(
    [ValidateSet('RbitPort', 'AnyXboxShared')]
    [string]$Profile = 'AnyXboxShared',
    [string]$GameDir,
    [ValidateRange(0.0, 4.0)]
    [double]$MouseScale = 1.0
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$gamesRoot = Split-Path -Parent $repo
if ([string]::IsNullOrWhiteSpace($GameDir)) {
    $GameDir = Join-Path $gamesRoot 'GTA6'
}
$GameDir = (Resolve-Path -LiteralPath $GameDir -ErrorAction Stop).Path
$gameExe = Join-Path $GameDir 'game_scarlett_master.exe'
$knownFlaggedHash = 'E95020B2FA4A721DB3DF59FDECF75621730AC559D8835252F6C3B658D5A08993'

if (-not (Test-Path -LiteralPath $gameExe -PathType Leaf)) {
    throw "Game executable not found: $gameExe"
}
$hash = (Get-FileHash -LiteralPath $gameExe -Algorithm SHA256).Hash.ToUpperInvariant()
if ($hash -eq $knownFlaggedHash) {
    throw 'Refusing to launch: this SHA-256 matches the unresolved Triage sample.'
}
$confirmation = Read-Host "Executable SHA-256: $hash`nType the full SHA-256 to launch RbitPort"
if ($confirmation.Trim().ToUpperInvariant() -cne $hash) {
    throw 'Hash confirmation did not match; launch cancelled.'
}

$env:VICTORY_GAME_DIR = $GameDir
$env:VICTORY_MOUSE = $MouseScale.ToString([Globalization.CultureInfo]::InvariantCulture)
if ($Profile -eq 'AnyXboxShared') {
    # Only AnyXbox's settings that RbitPort currently implements. This is an
    # opt-in experimental profile, not a measured RbitPort preset.
    $settings = [ordered]@{
        VICTORY_TEXTURE_NO_WAIT = '1'
        VICTORY_RELAY = '2'
        VICTORY_WIDE_BACK = '1'
        VICTORY_CARD_REHASH_RUNS = '1'
        VICTORY_JOIN_COPIES = '1'
        VICTORY_INDIRECT_WINDOW = '1'
        VICTORY_D3D12_DRED = 'light'
        # Hyphenn's latest water tests found that the first two hashes turn
        # wave-wide lowering into black/grey water. Keep only the other two.
        VICTORY_WAVE_WIDE_ONLY = '369cbe906ea72764,2cc4c197ee29e291'
        VICTORY_CARD_BUFFERS_MIN_KB = '64'
        VICTORY_CARD_BUFFERS_MB = '1536'
        VICTORY_CARD_WINDOWS_MB = '1024'
        VICTORY_CARD_RESERVE_BUDGETS = '1'
        # Descriptor record mirroring was the measured CPU-side frame cost;
        # overlap it with submission preparation on RbitPort's worker.
        VICTORY_SYNC_BESIDE = '1'
        VICTORY_OVERLAY = '1'
        VICTORY_JOIN_PARTS = '8'
        # AnyXbox's tuned profile uses three pipeline compilers on 24+ logical
        # CPUs; RbitPort now consumes this same control.
        VICTORY_PIPELINE_WORKERS = '3'
    }
    foreach ($name in $settings.Keys) {
        Set-Item -Path "Env:$name" -Value $settings[$name]
    }
    Write-Host 'Applied 16 AnyXbox/RbitPort profile settings, including VRAM reservation and parallel descriptor sync.'
    Write-Host 'RbitPort metrics overlay is enabled by default; press F10 while the game is foreground to hide/show it.'
    Write-Host 'The remaining AnyXbox settings have no matching RbitPort implementation; see docs/source-arbitrage-2026-11-27.md.'
}

$cargoCommand = Get-Command cargo.exe -ErrorAction SilentlyContinue
if ($cargoCommand) {
    $cargo = $cargoCommand.Source
} else {
    $channel = (Select-String -Path (Join-Path $repo 'rust-toolchain.toml') -Pattern '^channel\s*=\s*"([^"]+)"').Matches.Groups[1].Value
    $cargo = Join-Path $env:USERPROFILE ".rustup\toolchains\$channel-x86_64-pc-windows-msvc\bin\cargo.exe"
    if (-not (Test-Path -LiteralPath $cargo -PathType Leaf)) {
        throw "Cargo was not found on PATH or in the pinned Rust toolchain: $cargo"
    }
}
Push-Location -LiteralPath $repo
try {
    & $cargo build --locked --release --manifest-path (Join-Path $repo 'Cargo.toml') -p victory
    if ($LASTEXITCODE -ne 0) { throw "RbitPort release build failed: $LASTEXITCODE" }
    $exe = Join-Path $repo 'target\release\victory.exe'
    if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw "Build output not found: $exe" }
    & $exe run $gameExe --execute
    $gameExitCode = $LASTEXITCODE
} finally {
    Pop-Location
}
exit $gameExitCode
