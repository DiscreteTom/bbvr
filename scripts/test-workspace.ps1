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
