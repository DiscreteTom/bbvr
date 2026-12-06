$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

wasm-pack build `
    --target web `
    --release `
    --no-opt `
    --no-default-features `
    --out-dir web/pkg `
    --out-name bbvr

# wasm-pack 0.13.1 ships Binaryen 117, whose `wasm-opt` crashes on this
# LTO-built module ("child not found in parent") even though the emitted WASM
# is valid. Cargo's release optimization is already applied; skip the separate
# optimizer until wasm-pack bundles a Binaryen that handles this module.
Write-Host "Web build: $Root/web/index.html"
