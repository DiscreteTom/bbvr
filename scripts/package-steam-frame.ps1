[CmdletBinding()]
param(
    [string]$Target = 'aarch64-unknown-linux-gnu',
    [string]$GlibcVersion = '2.31',
    [string]$Project = ''
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$expectedFiles = @('bbvr', 'libsteam_api.so')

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

function Set-DraclynProjectEnvironment {
    param(
        [Parameter(Mandatory)]
        [string] $Name,

        [Parameter(Mandatory)]
        [string] $Title,

        [Parameter(Mandatory)]
        [string] $Version
    )

    # `draclyn build` performs this automatically. The Windows cross-build has
    # to call cargo-zigbuild directly, so generate the icon and pass the same
    # build-time identity ourselves.
    Invoke-Checked draclyn icon --preset steam-frame `
        --out 'target\draclyn\icons\window-256.png'
    $env:DRACLYN_PROJECT_NAME = $Name
    $env:DRACLYN_PROJECT_TITLE = $Title
    $env:DRACLYN_PROJECT_VERSION = $Version
    $env:DRACLYN_PROJECT_ICON_PNG = (
        Resolve-Path -LiteralPath 'target\draclyn\icons\window-256.png'
    ).Path
}

function Assert-Arm64Elf {
    param(
        [Parameter(Mandatory)]
        [string] $Path
    )

    $bytes = [System.IO.File]::ReadAllBytes((Resolve-Path -LiteralPath $Path))
    if ($bytes.Length -lt 20 -or
        $bytes[0] -ne 0x7f -or $bytes[1] -ne 0x45 -or
        $bytes[2] -ne 0x4c -or $bytes[3] -ne 0x46) {
        throw "$Path is not an ELF file"
    }
    if ($bytes[4] -ne 2) {
        throw "$Path is not a 64-bit ELF file"
    }
    if ($bytes[5] -ne 1) {
        throw "$Path is not a little-endian ELF file"
    }
    $machine = [BitConverter]::ToUInt16($bytes, 18)
    if ($machine -ne 183) {
        throw "$Path is not an AArch64 ELF file (e_machine=$machine)"
    }
}

function Set-ZipUnixCreator {
    param(
        [Parameter(Mandatory)]
        [string] $Path
    )

    $bytes = [System.IO.File]::ReadAllBytes($Path)
    $eocd = -1
    $earliest = [Math]::Max(0, $bytes.Length - 65557)
    for ($offset = $bytes.Length - 22; $offset -ge $earliest; $offset--) {
        if ([BitConverter]::ToUInt32($bytes, $offset) -eq 0x06054B50) {
            $eocd = $offset
            break
        }
    }
    if ($eocd -lt 0) {
        throw "$Path has no end-of-central-directory record"
    }

    $entries = [BitConverter]::ToUInt16($bytes, $eocd + 10)
    $offset = [int][BitConverter]::ToUInt32($bytes, $eocd + 16)
    for ($i = 0; $i -lt $entries; $i++) {
        if ([BitConverter]::ToUInt32($bytes, $offset) -ne 0x02014B50) {
            throw "$Path has a malformed central directory entry at $offset"
        }
        # ZIP's "version made by" high byte is the creator OS. 3 means Unix;
        # without it, many unzip implementations discard the external mode.
        $bytes[$offset + 5] = 3
        $nameLength = [BitConverter]::ToUInt16($bytes, $offset + 28)
        $extraLength = [BitConverter]::ToUInt16($bytes, $offset + 30)
        $commentLength = [BitConverter]::ToUInt16($bytes, $offset + 32)
        $offset += 46 + $nameLength + $extraLength + $commentLength
    }
    [System.IO.File]::WriteAllBytes($Path, $bytes)
}

Push-Location -LiteralPath $repo
try {
    $manifest = Get-Content -LiteralPath 'Cargo.toml' -Raw
    $versionMatch = [regex]::Match($manifest, '(?m)^version\s*=\s*"([^"]+)"\s*$')
    if (-not $versionMatch.Success) {
        throw 'Cargo.toml has no package version'
    }
    $version = $versionMatch.Groups[1].Value
    $nameMatch = [regex]::Match($manifest, '(?m)^name\s*=\s*"([^"]+)"\s*$')
    if (-not $nameMatch.Success) {
        throw 'Cargo.toml has no package name'
    }
    $name = $nameMatch.Groups[1].Value
    $projectText = Get-Content -LiteralPath 'project.draclyn.toml' -Raw
    $titleMatch = [regex]::Match($projectText, '(?m)^title\s*=\s*"([^"]+)"\s*$')
    if (-not $titleMatch.Success) {
        throw 'project.draclyn.toml has no project title'
    }
    $title = $titleMatch.Groups[1].Value
    $stamp = Get-Date -Format 'yyyyMMddHHmmssfff'
    $stageName = "steam-frame-$version-$stamp"
    $stage = Join-Path 'target\dist' $stageName
    $zip = Join-Path 'target\dist' "bbvr-steam-frame-$version.zip"
    $profileDir = Join-Path 'target' (Join-Path $Target 'release')

    Invoke-Checked draclyn assets

    $isArm64Linux = $IsLinux -and
        [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq
        [System.Runtime.InteropServices.Architecture]::Arm64
    $stagedByDraclyn = $false
    if ($isArm64Linux -and -not (Get-Command cargo-zigbuild -ErrorAction SilentlyContinue)) {
        Invoke-Checked draclyn build --preset steam-frame --release --out-dir $stage
        $stagedByDraclyn = $true
    } elseif (Get-Command cargo-zigbuild -ErrorAction SilentlyContinue) {
        Set-DraclynProjectEnvironment -Name $name -Title $title -Version $version
        Invoke-Checked cargo zigbuild --release --bin bbvr-desktop `
            --target "$Target.$GlibcVersion" --features steam-frame
    } else {
        throw "Cross-building $Target needs cargo-zigbuild and Zig (cargo install cargo-zigbuild)"
    }

    if ($stagedByDraclyn) {
        $builtExecutable = Join-Path $stage 'bbvr-desktop'
        $steamLibrary = Join-Path $stage 'libsteam_api.so'
        if (-not (Test-Path -LiteralPath $builtExecutable -PathType Leaf)) {
            throw "draclyn build did not stage $builtExecutable"
        }
        if (-not (Test-Path -LiteralPath $steamLibrary -PathType Leaf)) {
            throw "draclyn build did not stage $steamLibrary"
        }
        Move-Item -LiteralPath $builtExecutable -Destination (Join-Path $stage 'bbvr')
    } else {
        New-Item -ItemType Directory -Path $stage | Out-Null
        Copy-Item -LiteralPath (Join-Path $profileDir 'bbvr-desktop') `
            -Destination (Join-Path $stage 'bbvr')

        $steamArgs = @(
            'steam-sdk',
            '--release',
            '--target', $Target,
            '--out', (Resolve-Path -LiteralPath $stage)
        )
        if ($Project) {
            $steamArgs += @('--project', (Resolve-Path -LiteralPath $Project))
        }
        Invoke-Checked draclyn @steamArgs
    }

    Assert-Arm64Elf (Join-Path $stage 'bbvr')
    Assert-Arm64Elf (Join-Path $stage 'libsteam_api.so')

    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    if (Test-Path -LiteralPath $zip) {
        Remove-Item -LiteralPath $zip
    }
    $archive = [System.IO.Compression.ZipFile]::Open(
        $zip,
        [System.IO.Compression.ZipArchiveMode]::Create
    )
    try {
        foreach ($entryName in $expectedFiles) {
            $entry = $archive.CreateEntry($entryName, [System.IO.Compression.CompressionLevel]::Optimal)
            $unixMode = if ($entryName -eq 'bbvr') { 0x81ED } else { 0x81A4 }
            $entry.ExternalAttributes = [int]($unixMode -shl 16)
            $source = Join-Path $stage $entryName
            $input = [System.IO.File]::OpenRead($source)
            try {
                $output = $entry.Open()
                try {
                    $input.CopyTo($output)
                } finally {
                    $output.Dispose()
                }
            } finally {
                $input.Dispose()
            }
        }
    } finally {
        $archive.Dispose()
    }
    Set-ZipUnixCreator $zip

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
    Write-Output "Steam Frame package: $($artifact.FullName)"
    Write-Output "Size: $($artifact.Length) bytes"
    Write-Output "SHA-256: $($hash.Hash)"
} finally {
    Pop-Location
}
