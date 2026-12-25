# Compila o Sidespan e junta tudo em pronto\Sidespan.
#   .\montar.ps1            só o programa do PC, com o componente Android que já está em pc\recursos
#   .\montar.ps1 -Android   compila também o componente Android
param([switch]$Android)
$ErrorActionPreference = 'Stop'
$r = $PSScriptRoot
if (-not $env:ANDROID_HOME) { throw 'Defina ANDROID_HOME com a pasta do Android SDK (é de lá que vem o adb.exe).' }

if ($Android) {
    Push-Location "$r\android"
    .\gradlew.bat --console=plain -q assembleRelease
    $ok = $LASTEXITCODE -eq 0
    Pop-Location
    if (-not $ok) { throw 'A compilação do Android falhou.' }
    Copy-Item "$r\android\app\build\outputs\apk\release\app-release.apk" "$r\pc\recursos\sidespan.apk" -Force
}

Push-Location "$r\pc"
cargo build --release --locked
$ok = $LASTEXITCODE -eq 0
Pop-Location
if (-not $ok) { throw 'A compilação do programa falhou.' }

$d = "$r\pronto\Sidespan"
if (Test-Path $d) { Remove-Item $d -Recurse -Force }
New-Item -ItemType Directory "$d\adb" | Out-Null
Copy-Item "$r\pc\target\release\sidespan.exe" "$d\Sidespan.exe"
Copy-Item "$r\LICENSE", "$r\LICENCAS.txt" $d
'adb.exe', 'AdbWinApi.dll', 'AdbWinUsbApi.dll', 'NOTICE.txt' | ForEach-Object { Copy-Item "$env:ANDROID_HOME\platform-tools\$_" "$d\adb" }
Write-Output "Pronto: $d"
