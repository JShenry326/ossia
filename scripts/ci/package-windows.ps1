# Run in the dedicated account's verified main checkout, without a Check snapshot.
$ErrorActionPreference = 'Stop'
if ($env:TAG -cnotmatch '^v[0-9]+\.[0-9]+\.[0-9]+(-beta\.[0-9]+)?$' -or
    $env:SHA -cnotmatch '^[a-f0-9]{40}$' -or (git rev-parse HEAD) -cne $env:SHA) {
    throw 'Unexpected release identity'
}
if ((Test-Path target) -or (Test-Path artifacts) -or $env:CARGO_TARGET_DIR) {
    throw 'Expected a fresh release checkout'
}

# The installers validate both archives against the source locks.
$engine = Get-Content vendor/ENGINE.lock -Raw | ConvertFrom-Json
$docs = Get-Content vendor/DOCS.lock -Raw | ConvertFrom-Json
# Fixed slots bound the cache even across LilyPond upgrades.
$cache = 'D:\oci\cache\dist'
$archives = @{ 'engine.zip' = $engine.targets.'mingw-x86_64'.archive; 'docs.tar.xz' = $docs }
New-Item $cache -ItemType Directory -Force | Out-Null
New-Item vendor/dist -ItemType Directory -Force | Out-Null
foreach ($slot in $archives.Keys) {
    $archive = $archives[$slot]
    $file = Join-Path $cache $slot
    if ((Test-Path $file) -and (Get-FileHash $file).Hash -eq $archive.sha256) {
        Copy-Item $file (Join-Path vendor/dist $archive.file)
    }
}
pnpm.cmd install --frozen-lockfile
if ($LASTEXITCODE) { throw 'Dependency installation failed' }
$releaseCache = 'D:\oci\cache\release'
node scripts/ci/release-cache.mjs prepare $releaseCache
if ($LASTEXITCODE) { throw 'Release cache preparation failed' }
node scripts/engine/engine.mjs install --target=mingw-x86_64 --download --skip-native
if ($LASTEXITCODE) { throw 'Engine installation failed' }
foreach ($slot in $archives.Keys) {
    $archive = $archives[$slot]
    $file = Join-Path vendor/dist $archive.file
    if ($slot -eq 'docs.tar.xz' -and !(Test-Path $file)) { continue }
    if ((Get-FileHash $file).Hash -ne $archive.sha256) { throw 'Unexpected archive' }
    Copy-Item $file (Join-Path $cache $slot) -Force
}

pnpm.cmd package --target=mingw-x86_64 "--release-tag=$env:TAG"
if ($LASTEXITCODE) { throw 'Windows packaging or installed-payload verification failed' }

$dir = 'artifacts/windows-x86_64'
$name = "Ossia_$($env:TAG.Substring(1))_x64-setup.exe"
$installer = Join-Path $dir $name
$digest = (Get-FileHash $installer).Hash.ToLowerInvariant()
if ((Get-Content "$dir/SHA256SUMS" -Raw).TrimEnd() -cne "$digest  $name") {
    throw 'Installer checksum mismatch'
}
New-Item artifacts/candidates -ItemType Directory | Out-Null
Copy-Item $installer, "$dir/SHA256SUMS" artifacts/candidates

node scripts/ci/release-cache.mjs save $releaseCache
if ($LASTEXITCODE) { throw 'Release cache save failed' }
