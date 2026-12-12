[CmdletBinding()]
param(
    [Parameter(Mandatory, Position = 0)]
    [ValidatePattern('^[A-Za-z][A-Za-z0-9_-]*$')]
    [string]$Name,
    [string]$Destination,
    [switch]$Run
)

$ErrorActionPreference = 'Stop'
$repository = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
if ([string]::IsNullOrWhiteSpace($Destination)) {
    $Destination = Join-Path (Split-Path $repository -Parent) $Name
}
$projectPath = [IO.Path]::GetFullPath($Destination)
if (Test-Path -LiteralPath $projectPath) {
    throw "Destination already exists: $projectPath"
}
$templatePath = Join-Path $repository 'examples/dashboard'
$relativeLibrary = [IO.Path]::GetRelativePath($projectPath, $repository).Replace('\', '/')
$packageName = $Name.ToLowerInvariant().Replace('_', '-')
$manifest = [IO.File]::ReadAllText((Join-Path $templatePath 'Cargo.toml'))
$manifest = $manifest.Replace('name = "swag-ui-dashboard"', "name = `"$packageName`"")
$manifest = $manifest.Replace('path = "../.."', "path = `"$relativeLibrary`"")
$manifest += "`n[workspace]`n`n[patch.crates-io]`ni-slint-renderer-femtovg = { path = `"$relativeLibrary/vendor/i-slint-renderer-femtovg`" }`n"
$files = @{
    'Cargo.toml' = $manifest
    'build.rs' = [IO.File]::ReadAllText((Join-Path $templatePath 'build.rs'))
    'src/main.rs' = [IO.File]::ReadAllText((Join-Path $templatePath 'src/main.rs'))
    'ui/app-window.slint' = [IO.File]::ReadAllText((Join-Path $templatePath 'ui/app-window.slint')).Replace('SwagUI Dashboard', $Name).Replace('monogram: "S"', "monogram: `"$($Name.Substring(0, 1).ToUpperInvariant())`"")
    'README.md' = [IO.File]::ReadAllText((Join-Path $templatePath 'README.md')).Replace('SwagUI Dashboard', $Name).Replace('cargo run -p swag-ui-dashboard', 'cargo run')
    '.gitignore' = "/target`n"
}
foreach ($entry in $files.GetEnumerator()) {
    $filePath = Join-Path $projectPath $entry.Key
    [IO.Directory]::CreateDirectory((Split-Path $filePath -Parent)) | Out-Null
    [IO.File]::WriteAllText($filePath, $entry.Value, [Text.UTF8Encoding]::new($false))
}
Write-Output "Created $projectPath"
Write-Output "Run: cargo run --manifest-path `"$projectPath/Cargo.toml`""
if ($Run) {
    & cargo run --manifest-path (Join-Path $projectPath 'Cargo.toml')
    if ($LASTEXITCODE -ne 0) {
        throw "cargo run failed with exit code $LASTEXITCODE"
    }
}
