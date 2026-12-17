# Produce an inventory from the locked Windows dependency graph without exposing
# the local cargo registry or workspace paths in the distributed file.
param([Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference = 'Stop'
$graph = cargo metadata --locked --offline --format-version 1 --filter-platform x86_64-pc-windows-gnu | ConvertFrom-Json
if ($LASTEXITCODE) { throw 'Could not read the locked dependency graph' }
$notices = [Text.StringBuilder]::new()
$null = $notices.AppendLine('Rust dependencies and build tools for Windows x64')
$null = $notices.AppendLine('Includes build-only dependencies. See Cargo.lock for exact source revisions.')
$licenses = [ordered]@{}
foreach ($crate in ($graph.packages | Sort-Object name,version)) {
    if ($crate.name -eq 'retube') { continue }
    $id = "$($crate.name) $($crate.version)"
    $null = $notices.AppendLine("$id  $($crate.license)  $($crate.repository)")
    $directory = Split-Path -Parent $crate.manifest_path
    $files = Get-ChildItem -LiteralPath $directory -File | Where-Object { $_.Name -match '^(LICEN[SC]E|COPYING|NOTICE|OFL)([-._].*)?$' }
    foreach ($file in $files) {
        $text = [IO.File]::ReadAllText($file.FullName).Trim()
        if (!$text) { continue }
        if (!$licenses.Contains($text)) { $licenses[$text] = [Collections.Generic.List[string]]::new() }
        $licenses[$text].Add($id)
    }
}
foreach ($license in $licenses.Keys) {
    $null = $notices.AppendLine().AppendLine('---').AppendLine(($licenses[$license] -join ', ')).AppendLine($license)
}
[IO.File]::WriteAllText($Destination, $notices.ToString())
