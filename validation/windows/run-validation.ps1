# AnovaCraft validation run for Windows: the Windows counterpart of
# validation/run-all.sh, using test programs that were built in advance
# (scripts/build-windows-validation-kit.sh), so no Rust is needed here.
#
# Usage: extract the kit so that this file is at
#   C:\AnovaCraftValidation\run-validation.ps1
# (any drive letter works) and double-click run-validation.cmd, or run
#   powershell -ExecutionPolicy Bypass -File C:\AnovaCraftValidation\run-validation.ps1
#
# Needs Python 3 (standard library only): https://www.python.org/downloads/
# or `winget install Python.Python.3.13`.
#
# Writes validation\results\<version>-windows-x86_64\ inside the kit and a
# zip of the results on the Desktop, to send back for the validation study.
# Exits with 1 when a test or a recorded check fails.
#
# -AfterTests (run-validation-after-tests.cmd) keeps the engine tests of an
# earlier run in validation\results and repeats only the steps after them.

param([switch]$AfterTests)
$ErrorActionPreference = 'Continue'
$root = $PSScriptRoot
Set-Location $root

# The tests were built with their data at \AnovaCraftValidation on the
# current drive, so the kit must sit exactly there.
if ((Split-Path -Leaf $root) -ne 'AnovaCraftValidation' -or (Split-Path -Parent $root) -notmatch '^[A-Za-z]:\\?$') {
    Write-Host "This folder must be at the top of a drive, named AnovaCraftValidation (for example C:\AnovaCraftValidation)." -ForegroundColor Red
    Write-Host "It is at $root. Move it there and run this again."
    exit 1
}

# The kit comes in several zips that all extract into this folder; check that
# every program is here before starting.
# Windows PowerShell 5.1 passes a parsed JSON array down the pipeline as one
# object, so loop over it explicitly.
$missing = @()
foreach ($t in (Get-Content (Join-Path $root 'tests.json') -Raw | ConvertFrom-Json)) {
    if (-not (Test-Path (Join-Path $root $t.exe))) { $missing += $t }
}
if ($missing.Count -gt 0 -or -not (Test-Path (Join-Path $root 'AnovaCraft.exe'))) {
    Write-Host "$($missing.Count) test programs are missing. Extract every part of the kit (part1-of-N ... partN-of-N) into the same drive, so they all land in $root." -ForegroundColor Red
    exit 1
}
# Files from a downloaded zip carry a "from the internet" mark; clear it so
# Windows does not stop the test programs.
Get-ChildItem -Path $root -Recurse -File | Unblock-File -ErrorAction SilentlyContinue

# Python 3: the launcher (py -3) first, then python3 / python.
# The interpreter's own path (sys.executable) is used from then on, so every
# step starts the same python.exe directly.
$py = $null
foreach ($c in @(@('py', '-3'), @('python3'), @('python'))) {
    $cmd = Get-Command $c[0] -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($cmd -and $cmd.Path -notmatch 'WindowsApps') {
        $launch = @($c | Select-Object -Skip 1)
        $found = & $cmd.Path @launch -c 'import sys; print(sys.version_info[0], sys.executable)' 2>$null |
            Select-Object -First 1
        if ($found -match '^3 (.+)$' -and (Test-Path $Matches[1])) { $py = $Matches[1].Trim(); break }
    }
}
if (-not $py) {
    Write-Host 'Python 3 is needed (standard library only). Install it from https://www.python.org/downloads/' -ForegroundColor Red
    Write-Host '(tick "Add python.exe to PATH") or run: winget install Python.Python.3.13 ; then run this again.'
    exit 1
}
# -X utf8: the scripts print and write UTF-8 whatever the console's code page.
function Py { & $py -I -X utf8 @args }
# Run a program with its output written byte for byte to files (PowerShell's
# own redirection re-encodes text); returns the exit code.
function Run-To([string]$exe, [string[]]$argList, [string]$stdout, [string]$stderr, [string]$dir) {
    $p = @{ FilePath = $exe; NoNewWindow = $true; Wait = $true; PassThru = $true; WorkingDirectory = $dir
            RedirectStandardOutput = $stdout; RedirectStandardError = $stderr }
    if ($argList.Count -gt 0) { $p.ArgumentList = $argList }
    return (Start-Process @p).ExitCode
}
function Py-To([string]$stdout, [string[]]$argList) {
    $all = @('-I', '-X', 'utf8') + $argList
    $code = Run-To $py $all $stdout "$stdout.err" $root
    if ((Test-Path "$stdout.err") -and (Get-Item "$stdout.err").Length -eq 0) { Remove-Item "$stdout.err" }
    return $code
}

$build = Get-Content (Join-Path $root 'build-info.json') -Raw | ConvertFrom-Json
$version = $build.version
$platform = 'windows-x86_64'
$out = Join-Path $root "validation\results\$version-$platform"
$logs = Join-Path $out 'logs'
$records = Join-Path $out 'records.jsonl'
if ($AfterTests) {
    if (-not (Test-Path $records)) {
        Write-Host "No earlier run in ${out}: run run-validation.cmd instead." -ForegroundColor Red
        exit 1
    }
    # Keep the engine tests' records; the steps below write the rest again.
    $keepFile = Join-Path $out 'keep-engine-records.py'
    [System.IO.File]::WriteAllText($keepFile, @'
import json, sys
path = sys.argv[1]
with open(path, encoding="utf-8") as f:
    lines = [l for l in f if json.loads(l)["source"].startswith("crates/")]
with open(path, "w", encoding="utf-8", newline="\n") as f:
    f.writelines(lines)
print(len(lines), "engine test records kept")
'@)
    Py $keepFile $records
    Remove-Item $keepFile
    Remove-Item -Recurse -Force -ErrorAction SilentlyContinue (Join-Path $out 'blackbox-full'), (Join-Path $out 'blackbox-results.csv')
} else {
    if (Test-Path $out) { Remove-Item -Recurse -Force $out }
    New-Item -ItemType Directory -Force -Path $logs | Out-Null
    New-Item -ItemType File -Force -Path $records | Out-Null
}
$status = 0
$started = Get-Date

Write-Host "AnovaCraft $version validation on Windows ($($build.commit)); results in $out"
$tests = Get-Content (Join-Path $root 'tests.json') -Raw | ConvertFrom-Json
$failedTests = @()
if ($AfterTests) {
    Write-Host '== Engine tests: kept from the earlier run'
    foreach ($t in $tests) {
        $log = Join-Path $logs ("{0}-{1}.txt" -f $t.package, $t.name)
        if (-not (Test-Path $log) -or (Select-String -Quiet -Path $log -Pattern '^test result: FAILED') -or
            -not (Select-String -Quiet -Path $log -Pattern '^test result: ok')) {
            $status = 1
            $failedTests += "$($t.package) $($t.name)"
        }
    }
    Write-Host ("  {0} of {1} test programs passed" -f ($tests.Count - $failedTests.Count), $tests.Count)
    $tests = @()
} else {
    Write-Host '== Engine tests (recording every reference comparison)'
}
$env:ANOVACRAFT_VALIDATION_OUT = $records
$env:RUST_BACKTRACE = '1'
$i = 0
foreach ($t in $tests) {
    $i++
    $exe = Join-Path $root $t.exe
    $log = Join-Path $logs ("{0}-{1}.txt" -f $t.package, $t.name)
    Write-Host ("[{0}/{1}] {2} {3}" -f $i, $tests.Count, $t.package, $t.name) -NoNewline
    $code = Run-To $exe @() $log "$log.stderr.txt" (Join-Path $root $t.cwd)
    $summary = Select-String -Path $log -Pattern '^test result:' | Select-Object -Last 1
    if ($code -ne 0) {
        $status = 1
        $failedTests += "$($t.package) $($t.name)"
        Write-Host '  FAILED' -ForegroundColor Red
    } else {
        Write-Host ("  " + ($summary.Line -replace '^test result: ', '' -replace ';.*', ''))
    }
}
Remove-Item Env:\ANOVACRAFT_VALIDATION_OUT

Write-Host '== Black-box suite inside the app executable (AnovaCraft.exe --run-script)'
$runner = Join-Path $root 'AnovaCraft.exe'
$appSha = (Get-FileHash -Algorithm SHA256 $runner).Hash.ToLower()
Write-Host "   AnovaCraft.exe SHA-256 $appSha"
$bb = Join-Path $root 'blackbox-validation'
# The committed copy is moved aside first, so if this run cannot save, no
# results file exists and the audit fails instead of reading the old one.
Move-Item -Force (Join-Path $bb 'AnovaCraft_Full_Validation.csv') (Join-Path $out '.committed-blackbox.csv')
if ((Run-To $runner @('--run-script', 'anovacraft_validate_all.rhai') (Join-Path $logs 'blackbox-run.txt') (Join-Path $logs 'blackbox-run.err.txt') $bb) -ne 0) { $status = 1 }
if (Test-Path (Join-Path $bb 'AnovaCraft_Full_Validation.csv')) {
    Move-Item -Force (Join-Path $bb 'AnovaCraft_Full_Validation.csv') (Join-Path $out 'blackbox-results.csv')
} else { $status = 1 }
Move-Item -Force (Join-Path $out '.committed-blackbox.csv') (Join-Path $bb 'AnovaCraft_Full_Validation.csv')
if ((Py-To (Join-Path $out 'blackbox-audit.txt') @((Join-Path $bb 'audit_all.py'), (Join-Path $out 'blackbox-results.csv'), '--records', $records)) -ne 0) { $status = 1 }
Get-Content (Join-Path $out 'blackbox-audit.txt') -Tail 3
if (-not (Select-String -Quiet -Path (Join-Path $out 'blackbox-audit.txt') -Pattern ' 0 FAIL/ERROR \| 0 MISSING')) { $status = 1 }

Write-Host '== Black-box suite again, report numbers at full precision'
$full = Join-Path $out 'blackbox-full'
New-Item -ItemType Directory -Force -Path $full | Out-Null
$script = "try { full_precision(true); } catch { }`n" + (Get-Content (Join-Path $bb 'anovacraft_validate_all.rhai') -Raw)
[System.IO.File]::WriteAllText((Join-Path $full 'anovacraft_validate_all.rhai'), $script)
if ((Run-To $runner @('--run-script', 'anovacraft_validate_all.rhai') (Join-Path $full 'run.txt') (Join-Path $full 'run.err.txt') $full) -ne 0) { $status = 1 }
if ((Py-To (Join-Path $out 'blackbox-full-audit.txt') @((Join-Path $bb 'audit_all.py'), (Join-Path $full 'AnovaCraft_Full_Validation.csv'), '--full-precision', '--records', $records)) -ne 0) { $status = 1 }
Get-Content (Join-Path $out 'blackbox-full-audit.txt') -Tail 3
if (-not (Select-String -Quiet -Path (Join-Path $out 'blackbox-full-audit.txt') -Pattern ' 0 FAIL/ERROR \| 0 MISSING')) { $status = 1 }

Write-Host '== Second references for the black-box oracles'
Py (Join-Path $root 'validation\second-reference\compare.py') --records $records --markdown (Join-Path $out 'second-reference.md')
if ($LASTEXITCODE -ne 0) { $status = 1 }

Write-Host '== Summary'
if ((Py-To (Join-Path $out 'registry.json') @((Join-Path $root 'validation\tools\registry.py'), (Join-Path $root 'docs\validation.md'))) -ne 0) { $status = 1 }
$os = (Get-CimInstance Win32_OperatingSystem -ErrorAction SilentlyContinue)
$cpu = (Get-CimInstance Win32_Processor -ErrorAction SilentlyContinue | Select-Object -First 1).Name
$envCode = @'
import json, sys, datetime, platform
path, version, commit, rustc, os_name, cpu, app_sha256 = sys.argv[1:]
json.dump({
    "version": version, "commit": commit, "platform": "windows-x86_64", "rustc": rustc,
    "python": platform.python_version(), "date": datetime.date.today().isoformat(),
    "scope": "full", "os": os_name, "cpu": cpu,
    "build": "cross-compiled for x86_64-pc-windows-gnu; tests run from the prebuilt validation kit",
    "profile": "dist", "app": "AnovaCraft.exe", "app_sha256": app_sha256,
}, open(path, "w"), indent=1)
'@
$envFile = Join-Path $out 'environment.py'
[System.IO.File]::WriteAllText($envFile, $envCode)
Py $envFile (Join-Path $out 'environment.json') $version $build.commit $build.rustc "$($os.Caption) $($os.Version)" "$cpu" $appSha
Remove-Item $envFile
Py (Join-Path $root 'validation\tools\summarize.py') $out
if ($LASTEXITCODE -ne 0) { $status = 1 }

Write-Host '== Packing the results'
$pack = Join-Path $env:TEMP "anovacraft-$version-$platform"
if (Test-Path $pack) { Remove-Item -Recurse -Force $pack }
New-Item -ItemType Directory -Force -Path $pack | Out-Null
foreach ($f in 'summary.json', 'summary.md', 'environment.json', 'rng-battery.tsv', 'rng-draws.tsv', 'second-reference.md',
               'blackbox-audit.txt', 'blackbox-full-audit.txt') {
    $p = Join-Path $out $f
    if (Test-Path $p) { Copy-Item $p $pack }
}
Py -c "import gzip, shutil, sys; shutil.copyfileobj(open(sys.argv[1], 'rb'), gzip.open(sys.argv[2], 'wb', 9))" $records (Join-Path $pack 'records.jsonl.gz')
Copy-Item -Recurse $logs (Join-Path $pack 'logs')
$desktop = [Environment]::GetFolderPath('Desktop')
$zip = Join-Path $desktop "AnovaCraft-$version-$platform-validation-results.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path (Join-Path $pack '*') -DestinationPath $zip
Remove-Item -Recurse -Force $pack

$minutes = [math]::Round(((Get-Date) - $started).TotalMinutes, 1)
Write-Host ''
Get-Content (Join-Path $out 'summary.md') -TotalCount 5 | Select-Object -Last 1
if ($failedTests.Count -gt 0) {
    Write-Host 'Test programs that failed (their output is in the logs folder of the zip):' -ForegroundColor Red
    $failedTests | ForEach-Object { Write-Host "  $_" }
}
Write-Host "Finished in $minutes minutes. Send this file back for the validation study:"
Write-Host "  $zip" -ForegroundColor Green
exit $status
