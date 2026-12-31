param([string]$Compiler='makensis.exe')
$ErrorActionPreference='Stop'
& "$PSScriptRoot\build.ps1"
Set-Location "$PSScriptRoot\.."
& $Compiler installer/setup.nsi
if($LASTEXITCODE){throw 'NSIS'}
New-Item -ItemType Directory -Force target/Portable | Out-Null
Copy-Item ../CuteCursor.exe,README.md,LICENSE,THIRD-PARTY.txt target/Portable -Force
Set-Content target/Portable/portable.flag 'CuteCursor'
Compress-Archive -Path target/Portable/* -DestinationPath ../CuteCursor-Portable-x64.zip -Force

