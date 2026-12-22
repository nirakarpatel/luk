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
Compress-Archive -Path luk.exe,README.md,PLAN.md,LANGUAGE.md,FEATURES.md,LukStudio.ps1,examples -DestinationPath $zip -Force
$hash=(Get-FileHash $zip -Algorithm SHA256).Hash
"$hash  $base.zip" | Set-Content "$zip.sha256" -Encoding ascii
$check="$env:TEMP\unpacked-$([guid]::NewGuid())"
Expand-Archive $zip -DestinationPath $check
Push-Location $check
try {
    foreach($example in 'clock','english','demo','friends','everyday','batch','variables','arrays','linkedlist','structures','agent_queue','app','algorithms','objects','errors','workers','offline','native'){
        .\luk.exe "examples\$example.luk"
        if($LASTEXITCODE){throw "Archive smoke test failed for $example"}
    }
    & .\LukStudio.ps1 -SelfTest
    .\luk.exe examples\storage.luk
    if($LASTEXITCODE){throw 'Storage failed'}
    $saved=.\luk.exe -e 'print(db_get("luk-example.lukdb","language"))'
    if($saved -ne 'Luk'){throw 'Storage did not persist'}
    .\luk.exe pkg add examples\maths.luk
    if($LASTEXITCODE){throw 'Package failed'}
    'import "luk_packages/maths.luk"','print(square(12))' | Set-Content pkg_test.luk
    $square=.\luk.exe pkg_test.luk
    if($square -ne '144'){throw 'Package test failed'}
    .\luk.exe build examples\offline.luk -o tutor.exe
    if($LASTEXITCODE){throw 'Bundle failed'}
    .\tutor.exe
    if($LASTEXITCODE){throw 'Embedded tutor failed'}
} finally {Pop-Location}
Get-Item $zip | Select-Object FullName,Length
