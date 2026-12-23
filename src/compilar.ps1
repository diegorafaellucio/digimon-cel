# A compilação usa somente a instalação local do Rust.
param([string]$Nome = '')
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$previa = Select-String -LiteralPath (Join-Path $root 'local\engine\crates\dwrc-psx\src\gpu\actors.rs') -Pattern 'cenarios/atores4.bin' -SimpleMatch -Quiet
if (!$Nome) {
    $Nome = if ($previa) { 'Digimon World Cel 4 - Previa.exe' } else { 'Digimon World Cel.exe' }
}
if ($previa -and $Nome -eq 'Digimon World Cel 3.exe') { throw 'Este motor usa os personagens da versão 4. Escolha um nome separado.' }
$originalPath = $env:Path
$names = @('RUSTUP_HOME','CARGO_HOME','CARGO_PROFILE_RELEASE_DEBUG','CARGO_PROFILE_RELEASE_LTO','CARGO_PROFILE_RELEASE_CODEGEN_UNITS','CARGO_PROFILE_RELEASE_OPT_LEVEL')
$before = @{}
foreach ($key in $names) { $before[$key] = [Environment]::GetEnvironmentVariable($key) }
Push-Location -LiteralPath (Join-Path $root 'local\engine')
try {
    $env:RUSTUP_HOME = Join-Path $root 'local\rustup'
    $env:CARGO_HOME = Join-Path $root 'local\cargo'
    $env:Path = "$env:CARGO_HOME\bin;$originalPath"
    $env:CARGO_PROFILE_RELEASE_DEBUG = '0'
    $env:CARGO_PROFILE_RELEASE_LTO = 'false'
    $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16'
    $env:CARGO_PROFILE_RELEASE_OPT_LEVEL = '2'
    cargo build --release --locked -p dwrc-cli -p dwrc
    if ($LASTEXITCODE -ne 0) { throw 'A compilação falhou.' }
    Copy-Item -LiteralPath '.\target\release\DigimonWorldsReCompiled.exe' -Destination (Join-Path $root $Nome)
    $assets = Join-Path $root 'local\engine\crates\dwrc-psx\assets'
    $cenarios = Join-Path $root 'cenarios'
    $atores = if ($previa) { Join-Path $root 'local\cel4\atores4.bin' } else { Join-Path $root 'local\partida\atores.bin' }
    if (Test-Path -LiteralPath $atores -PathType Leaf) {
        New-Item -ItemType Directory -Path $cenarios -Force | Out-Null
        Copy-Item -LiteralPath $atores -Destination $cenarios
    }
    if (Test-Path -LiteralPath $assets -PathType Container) {
        New-Item -ItemType Directory -Path $cenarios -Force | Out-Null
        foreach ($asset in Get-ChildItem -LiteralPath $assets -File) {
            if ($asset.Extension -in '.rgba', '.mesh' -and $asset.Name -notlike 'ilha-*') {
                Copy-Item -LiteralPath $asset.FullName -Destination (Join-Path $cenarios $asset.Name)
            }
        }
    }
} finally {
    Pop-Location
    $env:Path = $originalPath
    foreach ($key in $names) { [Environment]::SetEnvironmentVariable($key, $before[$key]) }
}
