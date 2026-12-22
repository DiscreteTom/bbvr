[CmdletBinding()]
param(
    [switch]$Release,
    [string]$Target,
    [string]$Project,
    [string]$Out
)

# Draclyn v0.1.0 only searches Cargo's older steamworks-sys-<hash>/out
# layout. Give steam-sdk the same SDK that the locked crate links against.
$ErrorActionPreference = 'Stop'
$originalSdk = $env:STEAM_SDK_LOCATION
try {
    if (!$originalSdk) {
        $platform = if ($Target) { $Target } else { rustc --print host-tuple }
        $json = cargo metadata --locked --format-version 1 --features bbvr/steam-runtime `
            --filter-platform $platform --manifest-path (Join-Path $PSScriptRoot '../Cargo.toml')
        if ($LASTEXITCODE -ne 0) { throw 'Cannot resolve the Steamworks SDK' }
        $sys = @(($json | ConvertFrom-Json).packages | Where-Object name -eq 'steamworks-sys')
        if ($sys.Count -ne 1) { throw 'Expected one locked steamworks-sys package' }
        $env:STEAM_SDK_LOCATION = Join-Path (Split-Path $sys[0].manifest_path) 'lib/steam'
    }

    $options = @('steam-sdk')
    if ($Release) { $options += '--release' }
    if ($Target) { $options += @('--target', $Target) }
    if ($Project) { $options += @('--project', $Project) }
    if ($Out) { $options += @('--out', $Out) }
    & draclyn @options
    if ($LASTEXITCODE -ne 0) { throw 'Could not stage the Steamworks runtime' }
} finally {
    $env:STEAM_SDK_LOCATION = $originalSdk
}
