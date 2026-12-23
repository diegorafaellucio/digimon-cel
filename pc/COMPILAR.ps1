param(
  [switch]$Testar,
  [switch]$Offline
)
$ErrorActionPreference = 'Stop'
$origem = Get-Location
try {
  Set-Location -LiteralPath $PSScriptRoot
  $local = Join-Path (Split-Path -Parent $PSScriptRoot) 'local'
  if (Test-Path -LiteralPath (Join-Path $local 'cargo/bin/cargo.exe')) {
    $env:CARGO_HOME = Join-Path $local 'cargo'
    $env:RUSTUP_HOME = Join-Path $local 'rustup'
    $env:Path = "$env:CARGO_HOME\bin;$env:Path"
  }
  $env:CARGO_TARGET_DIR = Join-Path $local 'pc/target'
  $opcoes = @('--release','--locked')
  if ($Offline) { $opcoes += '--offline' }
  $produto = Join-Path $env:CARGO_TARGET_DIR 'release/digimon-world-pc.exe'
  if ($Testar) {
    cargo test @opcoes
    if ($LASTEXITCODE -ne 0) { throw 'Falha nos testes dos módulos.' }
  }
  cargo build @opcoes
  if ($LASTEXITCODE -ne 0) { throw 'A compilação falhou.' }
  if ($Testar) {
    $teste = Start-Process -FilePath $produto -ArgumentList '--teste' -WorkingDirectory $PSScriptRoot -WindowStyle Hidden -PassThru -Wait
    if ($teste.ExitCode -ne 0) { throw 'Falha no percurso de teste. Consulte testes/erro.txt.' }
    Get-Content -LiteralPath 'testes/resultado.txt' -Encoding UTF8
  }
  $destino = Join-Path $PSScriptRoot 'Digimon World PC.exe'
  if (Get-Process -Name 'Digimon World PC' -ErrorAction SilentlyContinue) {
    Write-Output "O jogo está aberto. A nova versão compilada está em $produto."
  } else {
    $tmp = Join-Path $PSScriptRoot 'atualizacao.tmp'
    Copy-Item -LiteralPath $produto -Destination $tmp
    if (Test-Path -LiteralPath $destino) {
      [System.IO.File]::Replace($tmp,$destino,(Join-Path $local 'pc/pc-anterior.exe'))
    } else {
      Move-Item -LiteralPath $tmp -Destination $destino
    }
    Get-Item -LiteralPath $destino
  }
} finally {
  Set-Location -LiteralPath $origem.Path
}
