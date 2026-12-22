$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$env:TMP = $env:TEMP = "$PSScriptRoot\.tools"
& .\dev.ps1 test --offline --locked
if($LASTEXITCODE){throw 'Tests failed'}
& .\dev.ps1 build --release --offline --locked
if($LASTEXITCODE){throw 'Build failed'}
Copy-Item target\release\luk.exe .\luk.exe -Force
$version=(.\luk.exe --version).Split(' ')[1]
New-Item -ItemType Directory -Force dist | Out-Null
$base="luk-$version-windows-x64"
$zip="$PSScriptRoot\dist\$base.zip"
Get-ChildItem examples -Filter *.luk | ForEach-Object {
    .\luk.exe check $_.FullName
    if($LASTEXITCODE){throw "Failed to check $_"}
}
Compress-Archive -Path luk.exe,README.md,PLAN.md,examples -DestinationPath $zip -Force
$hash=(Get-FileHash $zip -Algorithm SHA256).Hash
"$hash  $base.zip" | Set-Content "$zip.sha256" -Encoding ascii
$check="$env:TEMP\unpacked-$([guid]::NewGuid())"
Expand-Archive $zip -DestinationPath $check
Push-Location $check
try {
    foreach($example in 'clock','english','demo','friends','everyday','batch'){
        .\luk.exe "examples\$example.luk"
        if($LASTEXITCODE){throw "Archive smoke test failed for $example"}
    }
} finally {Pop-Location}
Get-Item $zip | Select-Object FullName,Length

