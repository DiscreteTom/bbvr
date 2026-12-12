[CmdletBinding()]
param(
    [string]$SteamFrameTarget = 'aarch64-unknown-linux-gnu',
    [string]$GlibcVersion = '2.31',
    [switch]$InstallPico
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot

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

function Get-PackageVersion {
    $manifest = Get-Content -LiteralPath 'Cargo.toml' -Raw
    $match = [regex]::Match($manifest, '(?m)^version\s*=\s*"([^"]+)"\s*$')
    if (-not $match.Success) {
        throw 'Cargo.toml has no package version'
    }
    return $match.Groups[1].Value
}

function Initialize-SteamFrameEnvironment {
    $zig = Get-Command zig -ErrorAction SilentlyContinue
    if (-not $zig) {
        $zig = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\zig.zig_*" `
            -Recurse -Filter zig.exe -ErrorAction SilentlyContinue |
            Sort-Object LastWriteTime -Descending |
            Select-Object -First 1
    }
    $pkgConfig = Get-Command pkg-config -ErrorAction SilentlyContinue
    if (-not $pkgConfig) {
        $pkgConfig = Get-ChildItem "$env:ProgramFiles\pkgconf-*" `
            -Recurse -Filter pkg-config.exe -ErrorAction SilentlyContinue |
            Sort-Object LastWriteTime -Descending |
            Select-Object -First 1
    }
    if (-not $zig -or -not $pkgConfig) {
        throw 'Steam Frame needs Zig and pkgconf. See README.md for installation.'
    }

    $sysroot = Resolve-Path -LiteralPath 'target\cross-sysroot'
    foreach ($file in @(
        'lib\pkgconfig\alsa.pc',
        'lib\pkgconfig\libudev.pc',
        'usr\lib\aarch64-linux-gnu\libasound.so',
        'usr\lib\aarch64-linux-gnu\libudev.so'
    )) {
        if (-not (Test-Path -LiteralPath (Join-Path $sysroot $file) -PathType Leaf)) {
            throw "Steam Frame sysroot is missing $file"
        }
    }

    $zigPath = if ($zig -is [System.Management.Automation.CommandInfo]) {
        $zig.Source
    } else {
        $zig.FullName
    }
    $pkgPath = if ($pkgConfig -is [System.Management.Automation.CommandInfo]) {
        $pkgConfig.Source
    } else {
        $pkgConfig.FullName
    }
    $zigDirectory = (Get-Item -LiteralPath $zigPath).Directory.FullName
    $pkgDirectory = (Get-Item -LiteralPath $pkgPath).Directory.FullName
    $env:PATH = "$zigDirectory;$pkgDirectory;$env:PATH"
    $env:PKG_CONFIG_ALLOW_CROSS = '1'
    $env:PKG_CONFIG_PATH = (Resolve-Path -LiteralPath 'target\cross-sysroot\lib\pkgconfig').Path
    $env:PKG_CONFIG_SYSROOT_DIR = $sysroot.Path
    Invoke-Checked zig version
    Invoke-Checked pkg-config --modversion alsa
    Invoke-Checked pkg-config --modversion libudev
}

function New-ZipFromDirectory {
    param(
        [Parameter(Mandatory)]
        [string] $Source,

        [Parameter(Mandatory)]
        [string] $Destination
    )

    $sourceRoot = (Resolve-Path -LiteralPath $Source).Path.TrimEnd('\', '/')
    if (Test-Path -LiteralPath $Destination -PathType Leaf) {
        Remove-Item -LiteralPath $Destination
    }
    New-Item -ItemType Directory -Path (Split-Path -Parent $Destination) -Force | Out-Null

    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [System.IO.Compression.ZipFile]::Open(
        $Destination,
        [System.IO.Compression.ZipArchiveMode]::Create
    )
    try {
        foreach ($file in Get-ChildItem -LiteralPath $sourceRoot -Recurse -File) {
            $entryName = $file.FullName.Substring($sourceRoot.Length).TrimStart('\', '/')
            $entryName = $entryName.Replace('\', '/')
            [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                $archive,
                $file.FullName,
                $entryName,
                [System.IO.Compression.CompressionLevel]::Optimal
            ) | Out-Null
        }
    } finally {
        $archive.Dispose()
    }
}

function New-ZipFromFile {
    param(
        [Parameter(Mandatory)]
        [string] $Source,

        [Parameter(Mandatory)]
        [string] $Destination
    )

    $sourceFile = Get-Item -LiteralPath $Source
    if (Test-Path -LiteralPath $Destination -PathType Leaf) {
        Remove-Item -LiteralPath $Destination
    }
    New-Item -ItemType Directory -Path (Split-Path -Parent $Destination) -Force | Out-Null

    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [System.IO.Compression.ZipFile]::Open(
        $Destination,
        [System.IO.Compression.ZipArchiveMode]::Create
    )
    try {
        [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
            $archive,
            $sourceFile.FullName,
            $sourceFile.Name,
            [System.IO.Compression.CompressionLevel]::Optimal
        ) | Out-Null
    } finally {
        $archive.Dispose()
    }
}

function Get-SingleDirectory {
    param(
        [Parameter(Mandatory)]
        [string] $Path,

        [Parameter(Mandatory)]
        [string] $Platform
    )

    $directories = @(Get-ChildItem -LiteralPath $Path -Directory -ErrorAction SilentlyContinue)
    if ($directories.Count -ne 1) {
        throw "Expected one $Platform target directory under $Path, found $($directories.Count)"
    }
    return $directories[0].FullName
}

function Add-Artifact {
    param(
        [Parameter(Mandatory)]
        [string] $Platform,

        [Parameter(Mandatory)]
        [string] $Path
    )

    $item = Get-Item -LiteralPath $Path
    if (-not $item.PSIsContainer -and $item.Length -le 0) {
        throw "$Platform artifact is empty: $Path"
    }
    $hash = if ($item.PSIsContainer) {
        ''
    } else {
        (Get-FileHash -LiteralPath $item.FullName -Algorithm SHA256).Hash
    }
    $bytes = if ($item.PSIsContainer) { $null } else { $item.Length }
    return [pscustomobject]@{
        Platform = $Platform
        Path = $item.FullName
        Bytes = $bytes
        SHA256 = $hash
    }
}

Push-Location -LiteralPath $repo
try {
    $version = Get-PackageVersion
    $artifacts = [System.Collections.Generic.List[object]]::new()
    $dist = 'target\dist'
    New-Item -ItemType Directory -Path $dist -Force | Out-Null

    Write-Output "Packaging BBVR $version for every platform"
    Invoke-Checked draclyn assets

    Write-Output 'Building desktop'
    Invoke-Checked draclyn build --preset windows --release
    $desktopRoot = Get-SingleDirectory `
        -Path "target\draclyn\dist\$version\windows\release" `
        -Platform 'desktop'
    if (-not (Test-Path -LiteralPath (Join-Path $desktopRoot 'bbvr-desktop.exe') -PathType Leaf)) {
        throw 'Desktop build did not produce bbvr-desktop.exe'
    }
    $desktopZip = Join-Path $dist "bbvr-desktop-$version.zip"
    New-ZipFromDirectory -Source $desktopRoot -Destination $desktopZip
    $artifacts.Add((Add-Artifact -Platform 'desktop' -Path $desktopZip))

    Write-Output 'Packaging Steam PCVR'
    Invoke-Checked pwsh -NoProfile -File scripts/package-steam.ps1
    $artifacts.Add((
        Add-Artifact -Platform 'steam-pcvr' -Path (
            Join-Path $dist "bbvr-steam-pcvr-$version.zip"
        )
    ))

    Write-Output 'Packaging Steam Frame'
    Initialize-SteamFrameEnvironment
    Invoke-Checked pwsh -NoProfile -File scripts/package-steam-frame.ps1 `
        -Target $SteamFrameTarget -GlibcVersion $GlibcVersion
    $artifacts.Add((
        Add-Artifact -Platform 'steam-frame' -Path (
            Join-Path $dist "bbvr-steam-frame-$version.zip"
        )
    ))

    Write-Output 'Building Pico'
    Invoke-Checked draclyn build --preset pico --release
    $apk = Get-ChildItem "target\draclyn\dist\$version\pico\release\android-arm64-v8a" `
        -Filter 'com.discretetom.bbvr.apk' -File |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1
    if (-not $apk) {
        throw 'Pico build did not produce com.discretetom.bbvr.apk'
    }
    $picoZip = Join-Path $dist "bbvr-pico-$version.zip"
    New-ZipFromFile -Source $apk.FullName -Destination $picoZip
    $artifacts.Add((Add-Artifact -Platform 'pico' -Path $picoZip))
    if ($InstallPico) {
        $adb = Get-Command adb -ErrorAction SilentlyContinue
        if (-not $adb) {
            Write-Warning 'Pico install skipped: adb is not available'
        } else {
            $devices = @(& adb devices)
            $connected = @(
                $devices |
                    Select-Object -Skip 1 |
                    Where-Object { $_ -match '\tdevice$' }
            )
            if ($connected.Count -ne 1) {
                Write-Warning (
                    "Pico install skipped: expected exactly one adb device, found $($connected.Count)"
                )
            } else {
                Invoke-Checked adb install -r $apk.FullName
            }
        }
    }

    Write-Output 'Building Web'
    Invoke-Checked pwsh -NoProfile -File scripts/build-web.ps1
    $webRoot = Get-SingleDirectory `
        -Path "target\draclyn\dist\$version\web\release" `
        -Platform 'web'
    if (-not (Test-Path -LiteralPath (Join-Path $webRoot 'index.html') -PathType Leaf)) {
        throw 'Web build did not produce index.html'
    }
    $webZip = Join-Path $dist "bbvr-web-$version.zip"
    New-ZipFromDirectory -Source $webRoot -Destination $webZip
    $artifacts.Add((Add-Artifact -Platform 'web' -Path $webZip))

    Write-Output ''
    Write-Output "All-platform package complete for BBVR $version"
    $artifacts | Format-Table Platform, Bytes, SHA256, Path -AutoSize
} finally {
    Pop-Location
}
