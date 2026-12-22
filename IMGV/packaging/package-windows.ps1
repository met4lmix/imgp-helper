# Builds the release and the portable folder + zip:
#   dist\IMGV-<version>-windows-x64-portable\  imgv.exe, portable (marker), imgv-java.jar, README.txt
# Run from a shell where cargo and the MSVC tools work (vcvars64.bat).
$ErrorActionPreference = 'Stop'
$root = Resolve-Path "$PSScriptRoot\.."
Set-Location $root
cargo build --release
if ($LASTEXITCODE) { exit 1 }
powershell -NoProfile -ExecutionPolicy Bypass -File java\build.ps1 -Imgv target\release\imgv.exe
if ($LASTEXITCODE) { exit 1 }
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$name = "IMGV-$version-windows-x64-portable"
$out = "dist\$name"
Remove-Item $out -Recurse -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item target\release\imgv.exe, java\build\imgv-java.jar $out
# the marker makes IMGV keep its settings in imgv-data\ beside itself
Set-Content -Path "$out\portable" -Value "IMGV keeps its settings beside this file. Delete it to use %APPDATA%\IMGV instead."
Copy-Item packaging\README.txt "$out\README.txt"
Compress-Archive -Path $out -DestinationPath "dist\$name.zip" -Force
Write-Output "dist\$name.zip"
