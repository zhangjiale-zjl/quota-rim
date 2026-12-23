param(
    [string]$MsvcRoot = $env:VCToolsInstallDir,
    [switch]$Soak,
    [switch]$E2E
)

$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)

if (-not $env:CARGO_BUILD_JOBS) { $env:CARGO_BUILD_JOBS = '2' }
if (-not $env:RUST_TEST_THREADS) { $env:RUST_TEST_THREADS = '1' }
if ($Soak) { $env:QUOTA_RIM_SOAK = '1' }

# Optional standalone MSVC toolset for machines with a separate Windows SDK.
if ($MsvcRoot) {
    $sdk = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10'
    $version = Get-ChildItem "$sdk\Lib" -Directory |
        Where-Object { Test-Path "$($_.FullName)\um\x64\kernel32.lib" } |
        Sort-Object { [version]$_.Name } -Descending |
        Select-Object -First 1 -ExpandProperty Name
    $env:Path = "$MsvcRoot\bin\Hostx64\x64;$sdk\bin\$version\x64;$env:Path"
    $env:LIB = "$MsvcRoot\lib\x64;$sdk\Lib\$version\ucrt\x64;$sdk\Lib\$version\um\x64"
    $env:INCLUDE = "$MsvcRoot\include;$sdk\Include\$version\ucrt;$sdk\Include\$version\shared;$sdk\Include\$version\um;$sdk\Include\$version\winrt"
}

function Invoke-QuotaCheck([string]$Program, [string[]]$Arguments) {
    Write-Host ">>> $Program $Arguments"
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

if (-not (Test-Path 'node_modules\.bin\svelte-check.cmd') -or
    ($E2E -and -not (Test-Path 'node_modules\playwright-core\package.json'))) {
    Invoke-QuotaCheck npm @('ci')
}
Invoke-QuotaCheck node @('scripts/audit.mjs')
Invoke-QuotaCheck npm @('run', 'check')
Invoke-QuotaCheck npm @('test', '--', '--maxWorkers=2')
Invoke-QuotaCheck npm @('run', 'build')
Invoke-QuotaCheck cargo @('fmt', '--all', '--', '--check')
Invoke-QuotaCheck cargo @('clippy', '--locked', '--workspace', '--all-targets', '--', '-D', 'warnings')
Invoke-QuotaCheck cargo @('test', '--locked', '--workspace')
Invoke-QuotaCheck cargo @('build', '--locked', '--manifest-path', 'src-tauri/Cargo.toml')
if ($E2E) {
    Invoke-QuotaCheck node @('tests/desktop.cjs', '--skip-frontend')
}
