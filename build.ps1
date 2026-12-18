param([switch]$Test, [switch]$Live, [switch]$SkipBuild, [switch]$Public, [ValidatePattern('^[A-Za-z0-9_-]+$')][string]$Package = 'Ember')
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$env:Path = "C:\msys64\mingw64\bin;$PSScriptRoot\target\ffmpeg\bin;C:\msys64\ucrt64\bin;$env:Path"
New-Item -ItemType Directory -Force target, target/ffmpeg, target/release | Out-Null

if ($Public) {
    if ($SkipBuild) { throw 'Public builds must compile from source' }
    if ($env:CARGO_ENCODED_RUSTFLAGS -or $env:RUSTFLAGS) { throw 'Run the public build from a shell without custom compiler flags' }
    # Avoid embedding paths to the developer profile in Rust panic messages.
    $flags = @("--remap-path-prefix=$HOME=/home", "--remap-path-prefix=$PSScriptRoot=/src")
    $publicFlags = $flags -join [char]31
}

function Get-VerifiedFile($Url, $Destination, $Digest) {
    if (!(Test-Path $Destination) -or (Get-FileHash $Destination).Hash -ne $Digest) {
        curl.exe -fLSs --retry 2 $Url -o "$Destination.part"
        if ($LASTEXITCODE -or (Get-FileHash "$Destination.part").Hash -ne $Digest) {
            throw "Download or SHA256 verification failed for $Destination"
        }
        Move-Item -Force -LiteralPath "$Destination.part" -Destination $Destination
    }
}

$ffmpegUrl = 'https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download/autobuild-2026-12-16-13-58/ffmpeg-n9.1-53-gc00b149001-win64-lgpl-shared-9.1.zip'
$ffmpegHash = 'fece908bfa11802a2feaceb4604111f794d55c3635fe80cfac0fee4c1565ca94'
Get-VerifiedFile $ffmpegUrl target/ffmpeg-sdk.zip $ffmpegHash
if (!(Test-Path target/ffmpeg/sdk.sha256) -or (Get-Content target/ffmpeg/sdk.sha256) -ne $ffmpegHash) {
    tar.exe -xf target/ffmpeg-sdk.zip -C target/ffmpeg --strip-components 1
    if ($LASTEXITCODE) { throw 'FFmpeg extraction failed' }
    Set-Content target/ffmpeg/sdk.sha256 $ffmpegHash
}
Get-VerifiedFile 'https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/yt-dlp_win.zip' target/yt-dlp_win.zip '838224680e56894d2873fad6441c29a6f52641d96f7ecfd03dd3c799be53a9d7'
function Install-ResolverFiles($Folder) {
    New-Item -ItemType Directory -Force "$Folder/resolver" | Out-Null
    tar.exe -xf target/yt-dlp_win.zip -C "$Folder/resolver"
    if ($LASTEXITCODE) { throw 'Resolver extraction failed' }
}
Install-ResolverFiles target

$dlls = 'avcodec-63','avformat-63','avutil-61','swresample-7','swscale-10','avdevice-63','avfilter-12'
Copy-Item target/ffmpeg/bin/ffmpeg.exe target/release
foreach ($name in $dlls) {
    $source = "target/ffmpeg/bin/$name.dll"
    $local = "target/release/$name.dll"
    if (!(Test-Path $local) -or (Get-FileHash $source).Hash -ne (Get-FileHash $local).Hash) {
        Copy-Item $source $local
    }
}
Install-ResolverFiles target/release
try {
    if ($Public) { $env:CARGO_ENCODED_RUSTFLAGS = $publicFlags }
    if ($Test -or $Live) {
        if ($Live) { cargo test --locked --release -- --include-ignored } else { cargo test --locked --release }
        if ($LASTEXITCODE) { throw 'Tests failed' }
    }
    if (!$SkipBuild) {
        cargo build --locked --release
        if ($LASTEXITCODE) { throw 'Build failed' }
    }
} finally {
    if ($Public) { $env:CARGO_ENCODED_RUSTFLAGS = $null }
}
if ($Public) {
    $binary = [Text.Encoding]::UTF8.GetString([IO.File]::ReadAllBytes("$PSScriptRoot/target/release/ember.exe"))
    if ($binary.Replace('/', '\').Contains($HOME, [StringComparison]::OrdinalIgnoreCase)) {
        throw 'The executable still contains a local profile path'
    }
}
Get-VerifiedFile 'https://raw.githubusercontent.com/yt-dlp/yt-dlp/2026.12.12/LICENSE' target/yt-dlp-LICENSE.txt '7e12e5df4bae12cb21581ba157ced20e1986a0508dd10d0e8a4ab9a4cf94e85c'
$dest = "target/$Package"
$archive = "target/$Package-Windows-x64.zip"
New-Item -ItemType Directory -Force $dest | Out-Null
foreach ($name in $dlls) { Copy-Item "target/release/$name.dll" $dest }
Install-ResolverFiles $dest
Copy-Item target/ffmpeg/bin/ffmpeg.exe $dest
Copy-Item target/release/ember.exe, LICENSE, NOTICE, LICENSE-UnityManual.txt, README.md $dest
New-Item -ItemType Directory -Force "$dest/docs" | Out-Null
Copy-Item docs/icon.png, docs/RELEASING.md "$dest/docs"
Copy-Item CONTRIBUTING.md, SECURITY.md $dest
Copy-Item target/ffmpeg/LICENSE.txt "$dest/LICENSE-FFmpeg.txt"
Copy-Item target/yt-dlp-LICENSE.txt "$dest/LICENSE-yt-dlp-source.txt"
& "$PSScriptRoot/notices.ps1" -Destination "$PSScriptRoot/$dest/THIRD-PARTY.txt"
# Only archive files from the manifest, even if the output folder contains local files.
$files = @('ember.exe','LICENSE','NOTICE','LICENSE-UnityManual.txt','README.md','docs/icon.png','docs/RELEASING.md','CONTRIBUTING.md','SECURITY.md','LICENSE-FFmpeg.txt','LICENSE-yt-dlp-source.txt','THIRD-PARTY.txt')
$files += $dlls | ForEach-Object { "$_.dll" }
$files += 'ffmpeg.exe'
$resolverFiles = tar.exe -tf target/yt-dlp_win.zip
if ($LASTEXITCODE) { throw 'Could not read the resolver manifest' }
$files += $resolverFiles | Where-Object { !$_.EndsWith('/') } | ForEach-Object { "resolver/$_" }
$paths = $files | ForEach-Object { "$Package/$_" }
tar.exe -a -cf $archive -C target @paths
if ($LASTEXITCODE) { throw 'Packaging failed' }
$hash = (Get-FileHash $archive).Hash.ToLowerInvariant()
"$hash  $(Split-Path -Leaf $archive)" | Set-Content -Encoding ascii "$archive.sha256"
Write-Output "Portable app: $PSScriptRoot/$dest/ember.exe"
