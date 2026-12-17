# Package only the verified portable archive. Never include arbitrary output-folder files.
param([switch]$Sandbox)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$archive = 'target/Ember-Windows-x64.zip'
if ((Get-FileHash $archive).Hash -ne (Get-Content "$archive.sha256").Split(' ')[0]) {
    throw 'Portable archive hash mismatch'
}
$compiler = 'target/inno-full/tools/ISCC.exe'
$tools = 'target/iscc-full.zip'
$expected = 'F780898E402FF80612CC8D9FCB8C6E02932BD1CB4C900FFDAA31F9341CFB49F4'
if (!(Test-Path $tools) -or (Get-FileHash $tools).Hash -ne $expected) {
    curl.exe -fsSL --retry 3 --retry-all-errors https://api.nuget.org/v3-flatcontainer/tools.innosetup/6.7.3/tools.innosetup.6.7.3.nupkg -o $tools
    if ($LASTEXITCODE -or (Get-FileHash $tools).Hash -ne $expected) { throw 'Compiler download or verification failed' }
}
New-Item -ItemType Directory -Force target/inno-full | Out-Null
tar.exe -xf $tools -C target/inno-full
if ($LASTEXITCODE) { throw 'Compiler extraction failed' }
$icon = Get-ChildItem target/release/build -Recurse -Filter ember.ico | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (!$icon) { throw 'Build Ember before packaging' }
Copy-Item -LiteralPath $icon.FullName -Destination target/setup-icon.ico
$stage = "target/stage-$([guid]::NewGuid())"
New-Item -ItemType Directory $stage | Out-Null
try {
    tar.exe -xf $archive -C $stage
    if ($LASTEXITCODE) { throw 'Archive extraction failed' }
    if ((Get-FileHash "$stage/Ember/ember.exe").Hash -ne (Get-FileHash target/Ember/ember.exe).Hash) { throw 'Executable mismatch' }
    $options = @('/Q', "/DStage=$stage")
    $name = 'Ember-Setup-x64.exe'
    if ($Sandbox) {
        $options += '/DSandbox'
        $name = 'Ember-Installer-Test.exe'
    }
    & $compiler @options installer.iss
    if ($LASTEXITCODE) { throw 'Installer compilation failed' }
} finally {
    # The staging directory was created by this invocation and holds only the package.
    $parent = (Resolve-Path -LiteralPath target).Path
    $resolved = (Resolve-Path -LiteralPath $stage).Path
    if ((Split-Path -Parent $resolved) -eq $parent -and (Split-Path -Leaf $resolved) -match '^stage-[0-9a-f-]{36}$') {
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
}
$hash = (Get-FileHash "target/$name").Hash.ToLowerInvariant()
"$hash  $name" | Set-Content -Encoding ascii "target/$name.sha256"
Write-Output "Created target/$name"
