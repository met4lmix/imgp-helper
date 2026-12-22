#!/bin/sh
# Builds imgv-java.jar (Java 8 bytecode, no dependencies) and runs its self-check against imgv.
# Usage: sh java/build.sh [path to imgv]
set -e
here=$(cd "$(dirname "$0")" && pwd)
imgv=${1:-$here/../target/release/imgv}
b=$here/build
rm -rf "$b/classes" "$b/test"
mkdir -p "$b/classes" "$b/test"
javac --release 8 -encoding UTF-8 -Xlint:-options -d "$b/classes" $(find "$here/src" -name '*.java')
jar --create --file "$b/imgv-java.jar" -C "$b/classes" .
javac --release 8 -encoding UTF-8 -Xlint:-options -cp "$b/classes" -d "$b/test" $(find "$here/test" -name '*.java')
if [ -x "$imgv" ]; then
  java -cp "$b/imgv-java.jar:$b/test" imgv.ImgvCheck "$imgv" "$here/../packaging/sample.png" "$b/check"
fi
echo "built $b/imgv-java.jar"
