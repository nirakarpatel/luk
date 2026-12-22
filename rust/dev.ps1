$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$env:TEMP = $env:TMP = "$PSScriptRoot\.tools"
$env:CARGO_HOME = "$env:TEMP\cargo-home"
$env:PATH = "$env:TEMP\bin;$env:TEMP\lib\rustlib\x86_64-pc-windows-gnu\bin;$env:PATH"
$env:RUSTFLAGS = '-C link-self-contained=yes'
cargo @args
exit $LASTEXITCODE

