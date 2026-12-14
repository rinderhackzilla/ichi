#Requires -Version 7
# ADR-0001 / R-05: no code path may kill processes or steal focus / simulate input.
# Scans source code (comments count, deliberately strict) for the forbidden APIs with word boundaries.
# Requires PowerShell 7 (pwsh). Limit: names assembled at runtime (string concatenation, dynamic imports,
# GetProcAddress with a computed name) are not detected; reviews still have to watch for them.
# Roots: crates/, src-tauri/src/, src-tauri/build.rs, src-tauri/tauri.conf.json, src-tauri/capabilities/*.json, frontend/src/,
# frontend/*.config.*, plus manifests and lockfiles (Cargo.toml/.lock, package.json/-lock.json) for input-simulation packages.
# Only node_modules/ is excluded inside the roots (folders named target/, docs/ or spikes/ are scanned);
# scripts/ is not a root because this script has to name the patterns.
# A missing root or zero scanned files is an error (exit 1), so a moved folder cannot turn the check silently green.
# -Path <dir|file,...>  scan other roots instead (used by -SelfTest).
# -SelfTest             one fixture line per rule must be reported by name; clean near-misses must pass.
param([string[]]$Path, [switch]$SelfTest)
$ErrorActionPreference = 'Stop'

# API -> regex -> sample line(s) for the self-test. Kill rule: ADR-0001 "Garantie: Spiele werden nie beendet";
# focus rule: ADR-0001 "Fokusverhalten beim zweiten Start" (Verboten). No exception list: nothing needs one.
$kill = 'ADR-0001: Spiele werden nie beendet'
$focus = 'ADR-0001: kein Fokus-Stealing, keine simulierten Eingaben'
$rules = @(
    @{ Api = 'TerminateProcess';     Regex = '\b(Nt|Zw)?TerminateProcess\b';  Rule = $kill;  Sample = 'NtTerminateProcess(h, 1);' }
    @{ Api = 'TerminateThread';      Regex = '\bTerminateThread\b';           Rule = $kill;  Sample = 'TerminateThread(t, 0);' }
    @{ Api = 'TerminateJobObject';   Regex = '\bTerminateJobObject\b';        Rule = $kill;  Sample = 'TerminateJobObject(job, 1);' }
    @{ Api = 'JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE'; Regex = '\bJOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE\b'; Rule = $kill; Sample = 'flags |= JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;' }
    @{ Api = 'GenerateConsoleCtrlEvent'; Regex = '\bGenerateConsoleCtrlEvent\b';  Rule = $kill;  Sample = 'GenerateConsoleCtrlEvent(0, pid);' }
    @{ Api = 'WM_CLOSE';             Regex = '\bWM_CLOSE\b';                  Rule = $kill;  Sample = 'PostMessageW(hwnd, WM_CLOSE, 0, 0);' }
    @{ Api = 'WM_QUIT';              Regex = '\bWM_QUIT\b';                   Rule = $kill;  Sample = 'PostThreadMessageW(tid, WM_QUIT, 0, 0);' }
    @{ Api = 'taskkill';             Regex = '(?i)\btaskkill\b';              Rule = $kill;  Sample = 'taskkill /PID 42 /F' }
    @{ Api = 'Stop-Process';         Regex = '(?i)\bStop-Process\b';          Rule = $kill;  Sample = 'Stop-Process -Id 42' }
    @{ Api = 'Child::kill / .kill() / .Kill()'; Regex = '(?i)(::|\.)kill\s*\(|\bChild::kill\b'; Rule = $kill; Sample = 'let _ = child.kill();', '$p.Kill()' }
    @{ Api = 'kill_with';            Regex = '\bkill_with\b';                 Rule = $kill;  Sample = 'proc.kill_with(Signal::Term);' }
    @{ Api = 'start_kill';           Regex = '\bstart_kill\b';                Rule = $kill;  Sample = 'child.start_kill()?;' }
    @{ Api = 'kill_on_drop';         Regex = '\bkill_on_drop\b';              Rule = $kill;  Sample = 'cmd.kill_on_drop(true);' }
    @{ Api = 'AttachThreadInput';    Regex = '\bAttachThreadInput\b';         Rule = $focus; Sample = 'AttachThreadInput(a, b, 1);' }
    @{ Api = 'SendInput';            Regex = '\bSendInput\b';                 Rule = $focus; Sample = '// SendInput would steal focus' }
    @{ Api = 'keybd_event';          Regex = '\bkeybd_event\b';               Rule = $focus; Sample = 'keybd_event(0x12, 0, 0, 0);' }
    @{ Api = 'mouse_event';          Regex = '\bmouse_event\b';               Rule = $focus; Sample = 'mouse_event(2, 0, 0, 0, 0);' }
    @{ Api = 'SPI_SETFOREGROUNDLOCKTIMEOUT'; Regex = '\bSPI_SETFOREGROUNDLOCKTIMEOUT\b'; Rule = $focus; Sample = 'SystemParametersInfoW(SPI_SETFOREGROUNDLOCKTIMEOUT, 0, 0, 0);' }
    @{ Api = 'LockSetForegroundWindow'; Regex = '\bLockSetForegroundWindow\b'; Rule = $focus; Sample = 'LockSetForegroundWindow(2);' }
    @{ Api = 'AllowSetForegroundWindow'; Regex = '\bAllowSetForegroundWindow\b'; Rule = $focus; Sample = 'AllowSetForegroundWindow(pid);' }
    @{ Api = 'SwitchToThisWindow';   Regex = '\bSwitchToThisWindow\b';        Rule = $focus; Sample = 'SwitchToThisWindow(hwnd, 1);' }
    @{ Api = 'SetWindowsHookEx';     Regex = '\bSetWindowsHookEx(A|W)?\b';    Rule = $focus; Sample = 'SetWindowsHookExW(13, cb, 0, 0);' }
    @{ Api = 'HWND_TOPMOST';         Regex = '\bHWND_TOPMOST\b';              Rule = $focus; Sample = "const topmost = 'HWND_TOPMOST';" }
    # Tauri's window focus: tao falls back to SendInput (Alt key) when Windows refuses (ADR-0007, T2a).
    @{ Api = 'Tauri set_focus';      Regex = '\b(set_focus|setFocus|set-focus)\b'; Rule = $focus; Sample = 'let _ = w.set_focus();', 'await win.setFocus();', '"core:window:allow-set-focus"' }
    @{ Api = 'always on top';       Regex = '\b(set_always_on_top|setAlwaysOnTop|alwaysOnTop|set-always-on-top)\b'; Rule = $focus; Sample = 'await win.setAlwaysOnTop(true);', '"core:window:allow-set-always-on-top"' }
    @{ Api = 'input-simulation package'; Regex = '(?i)\b(enigo|rdev|autopilot|robotjs|nut-js|libnut|rustautogui|mouse-keyboard-input|inputbot|winput)\b'; Rule = $focus; Sample = 'enigo = "0.2"', '"@nut-tree/nut-js": "^4.2.0"', '"@nut-tree/libnut": "^2.7.1"', 'rustautogui = "2.5"', 'mouse-keyboard-input = "0.9"' }
)

if ($SelfTest) {
    $tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("ichi-forbidden-apis-" + [guid]::NewGuid())
    try {
        # Fixture below target/docs/spikes: those folder names must not be excluded inside a root (V1).
        $bad = Join-Path $tmp 'bad'
        $badFile = Join-Path $bad 'target/docs/spikes/bad.rs'
        New-Item -ItemType Directory -Force (Split-Path $badFile) | Out-Null
        $samples = foreach ($r in $rules) { foreach ($t in @($r.Sample)) { @{ Text = $t; Api = $r.Api } } }
        Set-Content $badFile ($samples | ForEach-Object { $_.Text })
        $good = New-Item -ItemType Directory (Join-Path $tmp 'good')
        Set-Content (Join-Path $good 'clean.ts') @(
            '// skill(), killer, SendInputs, HWND_TOPMOSTLY, WM_CLOSED, alwaysOnTopBar: no whole-word match'
            'fn kill_switch() {} fn restart_killer() {} let kill_without = 1; // enigmatic, autopiloted, set-always-on-topper, libnutrition, rustautoguide, mouse-keyboard-inputs'
            'setFocusFailed(null); w.set_focusable(true); // set-focused, set_focus_ring'
        )
        $empty = New-Item -ItemType Directory (Join-Path $tmp 'empty')
        $failed = 0

        $out = pwsh -NoProfile -File $PSCommandPath -Path $bad 2>&1 | Out-String
        if ($LASTEXITCODE -ne 1) { Write-Host "SELFTEST FAIL: forbidden fixture gave exit $LASTEXITCODE, expected 1"; $failed++ }
        for ($i = 0; $i -lt $samples.Count; $i++) {
            $want = "bad.rs:$($i + 1): $($samples[$i].Api) ("
            if (-not $out.Contains($want)) { Write-Host "SELFTEST FAIL: not reported: $want"; $failed++ }
        }
        pwsh -NoProfile -File $PSCommandPath -Path $good | Out-Null
        if ($LASTEXITCODE -ne 0) { Write-Host "SELFTEST FAIL: clean fixture gave exit $LASTEXITCODE, expected 0"; $failed++ }
        pwsh -NoProfile -File $PSCommandPath -Path (Join-Path $tmp 'missing') 2>&1 | Out-Null
        if ($LASTEXITCODE -ne 1) { Write-Host "SELFTEST FAIL: missing root gave exit $LASTEXITCODE, expected 1"; $failed++ }
        pwsh -NoProfile -File $PSCommandPath -Path $empty 2>&1 | Out-Null
        if ($LASTEXITCODE -ne 1) { Write-Host "SELFTEST FAIL: root without files gave exit $LASTEXITCODE, expected 1"; $failed++ }
        if ($failed) { exit 1 }
        Write-Host "self-test: OK ($($samples.Count) samples for $($rules.Count) rules reported by name, clean fixture exit 0, missing root and empty root exit 1)"
        exit 0
    }
    finally { Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue }
}

$repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
if (-not $Path) {
    $Path = @('crates', 'src-tauri/src', 'src-tauri/build.rs', 'src-tauri/tauri.conf.json', 'frontend/src',
        'Cargo.toml', 'Cargo.lock', 'src-tauri/Cargo.toml', 'frontend/package.json', 'frontend/package-lock.json') |
        ForEach-Object { Join-Path $repo $_ }
    foreach ($glob in 'frontend/*.config.*', 'src-tauri/capabilities/*.json') {
        $matched = @(Get-ChildItem -File (Join-Path $repo $glob) -ErrorAction SilentlyContinue)
        if (-not $matched) { Write-Error "scan root missing: $glob"; exit 1 }
        $Path += $matched.FullName
    }
}
$extensions = @('.toml', '.rs', '.ts', '.tsx', '.js', '.jsx', '.mjs', '.cjs', '.mts', '.ps1', '.psm1', '.cmd', '.bat', '.sh', '.nsi', '.wxs')

$files = foreach ($root in $Path) {
    if (-not (Test-Path $root)) { Write-Error "scan root missing: $root"; exit 1 }
    if (Test-Path $root -PathType Leaf) { Get-Item $root; continue } # explicitly named files are scanned whatever their type
    Get-ChildItem -Recurse -File $root |
        Where-Object { $extensions -contains $_.Extension -and $_.FullName -notmatch '[\\/]node_modules[\\/]' }
}
if (-not $files) { Write-Error 'no files scanned: check the scan roots'; exit 1 }

$hits = 0
foreach ($file in $files) {
    $n = 0
    foreach ($line in [System.IO.File]::ReadAllLines($file.FullName)) {
        $n++
        foreach ($r in $rules) {
            if ($line -cmatch $r.Regex) {
                Write-Host "$([System.IO.Path]::GetRelativePath($repo, $file.FullName)):${n}: $($r.Api) ($($r.Rule))"
                $hits++
            }
        }
    }
}
if ($hits) { Write-Error "forbidden APIs found: $hits"; exit 1 }
Write-Host "forbidden APIs: none ($(@($files).Count) files scanned)"
