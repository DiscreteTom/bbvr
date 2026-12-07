$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

draclyn build --preset web --release
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}
