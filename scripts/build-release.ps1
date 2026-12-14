#Requires -Version 7
# Windows x64 release build of ICHI: one standalone EXE, no installer (`bundle.active = false`, no distribution).
# 1. The regular checks (forbidden APIs, IPC types + tsc, fmt, clippy, Rust tests, frontend tests) unless -SkipChecks.
# 2. Frontend build (`frontend/dist`), then `cargo build --release --locked` with `custom-protocol`. Without that feature
#    Tauri does not embed the frontend and the window would load the dev server `localhost:5173`, i.e. stay blank.
# 3. Verifies that the built frontend assets are embedded in the EXE and prints its path.
# Starts nothing and touches no ICHI data.
param([switch]$SkipChecks)
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

function Step([string]$Name, [scriptblock]$Run) {
    Write-Host "== $Name"
    & $Run
    if ($LASTEXITCODE -ne 0) { Write-Error "$Name failed (exit $LASTEXITCODE)"; exit 1 }
}

$host_triple = (rustc -vV | Select-String '^host: ').Line.Substring(6)
if ($host_triple -ne 'x86_64-pc-windows-msvc') { Write-Error "release build needs Windows x64 (host is $host_triple)"; exit 1 }

if (-not $SkipChecks) {
    Step 'forbidden APIs' { pwsh -NoProfile -File scripts/check-forbidden-apis.ps1 }
    Step 'IPC types and tsc' { pwsh -NoProfile -File scripts/check-ipc-types.ps1 }
    Step 'cargo fmt' { cargo fmt --all -- --check }
    Step 'cargo clippy' { cargo clippy --workspace --all-targets --locked -- -D warnings }
    Step 'cargo test' { cargo test --workspace --locked }
    Step 'frontend tests' { npm --prefix frontend test }
}

Step 'frontend build' { npm --prefix frontend run build }
Step 'release build' { cargo build --release --locked -p ichi-app --features custom-protocol }

$exe = (Resolve-Path 'target/release/ichi.exe').Path
$bytes = [System.IO.File]::ReadAllBytes($exe)
$text = [System.Text.Encoding]::ASCII.GetString($bytes)
$assets = @(Get-ChildItem -File 'frontend/dist/assets' | ForEach-Object { "/assets/$($_.Name)" })
$missing = @($assets | Where-Object { -not $text.Contains($_) })
if (-not $assets -or $missing) { Write-Error "frontend not embedded in the EXE: $($missing -join ', ')"; exit 1 }

$size = [math]::Round($bytes.Length / 1MB, 1)
Write-Host "release EXE: $exe ($size MB, $($assets.Count) embedded frontend assets)"
