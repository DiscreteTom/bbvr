$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

wasm-pack build `
    --target web `
    --release `
    --no-default-features `
    --out-dir web/pkg `
    --out-name bbvr

Write-Host "Web build: $Root/web/index.html"
