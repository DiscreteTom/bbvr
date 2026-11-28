[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$expectedFiles = @('bbvr.exe', 'steam_api64.dll', 'VCRUNTIME140.dll')

function Invoke-Checked {
    param(
        [Parameter(Mandatory)]
        [string] $Program,

        [Parameter(ValueFromRemainingArguments)]
        [string[]] $Arguments
    )

    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "$Program failed with exit code $LASTEXITCODE"
    }
}

Push-Location -LiteralPath $repo
try {
    $manifest = Get-Content -LiteralPath 'Cargo.toml' -Raw
    $versionMatch = [regex]::Match($manifest, '(?m)^version\s*=\s*"([^"]+)"\s*$')
    if (-not $versionMatch.Success) {
        throw 'Cargo.toml has no package version'
    }
    $version = $versionMatch.Groups[1].Value
    $stamp = Get-Date -Format 'yyyyMMddHHmmssfff'
    $stageName = "steam-pcvr-$version-$stamp"
    $stage = Join-Path 'target\dist' $stageName
    $zip = Join-Path 'target\dist' "bbvr-steam-pcvr-$version.zip"

    Invoke-Checked draclyn assets
    Invoke-Checked draclyn build --preset steam-pcvr --release --out-dir $stage

    $runtime = Join-Path $env:SystemRoot 'System32\vcruntime140.dll'
    if (-not (Test-Path -LiteralPath $runtime -PathType Leaf)) {
        throw "Visual C++ runtime DLL not found at $runtime"
    }

    $builtExecutable = Join-Path $stage 'bbvr-desktop.exe'
    $steamLibrary = Join-Path $stage 'steam_api64.dll'
    if (-not (Test-Path -LiteralPath $builtExecutable -PathType Leaf)) {
        throw "draclyn build did not stage $builtExecutable"
    }
    if (-not (Test-Path -LiteralPath $steamLibrary -PathType Leaf)) {
        throw "draclyn build did not stage $steamLibrary"
    }
    Move-Item -LiteralPath $builtExecutable -Destination (Join-Path $stage 'bbvr.exe')
    Copy-Item -LiteralPath $runtime -Destination (Join-Path $stage 'VCRUNTIME140.dll')
    Compress-Archive -LiteralPath (Get-ChildItem -File -LiteralPath $stage).FullName `
        -DestinationPath $zip -CompressionLevel Optimal -Force

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [System.IO.Compression.ZipFile]::OpenRead((Resolve-Path -LiteralPath $zip))
    try {
        $actualFiles = @($archive.Entries | ForEach-Object FullName | Sort-Object)
    } finally {
        $archive.Dispose()
    }
    $wantedFiles = @($expectedFiles | Sort-Object)
    if (Compare-Object -ReferenceObject $wantedFiles -DifferenceObject $actualFiles) {
        throw "ZIP entries do not match the depot root: $($actualFiles -join ', ')"
    }

    $artifact = Get-Item -LiteralPath $zip
    $hash = Get-FileHash -LiteralPath $zip -Algorithm SHA256
    Write-Output "Steam package: $($artifact.FullName)"
    Write-Output "Size: $($artifact.Length) bytes"
    Write-Output "SHA-256: $($hash.Hash)"
} finally {
    Pop-Location
}
