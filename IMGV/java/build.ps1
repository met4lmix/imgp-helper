# Builds imgv-java.jar (Java 8 bytecode, no dependencies) and runs its self-check against imgv.
# Usage: powershell -File java\build.ps1 [-Imgv <path to imgv.exe>]
param([string]$Imgv = "$PSScriptRoot\..\target\release\imgv.exe")
$ErrorActionPreference = 'Stop'
$b = "$PSScriptRoot\build"
Remove-Item "$b\classes", "$b\test" -Recurse -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force "$b\classes", "$b\test" | Out-Null
javac --release 8 -encoding UTF-8 -Xlint:-options -d "$b\classes" (Get-ChildItem "$PSScriptRoot\src" -Recurse -Filter *.java).FullName
if ($LASTEXITCODE) { exit 1 }
jar --create --file "$b\imgv-java.jar" -C "$b\classes" .
javac --release 8 -encoding UTF-8 -Xlint:-options -cp "$b\classes" -d "$b\test" (Get-ChildItem "$PSScriptRoot\test" -Recurse -Filter *.java).FullName
if ($LASTEXITCODE) { exit 1 }
if (Test-Path $Imgv) {
    $pic = "$PSScriptRoot\..\packaging\sample.png"
    java -cp "$b\imgv-java.jar;$b\test" imgv.ImgvCheck (Resolve-Path $Imgv) (Resolve-Path $pic) "$b\check"
    if ($LASTEXITCODE) { exit 1 }
}
Write-Output "built $b\imgv-java.jar"
