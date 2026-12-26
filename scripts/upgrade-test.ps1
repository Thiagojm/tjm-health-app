# Two-build upgrade test (plan Phase 5, step 4).
#
# Builds the app twice into an output folder:
#   N   = the current code, as is;
#   N+1 = the same code with the next patch method version, one rule fragment
#         changed (method/rules/core.md), one template changed
#         (templates/visit.md), and one reference row changed plus one added
#         (reference/analytes.csv).
# The edited files are restored byte for byte at the end, even on failure.
#
# Then, by hand:
#   1. Run N\tjm-health-app.exe and create a new record in an empty test folder.
#   2. Close it. In the record, edit AGENTS.md (add a line at the end), the
#      end of templates/visit.md, and one row of reference/analytes.csv.
#   3. Run N1\tjm-health-app.exe and open the same record.
#   4. Click "Revisar atualização", review the preview, apply, and check that
#      your edits survived and .health/backups/<timestamp>/ exists.
#
# Usage (from the repository root):
#   powershell -ExecutionPolicy Bypass -File scripts\upgrade-test.ps1 [-Out <folder>]

param(
    [string]$Out = (Join-Path $env:TEMP "tjm-health-upgrade-test")
)

$ErrorActionPreference = "Stop"
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo

$edited = @(
    "crates/hr-core/Cargo.toml",
    "Cargo.lock",
    "method/rules/core.md",
    "method/locales/pt-BR/templates/visit.md",
    "method/reference/analytes.csv"
)

function Build-Into([string]$dest) {
    Push-Location (Join-Path $repo "app")
    try {
        npx tauri build --debug --no-bundle
        if ($LASTEXITCODE -ne 0) { throw "tauri build failed" }
    } finally { Pop-Location }
    cargo build -p hr-core --bin hr-validate
    if ($LASTEXITCODE -ne 0) { throw "validator build failed" }
    New-Item -ItemType Directory -Force $dest | Out-Null
    foreach ($exe in "tjm-health-app.exe", "hr-validate.exe") {
        Copy-Item (Join-Path $repo "target/debug/$exe") $dest -Force
    }
}

function Set-Utf8([string]$path, [string]$text) {
    [System.IO.File]::WriteAllText((Join-Path $repo $path), $text, (New-Object System.Text.UTF8Encoding $false))
}

function Get-Utf8([string]$path) {
    [System.IO.File]::ReadAllText((Join-Path $repo $path))
}

Build-Into (Join-Path $Out "N")

if ((Get-Utf8 "crates/hr-core/Cargo.toml") -notmatch '(?m)^version = "(\d+)\.(\d+)\.(\d+)"') { throw "hr-core version not found" }
$current = "$($Matches[1]).$($Matches[2]).$($Matches[3])"
$next = "$($Matches[1]).$($Matches[2]).$([int]$Matches[3] + 1)"

$saved = @{}
foreach ($f in $edited) { $saved[$f] = [System.IO.File]::ReadAllBytes((Join-Path $repo $f)) }
try {
    $toml = Get-Utf8 "crates/hr-core/Cargo.toml"
    Set-Utf8 "crates/hr-core/Cargo.toml" ($toml -replace '(?m)^version = "[\d.]+"', "version = `"$next`"")
    Set-Utf8 "method/rules/core.md" ((Get-Utf8 "method/rules/core.md") + "`n- (Upgrade test) Rule added in method $next.`n")
    Set-Utf8 "method/locales/pt-BR/templates/visit.md" ((Get-Utf8 "method/locales/pt-BR/templates/visit.md") + "`n## Novo campo (teste de atualização)`n")
    $csv = (Get-Utf8 "method/reference/analytes.csv") -replace "(?m)^hemoglobin,Hemoglobina,Hb\|Hgb,", "hemoglobin,Hemoglobina,Hb|Hgb|HGB,"
    Set-Utf8 "method/reference/analytes.csv" ($csv + "upgrade_test,Analito de teste,,mg/dL,other,`n")
    Build-Into (Join-Path $Out "N1")
} finally {
    foreach ($f in $edited) { [System.IO.File]::WriteAllBytes((Join-Path $repo $f), $saved[$f]) }
}

Write-Host ""
Write-Host "Builds ready:"
Write-Host "  N   (method $current): $(Join-Path $Out 'N\tjm-health-app.exe')"
Write-Host "  N+1 (method $next): $(Join-Path $Out 'N1\tjm-health-app.exe')"
