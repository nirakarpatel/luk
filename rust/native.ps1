param([Parameter(Mandatory=$true)][string]$Source,[Parameter(Mandatory=$true)][string]$Destination)
$ErrorActionPreference='Stop'
$oldPath=$env:PATH
$oldTmp=$env:TMP
$oldTemp=$env:TEMP
try {
 $env:TMP=$env:TEMP="$PSScriptRoot\.tools"
 $env:PATH="$PSScriptRoot\.tools\bin;$PSScriptRoot\.tools\lib\rustlib\x86_64-pc-windows-gnu\bin;$oldPath"
 & "$PSScriptRoot\luk.exe" native $Source -o $Destination
 if($LASTEXITCODE){throw 'Native compilation failed'}
} finally {
 $env:PATH=$oldPath
 $env:TMP=$oldTmp
 $env:TEMP=$oldTemp
}
