param([switch]$Test, [switch]$Live, [switch]$SkipBuild)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$env:Path = "C:\msys64\mingw64\bin;$PSScriptRoot\target\ffmpeg\bin;C:\msys64\ucrt64\bin;$env:Path"
New-Item -ItemType Directory -Force target, target/ffmpeg, target/release | Out-Null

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
Get-VerifiedFile 'https://github.com/yt-dlp/yt-dlp/releases/download/2026.12.12/yt-dlp.exe' target/yt-dlp.exe '4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6'

$dlls = 'avcodec-63','avformat-63','avutil-61','swresample-7','swscale-10'
foreach ($name in $dlls) { Copy-Item "target/ffmpeg/bin/$name.dll" target/release }
Copy-Item target/yt-dlp.exe target/release
if ($Test -or $Live) {
    if ($Live) { cargo test --locked --release -- --include-ignored } else { cargo test --locked --release }
    if ($LASTEXITCODE) { throw 'Tests failed' }
}
if (!$SkipBuild) {
    cargo build --locked --release
    if ($LASTEXITCODE) { throw 'Build failed' }
}
$dest = 'target/ReTube'
New-Item -ItemType Directory -Force $dest | Out-Null
foreach ($name in $dlls) { Copy-Item "target/release/$name.dll" $dest }
Copy-Item target/release/retube.exe, target/yt-dlp.exe, LICENSE-UnityManual.txt, README.md $dest
Copy-Item target/ffmpeg/LICENSE.txt "$dest/LICENSE-FFmpeg.txt"
Compress-Archive -Path $dest -DestinationPath target/ReTube-Windows-x64.zip -Force
Write-Output "Portable app: $PSScriptRoot\target\ReTube\retube.exe"
