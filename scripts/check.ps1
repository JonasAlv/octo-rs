$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $RootDir

cargo fmt --check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo clippy --locked --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo test --locked
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$IcedMatches = Get-ChildItem -Path "src\core", "src\platform" -Recurse -Filter "*.rs" |
    Select-String -Pattern "iced"
if ($IcedMatches) {
    Write-Error "ERROR: 'iced' import/reference found in UI-free backend (src/core or src/platform):"
    $IcedMatches | ForEach-Object { Write-Host "$($_.Path):$($_.LineNumber):$($_.Line)" }
    exit 1
}

Write-Host "All checks passed."
