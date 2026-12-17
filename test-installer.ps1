# Compile the same installer with redirected shortcut locations and no registry entry.
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
if (Test-Path target/test-install) { throw 'Existing test-install folder. Choose a clean workspace for this check.' }
./installer.ps1 -Sandbox
$arguments = '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /NOCLOSEAPPLICATIONS'
$p = Start-Process -FilePath "$PSScriptRoot/target/Ember-Installer-Test.exe" -ArgumentList $arguments -WindowStyle Hidden -PassThru -Wait
if ($p.ExitCode) { throw "Test install failed with $($p.ExitCode)" }
$root = "$PSScriptRoot\target\test-install"
$shell = New-Object -ComObject WScript.Shell
foreach ($dir in 'Programs','Desktop') {
    $link = "$root\$dir\Ember.lnk"
    if (!(Test-Path $link) -or $shell.CreateShortcut($link).TargetPath -ne "$root\Ember\ember.exe") {
        throw "Invalid $dir shortcut"
    }
}
$members = tar.exe -tf target/Ember-Windows-x64.zip
if ($LASTEXITCODE) { throw 'Archive list failed' }
foreach ($member in $members) {
    if ((Get-FileHash "$root/$member").Hash -ne (Get-FileHash "target/$member").Hash) { throw "Invalid installed file $member" }
}
Write-Output "Verified $($members.Count) installed files and both shortcuts"
$p = Start-Process -FilePath "$root/Ember/unins000.exe" -ArgumentList $arguments -WindowStyle Hidden -PassThru -Wait
if ($p.ExitCode) { throw "Test uninstall failed with $($p.ExitCode)" }
foreach ($file in 'Programs/Ember.lnk','Desktop/Ember.lnk','Ember/ember.exe') {
    if (Test-Path "$root/$file") { throw "Uninstall left $file" }
}
foreach ($dir in 'Programs','Desktop','Ember','.') {
    $path = Join-Path $root $dir
    if ((Test-Path $path) -and !(Get-ChildItem -Force -LiteralPath $path)) { [IO.Directory]::Delete($path) }
}
Write-Output 'Verified shortcut and application removal'
