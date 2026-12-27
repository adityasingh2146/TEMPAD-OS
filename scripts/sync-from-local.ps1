# Copies debloat backup files from Documents\tempad-backup into this repo's debloat/ folder.
# Also checks whether tempad-pc/src/main.rs still contains a placeholder or real serial.

param(
    [string]$BackupDir = "$env:USERPROFILE\Documents\tempad-backup"
)

$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
$DebloatDst = Join-Path $RepoRoot "debloat"
New-Item -ItemType Directory -Force -Path $DebloatDst | Out-Null

foreach ($name in @("blocked_packages.txt", "undo_debloat.ps1")) {
    $src = Join-Path $BackupDir $name
    if (Test-Path $src) {
        Copy-Item $src -Destination $DebloatDst -Force
        Write-Host "Copied $name -> debloat\$name"
    } else {
        Write-Warning "Not found: $src"
    }
}

$MainRs = Join-Path $RepoRoot "tempad-pc\src\main.rs"
if (Test-Path $MainRs) {
    $content = Get-Content $MainRs -Raw
    if ($content -match "REPLACE_WITH_TABLET_SERIAL") {
        Write-Host "tempad-pc/src/main.rs uses placeholder TABLET_SERIAL (safe for public GitHub)."
    } else {
        Write-Warning "tempad-pc/src/main.rs has a non-placeholder TABLET_SERIAL. Keep repo private or scrub before pushing."
    }
    if ($content -match "TVA-TEMPAD-KEY-2026-CHANGE-ME") {
        Write-Warning "Rotate SHARED_SECRET in both TemPadData.java and main.rs if using a sensitive setup."
    }
}

Write-Host "Never commit debug.keystore, *.apk, *.exe, build/, or target/."
