# Run with powershell.exe or pwsh.exe. The mock child verifies the environment XCL receives and
# that smoke.ps1 leaves the calling PowerShell process unchanged.
$ErrorActionPreference = 'Stop'
$runner = Join-Path $PSScriptRoot 'smoke.ps1'
$fixture = Join-Path ([IO.Path]::GetTempPath()) ('xcl-smoke-env-' + [guid]::NewGuid())
$null = New-Item -ItemType Directory -Path $fixture
$mockXcl = Join-Path $fixture 'mock_xcl.cmd'
$gameDir = Join-Path $fixture 'MockGame'
$null = New-Item -ItemType Directory -Path $gameDir
$mockLog = Join-Path $fixture 'mock.log'
$mockReport = Join-Path $fixture 'report.json'
$envOut = Join-Path $fixture 'child-env.txt'
$names = 'XCL_NETWORK', 'XCL_RUN_SECONDS', 'XCL_ACTIVITY'
$old = @{}
foreach ($name in $names) { $old[$name] = [Environment]::GetEnvironmentVariable($name, 'Process') }
try {
    foreach ($name in $names) { [Environment]::SetEnvironmentVariable($name, "caller-$name", 'Process') }
    $logText = "(1 frames shown, 1 PresentX calls)`r`n[00:00:02] activity (2 s): 1 presents`r`n[00:00:02] memory: 64 MB committed`r`n"
    [IO.File]::WriteAllText($mockLog, $logText, [Text.UTF8Encoding]::new($false))
    [IO.File]::WriteAllText($mockReport, '{"d3d12":{"adapter":"Mock GPU (4096 MB VRAM)"}}', [Text.UTF8Encoding]::new($false))
    $cmd = '@echo off' + "`r`n" + '>"' + $envOut + '" echo %XCL_NETWORK%,%XCL_RUN_SECONDS%,%XCL_ACTIVITY%' + "`r`n" + 'echo Log: ' + $mockLog + "`r`n" + 'exit /b 0' + "`r`n"
    [IO.File]::WriteAllText($mockXcl, $cmd, [Text.Encoding]::ASCII)
    $null = & $runner -Game $gameDir -Xcl $mockXcl -Seconds 7 -Title 'Environment test'
    if ($LASTEXITCODE -ne 0) { throw "smoke.ps1 exited with code $LASTEXITCODE" }
    $child = (Get-Content -LiteralPath $envOut -Raw).Trim()
    if ($child -ne '0,7,1') { throw "child received '$child', expected '0,7,1'" }
    foreach ($name in $names) {
        $actual = [Environment]::GetEnvironmentVariable($name, 'Process')
        if ($actual -ne "caller-$name") { throw "smoke.ps1 changed caller $name to '$actual'" }
    }
    'smoke-env: all assertions passed successfully.'
} finally {
    foreach ($name in $names) { [Environment]::SetEnvironmentVariable($name, $old[$name], 'Process') }
    if (Test-Path -LiteralPath $fixture) { Remove-Item -LiteralPath $fixture -Recurse -Force }
}