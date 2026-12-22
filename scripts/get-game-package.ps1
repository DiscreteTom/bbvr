# Ask Cargo to resolve inherited fields from the workspace manifest.
$ErrorActionPreference = 'Stop'
$manifest = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../game/Cargo.toml')).Path
$json = cargo metadata --locked --no-deps --format-version 1 --manifest-path $manifest
if ($LASTEXITCODE -ne 0) {
    throw "Cannot read package metadata for $manifest"
}
$metadata = $json | ConvertFrom-Json
$game = @($metadata.packages | Where-Object { $_.manifest_path -eq $manifest })
if ($game.Count -ne 1) {
    throw "Expected one game package at $manifest"
}
return $game[0]
