# AK6 / ADR-0003: the generated IPC types must match the Rust contract.
# 1. Regenerate via the export #[test] (headless, --locked).
# 2. Fail if frontend/src/shared/ipc/generated differs from the committed state (changed or untracked files).
# 3. Type-check the frontend with `tsc --noEmit` (skip only with -SkipTsc, e.g. in a worktree without frontend/).
param([switch]$SkipTsc)
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
$generated = 'frontend/src/shared/ipc/generated'

cargo test -p ichi-app --locked export_bindings
if ($LASTEXITCODE -ne 0) { Write-Error 'export of IPC bindings failed'; exit 1 }

git diff --exit-code -- $generated
$diff = $LASTEXITCODE
$untracked = git ls-files --others --exclude-standard -- $generated
if ($diff -ne 0 -or $untracked) {
    if ($untracked) { Write-Host "untracked generated files: $untracked" }
    Write-Error 'generated IPC types are outdated: run the export test and commit the result'
    exit 1
}
Write-Host 'generated IPC types: up to date'

if ($SkipTsc) { Write-Host 'tsc --noEmit: SKIPPED (-SkipTsc)'; exit 0 }
if (-not (Test-Path 'frontend/package.json')) { Write-Error 'frontend/package.json missing: cannot run tsc --noEmit (use -SkipTsc only where no frontend exists)'; exit 1 }
npm --prefix frontend exec -- tsc --noEmit -p frontend
if ($LASTEXITCODE -ne 0) { Write-Error 'tsc --noEmit failed'; exit 1 }
Write-Host 'tsc --noEmit: OK'
