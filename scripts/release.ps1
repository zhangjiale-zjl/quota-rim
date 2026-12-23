$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)
$target = 'x86_64-pc-windows-msvc'
if ((rustc -vV) -notcontains "host: $target") { throw "Expected the $target Rust toolchain" }
if (-not $env:CARGO_BUILD_JOBS) { $env:CARGO_BUILD_JOBS = '2' }
$version = (Get-Content -LiteralPath 'package.json' -Raw -Encoding UTF8 | ConvertFrom-Json).version
$config = Get-Content -LiteralPath 'src-tauri/tauri.conf.json' -Raw -Encoding UTF8 | ConvertFrom-Json
if ($version -ne $config.version) { throw 'Tauri and npm versions must match' }
$metadata = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
if ($LASTEXITCODE -ne 0 -or !$metadata -or ($metadata.packages | Where-Object { $_.version -ne $version })) {
    throw 'Rust and npm versions must match'
}

node scripts/release-notices.mjs
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$env:CARGO_PROFILE_RELEASE_STRIP = 'symbols'
$flags = @("--remap-path-prefix=$env:USERPROFILE=/build/user", "--remap-path-prefix=$PWD=/build/quota-rim")
if ($env:CARGO_ENCODED_RUSTFLAGS) { $flags += $env:CARGO_ENCODED_RUSTFLAGS -split [char]31 }
elseif ($env:RUSTFLAGS) { $flags += $env:RUSTFLAGS.Trim() -split '\s+' }
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
npm run tauri -- build --ci --bundles nsis --config src-tauri/tauri.release.conf.json -- --locked
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$targetDir = Join-Path $metadata.target_directory 'release'
$exe = Join-Path $targetDir 'quota-rim.exe'
$setup = Join-Path $targetDir "bundle/nsis/QuotaRim_${version}_x64-setup.exe"
$base = "QuotaRim-v$version-windows-x64"
$out = Join-Path $PWD 'output/release'
$portable = Join-Path $out "$base.zip"
$installer = Join-Path $out "$base-setup.exe"
Copy-Item -LiteralPath $setup -Destination $installer -Force
Compress-Archive -LiteralPath $exe, 'LICENSE', "$out/THIRD-PARTY-NOTICES.txt" -DestinationPath $portable -Force
$sums = foreach ($asset in @($installer, $portable)) {
    $hash = (Get-FileHash -LiteralPath $asset -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $([IO.Path]::GetFileName($asset))"
}
Set-Content -LiteralPath "$out/SHA256SUMS.txt" -Value $sums -Encoding ascii
Write-Output $sums
