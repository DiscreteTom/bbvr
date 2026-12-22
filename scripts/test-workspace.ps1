# Smoke-test the package selection used by the distribution scripts.
$ErrorActionPreference = 'Stop'
$game = & "$PSScriptRoot/get-game-package.ps1"
$root = Join-Path $PSScriptRoot '../Cargo.toml'
$json = cargo metadata --locked --no-deps --format-version 1 --manifest-path $root
if ($LASTEXITCODE -ne 0) { throw 'Cannot read workspace metadata' }
$workspace = $json | ConvertFrom-Json
if ($workspace.workspace_default_members.Count -ne 1 -or
    $workspace.workspace_default_members[0] -ne $game.id) {
    throw 'Packaging and the default Cargo build must select the same game'
}
if ($game.name -ne 'bbvr' -or !$game.version -or
    $game.default_run -ne 'bbvr-desktop' -or
    $game.targets.name -notcontains 'bbvr-desktop') {
    throw 'The package must supply a version and the expected desktop executable'
}
$library = $game.targets | Where-Object { $_.name -eq 'bbvr' }
if ($library.crate_types -notcontains 'cdylib') {
    throw 'Android and Web need the bbvr dynamic library'
}
Write-Output "Verified $($game.name) $($game.version) distribution targets"

if ((rustc --print host-tuple) -eq 'x86_64-pc-windows-msvc') {
    $sdk = $env:STEAM_SDK_LOCATION
    $out = Join-Path $workspace.target_directory 'workspace-test/steam'
    & "$PSScriptRoot/stage-steam-runtime.ps1" -Release -Out $out
    if ($env:STEAM_SDK_LOCATION -ne $sdk) { throw 'Steam SDK override leaked' }
    $dll = Get-Item -LiteralPath (Join-Path $out 'steam_api64.dll')
    if ($dll.Length -eq 0) { throw 'Empty Steam runtime' }
}
