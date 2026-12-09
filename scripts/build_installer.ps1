$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

Write-Output "1/3 Validating JavaScript syntax..."
foreach ($js in @('assets\i18n.js', 'assets\app.js')) {
    node --check (Join-Path $root $js)
    if ($LASTEXITCODE -ne 0) { throw "Validation failed for $js" }
}

Write-Output "2/3 Running Rust tests and Release build..."
cargo test
if ($LASTEXITCODE -ne 0) { throw "Rust tests failed" }

cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }

$isccCandidates = @(
    @(
        (Get-Command iscc -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -ErrorAction SilentlyContinue),
        'C:\Program Files (x86)\Inno Setup 6\ISCC.exe',
        'C:\Program Files\Inno Setup 6\ISCC.exe',
        (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe')
    ) | Where-Object { $_ -and (Test-Path $_) }
)

if (-not $isccCandidates) {
    throw "ISCC.exe (Inno Setup 6) not found."
}

$iscc = $isccCandidates[0]
Write-Output "3/3 Building multi-language installer with $iscc..."
& $iscc (Join-Path $root 'installer\horus.iss')
if ($LASTEXITCODE -ne 0) { throw "Inno Setup compilation failed" }

Write-Output "BUILD_COMPLETE"
Get-ChildItem (Join-Path $root 'dist') | Select-Object Name, Length | Format-Table -AutoSize
